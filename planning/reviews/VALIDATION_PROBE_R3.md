# Validation probe R3: self-containment, dependency graph, justification, steady state

This is a read-only probe of the plan as it stands after round 3. It follows the planning-workflow validation loop, and it grades against `R2_RULES.md` §1–§2 plus `R3_RULES.md` §3. It uses the method and verdict scale of `VALIDATION_PROBE_R2.md`.

- No plan, part, bead or tool file was edited, and no file was deleted.
- Scratch scripts and outputs are in `$BUILD_SSD/tmp/probe3/`.
- `DEDUP_R4.md`, which another agent is writing concurrently, was not read.

**Inputs (frozen).**
- `planning/snapshots/plan_after_R3.md` (12,384 lines; 13:58:27). Every `plan:N` below cites this file.
- `planning/beads/beads.tsv` (503 beads). The file was rewritten at 14:00:22, during the probe. A copy is in `probe3/beads_1400.tsv`. `gen_beads.py` output from before and after the rewrite is byte-identical.
  - §42 in the snapshot matches `beads.tsv` once the assembler's normalisations are applied: boilerplate "unit tests pass" and "check-close-reasons" clauses are stripped, `|` becomes `/`, and raw `P0x-Cnn` claim ids become ledger ids.
  - So §42 does not lag the bead file.
- Also read: `plan_parts/*.md` (to find each section's owner), `PLAN_SPINE.md`, `VALIDATION_PROBE_R2.md` and `STEADY_STATE_R3.md`.

**Verdict scale (from R2).**

| Verdict | Meaning |
|---|---|
| **No** | A fresh agent must ask a human, invent a core algorithm or type, or hits a build or layer break. |
| **Partly** | The core is specified, but at least one load-bearing piece must be invented, and two agents would diverge. A load-bearing piece is a cross-bead wire format or type, an output-changing algorithm step, or the done_when's pass predicate. |
| **Yes-with-gaps** | Buildable and provable from the plan. The remaining holes are local: a code to rename, a missing dependency edge, a unit label, a rounding rule. A builder settles them without changing another bead's interface or the tested outcome. |
| **Yes** | No gap found that changes what is built. |

"Pass" means Yes or Yes-with-gaps.

**ADR scale.** Each ADR is graded against R3_RULES §1.3.

| Grade | Meaning |
|---|---|
| **Pass** | A real *Why* of 2–4 sentences, and every rejected alternative has its own reason. A single long sentence that carries two or more independent reasons is counted, and noted. |
| **Partial** | The *Why* is real, but a rejection gives only a code or a history label, or the *Why* is one thin clause. |
| **Fail** | No *Why*, or a *Why* that only points elsewhere. |

**Gap kinds.** These are the eight kinds in the brief.

| Tag | Gap kind |
|---|---|
| EXT | external-only algorithm |
| TYPE | undefined type |
| DW | non-outcome done_when |
| CODE | missing refusal code |
| THR | threshold without value, or a wrong value |
| LAYER | layering break |
| LAG | bead lags the plan, or the plan lags the bead |
| INCOMPAT | two agents would build incompatible things |
| DAG | a dependency edge that the plan text requires is missing (not one of the eight; added because it recurs) |

---

## 1. Summary

### 1.1 Bead verdicts

| Set | No | Partly | Yes-with-gaps | Yes | Pass rate (95% Wilson) |
|---|---:|---:|---:|---:|---|
| (a) Regression: R2's 12 failing beads | 0 | 1 (BD-432) | 11 | 0 | **11/12 = 92%** (0.65–0.99); R2 was 0/12 |
| (b) Fresh random sample | 0 | 9 | 6 | 1 (BD-386) | **7/16 = 44%** (0.23–0.67) |
| All 28 | 0 | 10 | 17 | 1 | 18/28 = 64% (0.46–0.79) |

### 1.2 ADR verdicts

| Set | Fail | Partial | Pass | Pass rate |
|---|---:|---:|---:|---|
| (a) Regression: R2's 8 ADRs | 0 | 0 | 8 | **8/8** (R2: 1 Pass, 2 Partial, 5 Fail) |
| (b) Fresh random sample | 0 | 3 (ADR-CARB-05, ADR-GUARD-04, ADR-SURF-06) | 9 | **9/12 = 75%** |
| Whole-plan sweep, by script, of 220 ADR bullets plus 3 section-form ADRs | — | — | — | All 223 have a *Why* and a *Rejected* label. 3 have a *Why* under 15 words; 18 have *Rejected* text under 8 words (a screen, §6.3). |

### 1.3 DAG

| Check | Result |
|---|---|
| `gen_beads.py` | exit 0 |
| Cycles | 0 |
| Warnings | 0 (stderr empty) |
| Orphans | 0. An orphan is a non-exit bead with no dependents that sits under no milestone closer. Every one of the 503 beads is under a closer, and only BD-529 has no dependents. |
| Missing dependency edges in the sample | **21** edges that the plan text requires, confirmed by script, across 12 of the 28 sampled beads. A 13th bead, BD-211, needs WP-11's scheduler duals. `gen_beads.py` cannot detect these (§7.3). |

### 1.4 Main findings

1. **Round 3 fixed what was probed.**
   - Every gap R2 named on its 12 beads is closed or nearly closed. No bead in the sample is No.
   - The 8 R2 ADRs all pass.
   - The R2 systemic breaks are gone: `ForecastStreamSpec`, `BernoulliMixtureCs`, `GaussianMixtureCs`, `e_benjamini_hochberg`, `mining §10.5` and `cal_gates.py:` each have 0 hits in the plan, parts and beads. The S0 → K → M2 mill cycle is broken (plan:9396–9398, 4461–4463), and the core `ValidityBox` and `MeasUnit` rulings landed.
2. **The R3_RULES §3 sweep did not reach unprobed beads evenly.**
   - A uniform random sample passes at only 44%, against 92% on the probed set.
   - The same gap kinds that R2 found recur in beads nobody probed. Most common are undefined cross-bead types and wire formats (TYPE/INCOMPAT in 8 of the 9 Partly beads). Missing or mis-assigned refusal codes come next (5 beads).
3. **Interface beads are under-specified.** `BD-061` is a named interface bead, the one the ingest closure writes "by format". Its whole format spec is one comment: "FMT-CAS-1: 4 MiB chunks, fanout 16, root last" (plan:1908). `BD-030`'s `WorldKind` carries `TruthCommitment` and `AnchorRef`, neither defined, into every Claim body (plan:7549, 723).
4. **The bead DAG is syntactically sound but semantically under-connected.** 12 of 28 sampled beads miss an edge to a bead that builds a type, code or engine they test.
5. **Ownership gaps.**
   - No bead builds `registries/claim_ceiling.toml` and G-CEIL-1 (492). The code is cited at plan:1761–1762, 1812 and 10175, but BD-040 only lists it and BD-248 tests one case.
   - No bead owns §30.6 P-8 canonical JSON. BD-464, BD-501 and BD-504 rely on it.
   - Four test clusters have two or three owners: BD-449/460, BD-502/503/504, BD-052/303 and BD-489/402.
6. **Steady state.** STEADY_STATE_R3 reports overall churn 0.266, with §2 at 0.654 and §25 at 0.630. Its verdict is **STRUCTURAL**. The sample agrees: P2 (§10, §12.4), P3B §17, P3C §24–§25, P4 §28–§29, P5A §31.5 and the bead edges still have structural gaps. The rest is polish.

---

## 2. Pre-registered suspicions and hit rate

These were written to `probe3/suspicions.md` at 14:00:19, after the sample was drawn and before any sampled bead's plan sections were read. The basis was bead rows and the R2 probe only.

| Set | Predicted to fail | Actually failed | Hits | Misses (failed, not predicted) |
|---|---|---|---|---|
| (a) beads | BD-212, 522, 200, 449, 512 | BD-432 | 0/5 | BD-432 |
| (a) ADRs | ADR-SCOPE-02 | none | 0/1 | — |
| (b) beads | BD-193, 211, 296, 489, 515 | BD-030, 061, 193, 211, 296, 431, 478, 489, 515 | 5/5 | BD-030, 061, 431, 478 |
| (b) ADRs | ADR-FIELD-06, RISK-01, CARB-05, SCHED-02, SURF-06 | ADR-CARB-05, GUARD-04, SURF-06 | 2/5 | ADR-GUARD-04 |

- **Overall precision:** 7/16 = 44% of predicted failures failed.
- **Overall recall:** 7/13 = 54% of actual failures were predicted.
- **Per-item accuracy** (predicted pass or fail versus actual): (a) beads 6/12, (a) ADRs 7/8, (b) beads 12/16, (b) ADRs 8/12.

**Lessons.**
- I over-predicted regression failure: R3 did repair targeted items.
- I under-predicted failure on short, "simple" core beads (BD-030, BD-061), whose done_whens look complete but rest on undefined wire formats.
- Every fresh bead whose done_when leans on B4 or E-anchors, or has no fixture numbers, failed as predicted.

---

## 3. Sampling script and output

Run as `python3 -I $BUILD_SSD/tmp/probe3/scripts/sample.py planning/snapshots/plan_after_R3.md planning/beads/beads.tsv` at 13:59:44.

```python
import csv, re, random, sys
plan, beads_tsv = sys.argv[1], sys.argv[2]
text = open(plan, encoding="utf-8").read().split("\n")
# ADR population: rows of the §0.6 decision register (plan:74 .. next "# PART I"), minus alias/retired rows
start = next(i for i, l in enumerate(text) if l.startswith("## 0.6 Decision register"))
end = next(i for i, l in enumerate(text) if i > start and l.startswith("# PART I"))
adr_rows = [l for l in text[start:end] if re.match(r"^\| ADR-", l)]
all_adrs = [re.match(r"^\| (ADR-[A-Z0-9]+-\d+[a-z]?)", l).group(1) for l in adr_rows]
excluded = [a for a, l in zip(all_adrs, adr_rows) if re.search(r"\| (Alias of|Retired)", l)]
adrs = sorted(set(all_adrs) - set(excluded))
beads = sorted(r["id"] for r in csv.DictReader(open(beads_tsv, newline="", encoding="utf-8"), delimiter="\t"))
REG_BEADS = ["BD-105", "BD-212", "BD-276", "BD-522", "BD-200", "BD-512", "BD-432", "BD-274", "BD-449",
             "BD-504", "BD-464", "BD-052"]
REG_ADRS = ["ADR-DATA-04", "ADR-SCOPE-02", "ADR-CLAIM-06", "ADR-ACCT-04", "ADR-OBL-03", "ADR-OBL-04",
            "ADR-MKT-05", "ADR-VAL-02"]
bpop = [b for b in beads if b not in REG_BEADS]
apop = [a for a in adrs if a not in REG_ADRS]
rng = random.Random(20261128)
bs = sorted(rng.sample(bpop, 16))
as_ = sorted(rng.sample(apop, 12))
print(f"ADR index rows: {len(all_adrs)}; alias/retired excluded: {len(excluded)} {excluded}")
print(f"bead population: {len(beads)} - {len(REG_BEADS)} regression = {len(bpop)}")
print(f"ADR population: {len(adrs)} - {len(REG_ADRS)} regression = {len(apop)}")
print("fresh beads:", " ".join(bs))
print("fresh ADRs:", " ".join(as_))
```

```
ADR index rows: 227; alias/retired excluded: 4 ['ADR-FA-01', 'ADR-FA-02', 'ADR-FA-03', 'ADR-FA-04']
bead population: 503 - 12 regression = 491
ADR population: 223 - 8 regression = 215
fresh beads: BD-008 BD-030 BD-049 BD-061 BD-193 BD-209 BD-211 BD-247 BD-296 BD-357 BD-386 BD-405 BD-431 BD-478 BD-489 BD-515
fresh ADRs: ADR-CARB-05 ADR-DEC-05 ADR-FCST-04 ADR-FIELD-06 ADR-GUARD-03 ADR-GUARD-04 ADR-MILL-01 ADR-MILL-04 ADR-RISK-01 ADR-SCHED-02 ADR-SUP-02 ADR-SURF-06
```

**Population notes.**
- ADRs are drawn from the §0.6 decision register. It has 227 rows, which equals the 227 distinct ADR ids found anywhere in the plan.
- Alias and retired rows were excluded, as in R2. They are pointers, not decisions.
- The regression set (a) holds every R2 bead graded No or Partly, and all 8 R2 ADRs. That is 7 Partial or Fail, plus ADR-DATA-04, which passed with polish; the brief asks for "its 8 ADRs".

**Method per bead.**
- Read the bead row, then every section it cites (and, for (a), every section R2 named).
- Verified each "missing" claim by a plan-wide grep, and each refusal code against Appendix I (plan:12067ff).
- Re-derived every known answer, with `python3 -I` for binomial, Clopper–Pearson and rational arithmetic.

---

## 4. Regression table (R2 verdict against R3 verdict)

| Bead | Owner | R2 | R3 | R2 gaps now closed (evidence) | Remaining defects (kind) |
|---|---|---|---|---|---|
| BD-105 `AnalogMillUniverse` | P5B §33.8 | No | **Yes-with-gaps** | S0 DTOs, with main projecting them (plan:9396–9398, 4461–4463). `FMT-MILLU-1` is in INV-SUB-1 (plan:8306). CBP `Redacted` fallback (plan:9427–9429). `haul_cell` and `MillJurisdiction` (plan:9401–9403). `ExactQty` audit rows (plan:9431). | FMT-MILLEVT-1 lists fields in prose but no key names, yet "reject unknown keys" (plan:9416–9419) (INCOMPAT). There is no NAICS/TPO → `ProductClass` map, and a node has one `kind` (plan:9412, 9403) (INCOMPAT). Malformed events refuse with 260 `UnregisteredDialect` (plan:9419, 12222) (CODE). `ResidueOutletRef` (plan:4574) is undefined against `Vec<String>` (plan:9405) (TYPE). Missing edges to BD-031, 033 and 042 (DAG). |
| BD-212 road appraisal and reconciliation | P3B §17 | No | **Yes-with-gaps** | `RoadCostCard`, `RoadAppraisal` and flags (plan:4055–4059, 4105). 163 before `ready_at` (plan:3893). `HopObservation` and the bound formula (plan:4008–4011, 3934). Escrow as `Disputed` custody (plan:3939). The 166 fix_cmd is now `decision voi` (plan:4094). KAs re-derived: 420,000.00, −80,952.38, +29,264.26 and −735.74; bound 34.4 and gap −90 → $528.20. | "a staged §20 `Road` candidate" (plan:3892) and `candidate: CandidateId` (plan:4057) tie an M2 bead to M4 `fforest-capital` (plan:8595) (LAYER). `CandidateId` is undefined and means different things in §14 and §20 (plan:2720, 4865) (TYPE). The "without" re-solve is unnamed (plan:3894) (INCOMPAT, minor). Missing edge to BD-221, the VOI engine (DAG). |
| BD-200 Layer-2 response families | P3B §19 | No | **Yes-with-gaps** | `ResponseModel::{CurveClearing, OwnImpact}`, with MinCostWelfare at M2 (plan:4589–4595). Curve semantics, `NoTrade` and `CapacityBound` (plan:4471–4476). The exclusion e-value (plan:1342–1346). Types defined (plan:4580, 4596–4603). KAT re-derived: (86.667, 18.667), (80.952, 19.810), Δ = 8/7. | GATE-MKT-03 says "K = 5: 100, ≥ 13 informative mismatches" (plan:4664), but at λ = 1.8, 1.9⁸ = 169.8 ≥ 100 and 1.9⁷ = 89.4 (THR, wrong value). The bead tests "E ≥ K/0.05" without reaching BD-274 or BD-286 (DAG/INCOMPAT). `WorldConditionId(Blake3)`: `Blake3` is undefined (plan:4599) (TYPE). There is no rounding scale for a non-terminating crossing (260/3) (THR). |
| BD-522 capital program | P3B §20, §26 | No | **Yes-with-gaps** | "Goodhart alarm" is replaced by G-QOE-1 class 1 (plan:6021, 6517). Shadow price is `DiscreteIncremental`, re-derived: step 1.1, LP dual 1.25 (plan:4762–4764). `FinancingBase` and `L_s` (plan:4880, 4750). The floor and covenant are separated (plan:4747). Mandate fields and the 7 types (plan:6474–6499). `Infeasible` with a `Blocked` card (plan:4759). | "payout ≥ `payout_min`, leverage ≤ `max_leverage`" (plan:6364) has no `ConstraintRef` arm (plan:4885) (INCOMPAT). `MandateObjectiveRef` (plan:4889), `Bound` and `CertScheme` exist only as comments (plan:4883, 6482) (TYPE). `fforest-capital` is absent from the §31.5 layer table (plan:8603–8611) (LAYER). The bead tests 198 but does not reach BD-518 (DAG). "1.1 per $" should read "per $1m" (plan:4764). |
| BD-512 entity graph and eliminations | P3C §25 | No | **Yes-with-gaps** | Formula, FIFO cost flow and full elimination with NCI 0 (plan:6149–6154). `Entity`, `Ownership`, `EliminationEntry` and `SlotFamily::Elim` (plan:6076–6085, 6057). 514 on an unevidenced transfer (plan:6009). `[U]` tests refuse 509 outside Sim (plan:6156). KA-ACCT-5 re-derived: E₁ $45,000, E₂ $15,000, +$30,000; §857 $94,000; tax $12,000. | `perimeter: PolicyRef` and "the adopted cost policy" are not among ADR-ACCT-06's policy objects, and "controlled" has no predicate (plan:6080, 6145, 6148, 5982–5984) (INCOMPAT). A seller/buyer gross mismatch has no code (plan:6146) (CODE). `TimeInterval` is undefined (plan:6078) (TYPE). Missing edge to BD-509 (DAG). The bead cites §25.5/§25.7 where §25.4 is meant (LAG). |
| BD-504 outbox, slot keys and automaton | P3C §25 | Partly | **Yes-with-gaps** | `Imported { docs }` and `Sent` (plan:6070–6071). `SignedOutboxIntent` and its signing rule (plan:6066, 6097–6099). FMT-FAKEY-1 grammar, golden re-derived as a 52-byte key (plan:6089–6095). Ids typed (plan:6056–6069). Lookup stub and `e2e/fa_slots.sh` (plan:6127, 6221). | `key_id: Digest32` = "SHA-256(public key)" and `source_digest: Digest32` = SHA-256 (plan:6066, 6098, 6061) contradict "Sha256 … never converted to a Digest32" (plan:973) (TYPE). The FA oid derivation behind "checked against content" is unstated (plan:6116) (EXT). `CivilDate` is undefined and inside signed bytes (TYPE). There is no transition table for Replan or Reversal (plan:6070–6073, 6120) (INCOMPAT, minor). Missing edges to BD-502 and BD-503, and the 504/505/506 recovery is tested in three beads (DAG). 318 and 331 are untested (LAG). |
| BD-449 `material-tsv-v1` reader | P5A §32.5 | No | **Yes-with-gaps** | Grammar inline (plan:8789–8818), with `matdb_pack.rs` cited as lineage only (plan:8817). `CardClaim` and `CardUncertainty` (plan:8923–8932). GTR-190 `specific_gravity_green_basis` → Basic (plan:8831). 539 is now in BD-449 and BD-006. | There is no property → measurand table, and `QuantityKind` is undefined (plan:8808, 1025) (TYPE/INCOMPAT). `CardUncertainty::Absolute { width }` sits beside an upstream half-width, a factor-2 ambiguity (plan:8926, 8846) (INCOMPAT). `MaterialAxisBound` is a third validity type without a ruling (plan:8928) (TYPE). 538 is given as categories, not keys (plan:8815). The fixtures duplicate BD-460's (DAG/ownership). |
| BD-464 FMT-SURF-1 writer and reader | P5A §32.8 | Partly | **Yes-with-gaps** | `version: u16`, framing, derive-key digest and the JSON exception (plan:8884, 8890–8893). `MeasUnit` and `valid` (plan:8881–8885). 533 for an unknown category, and 218 or 534 (plan:8898–8900). KAT `surface_2x2` re-derived = 3. | `class: EvidenceClass` must be "Estimated or lower" (plan:8886, 8896), but Estimated is a `Color` (plan:775, 993) (TYPE). There is no study registry for "the registered study's units" (plan:8897) (TYPE). Missing edges to BD-059 and BD-061 (DAG). No bead owns P-8 canonical JSON (DAG/ownership). |
| BD-276 `InvestigationCase` | P2 §10.6 | No | **Yes-with-gaps** | Types (plan:1449–1453). `RecordKind` gains Investigation (plan:1902). The h₀ debit (h₀ − 0.05)/2 and 490 were re-derived: 0.15 → 0.10, and a 0.06 debit refuses (plan:1499–1500). Agent close refuses 330, exit 7 (plan:1497). `SegmentKey.correction` (plan:1446). The `Rearmed` epoch (plan:1498). | `ProbeRef` is undefined (plan:1450) (TYPE). Which stack's `UuTerm::CatchAll` is debited, and how the new h₀ persists, are unstated (plan:1499, 737) (INCOMPAT). The floor is hard-coded at 0.05 though "a family may raise" it (plan:752) (THR). The `Correction` body is undefined (plan:830, 1501) (TYPE). No e2e script is named (DW). BD-065 says "six-field" and "seven fields" in one done_when (LAG). |
| BD-274 `Monitor` suite | P2 §10.6 | No | **Yes-with-gaps** | The variants match the plan (plan:1442–1444). `down` arm at 1 − m, μ̂, σ̂² floor and the λ clip (plan:1439–1440, 1468–1470). Re-derived: e first ≥ 100 at block 32, and a mis-built down arm stays ≤ 1. `Days` (plan:979). Staleness 133 d and 242 d (plan:1477). 237 NonExchangeableStrata (plan:1480). CUSUM null rate 0.0093 by simulation. | "rejected by the lifted `DriftMonitor` at α = 0.01" (plan:1480) gives no statistic or window (EXT). Race uses one arm at m = ½ (plan:1473), but §10.3 gives race missing slots per arm (plan:1327) (INCOMPAT). Aoa weights and CV folds are unstated (plan:1475) (THR). The Cadence → days map is implicit (plan:9189) (THR). |
| BD-052 envelope `epistemic` | P2 §11.4 | Partly | **Yes-with-gaps** | `DataLaneProvenance` struct (plan:9229–9233). `UuKind`, `CalibKind`, `FamilyKind` and `NonDecisionReason` (plan:1745–1749). `noclaim_allowlist.toml` `[[template]]` and `[[phrase]]`, with an H.1 row (plan:1800–1807, 11994). Non-empty `data` and `NotCalibratable` only with `FlipMargin` (plan:1759–1761). | The `decision_grade` ceiling clause (plan:1761–1762) has no building bead for `claim_ceiling.toml` or G-CEIL-1 492, and no `AboveCeiling` fixture (DAG/LAG). The crate for `Epistemic` and `NoClaimFlags` is unstated (plan:1675) (LAYER, minor). `CeilingId` is only a comment (plan:1741) (TYPE). Missing edge to BD-090 (DAG). The flag tests are duplicated in BD-303. |
| BD-432 campaign settlement | P5B §33.9 + P2 §10 | No | **Partly** | No second scorer: "P5B's campaign runner (§33.9) calls it and holds no scorer" (plan:1514–1516, 9456). Missing slot −s/+s, KAT re-derived d̄ = −0.2, x = 0.4 (plan:1326–1328). Equal weights (plan:1322). `AuctionOutcome` and `LossSpan` (plan:1437–1438). The rename is complete (0 hits). | The update unit is defined three ways: "one lane's resolutions from one first-publication snapshot" (plan:1482), quarter-merged blocks (plan:1320–1324), and "m_b, the sales per update" (plan:1589). A per-snapshot build multiplies factors that ADR-FCST-04 calls invalid (INCOMPAT, load-bearing). The receipt "binds snapshots, slot states and claim/resolution refs" (plan:9458), but `SettlementReceipt` (plan:1434–1435) has none of those and no FMT id (TYPE/LAG). The driver has no crate home, and K "never S1" (plan:8606) (LAYER). The KAT does not name its quantity: "yield 0 … yields 1" (plan:9461) (DW). `ScoringRule` has no weights field (plan:1436) (TYPE). |

**Why BD-432 stays Partly.**
- The update-unit ambiguity changes the e-value. Two agents would build settlement drivers whose log-e paths differ on the same data.
- The persisted receipt omits fields the bead requires.

The other eleven beads keep only local holes.

---

## 5. Fresh-sample table

| Bead | WP / owner | Verdict | Defects (kind), with quoted plan text |
|---|---|---|---|
| BD-008 GATE-REG-01 `check-registries` | WP-00 / lead, P5A | **Yes-with-gaps** | Only "each exit 8 and name the missing counterpart" (plan:10511). Sibling checks have 523–527 (plan:8677–8679), and App. I has no registry-mismatch code (CODE). "a registry row with no required citation" is undefined: §31.6 states only contract → registry (plan:8622–8623) (INCOMPAT, minor). Does not reach the BD-028 TOML parser (DAG). |
| BD-030 `fforest-core::ids`, `WorldKind` | WP-01 / P2, P4 | **Partly** | `WorldKind { Sim { world: WorldId, truth: TruthCommitment }, Replay { as_of: AnchorRef }, Shadow { tenant: TenantId }, … }` (plan:7549). `TruthCommitment` (1 hit) and `AnchorRef` are undefined, and `TenantId` is not in the §12.4 prefix list (plan:1961–1964). Every Claim carries `WorldKind` (plan:723), so FMT-CLAIM-1 bytes would differ (TYPE/INCOMPAT). NL-10 says "any Sim, Replay or Shadow input makes the output non-Real" (plan:852), while G-WORLD says joined instances refuse 114 (plan:872). Whether Sim+Real is non-Real or 114 is unsettled (INCOMPAT). The title says "forecast ids", but `ForecastId` has no representation (plan:1429) (TYPE). §8.4 homes `WorldKind` in `authz` (plan:1009), not `ids` (LAG). |
| BD-049 `map(claim, card)` | WP-01 / P2 | **Yes-with-gaps** | 109 and 210 are exit 3 (plan:1123, 12095). "class ≤ min(input, card)" (plan:1048) with a partial order, so the output may be the meet or the card's class (INCOMPAT, minor). "A typed-in factor" has no entry point in a typed API (plan:1123). "Names the edge" has no rendering (plan:1022) (LAG). |
| BD-061 FMT-CAS-1 store | WP-02 / P2 | **Partly** | The whole format is "`CasObject { root, chunks }` // FMT-CAS-1: 4 MiB chunks, fanout 16, root last" (plan:1908, 12014). There is no leaf/node hashing, child order, short-level rule, leaf/node domain separation, 0-byte root or on-disk layout. BD-061 is a named interface bead, and ingest writes CAS "by format" ("Exchange files are FMT-CAS-1", plan:8312), so two writers must agree byte for byte. Self-made golden roots cannot catch divergence (TYPE/INCOMPAT, load-bearing). Uses the e2e path `scripts/e2e/…` (4 beads), while 12 beads use `e2e/…` (LAG, minor). |
| BD-193 §17.6 haul | WP-06 / P3B | **Partly** | The radius rule is inline ("max haul ≈ (mill value − stumpage, logging, handling − margin) ÷ freight $/mile", plan:3814), so E230 is lineage. But `margin` has no value or OPEN (THR). There is no haul-leg or freight-card type for "Loaded, empty-return, backhaul, loading delay, queue and unload are separate legs" (plan:3907–3908), and only a REPORT figure of $0.12/t·mi (plan:3815) (TYPE). "Conditional" is undefined (TYPE). There is no haul verb in §17.12 for `e2e/haul_m1.sh` (plan:4100–4107) (LAG). Missing edges to BD-196 (`opened_at`) and BD-195 (DAG). Fermi check: 375 t/day, 15,000 t, ⌊540/150⌋ = 3. |
| BD-209 §20.3 timing kernel | WP-06 / P3B | **Yes-with-gaps** | The KAT is exact: 36538/21 = 1,739.905, 31442/21 = 1,497.238, 40906/21 = 1,947.905, break 616643/29520 = 20.889; 178 is exit 3 (plan:4638). The GridSpec clause names no fixture (process, σ, terminal age, expected `unresolved`) (DW). "H" in p₀·e^(±4σ√H) is undefined (plan:4713) (TYPE). The cents rounding of exact rationals is unstated (THR). |
| BD-211 §17.3 contract forms | WP-06 / P3B | **Partly** | `Auction(AuctionKind)` (plan:3993): `AuctionKind` is undefined, and there is no bid model mapping bidder count and type to price. "Bidder count stressed" has no values (plan:4146) (TYPE/THR). "committed shared rows … with their duals reported": `SharedRow` (plan:3601–3605) has no contract arm, and the duals come from WP-11, which BD-211 cannot reach (TYPE/DAG). The "§20 covenant inputs" are M4 machinery in an M2 bead (LAYER/LAG). `cost_plus_in_baseline_refused` uses 169 `ContractTermsIncomplete`, and nothing refuses CostPlus outside Sim (CODE). The `--forms lump,pac` tokens are undefined (TYPE). KA: 10% × $2.425m = $242,500, and $277,500 − $242,500 = $35,000. |
| BD-247 GATE-GYM-POSCTL-01 | WP-07 / P4 | **Yes-with-gaps** | Re-derived: SNR 14.747/81.76 = 0.1804; n = ⌈472.31⌉ = 473; P(Bin(20, 0.8) ≥ 13) = 0.9679 and P(Bin(20, 0.5) ≥ 13) = 0.1316; 271.2 core-h. The gate fixes n = 473 (plan:7306), but service sizing gives 475 at i = 1 (plan:7277). At 473 the plan's own joint power gives P(pass) = 0.966, not 0.968 (INCOMPAT, minor). δ_c is defined only by its target SNR, with no formula over the pre-run (EXT-style). The pre-run cost is omitted. |
| BD-296 GATE-FCST-02 (M1) | WP-08 / P2 | **Partly** | "100% of due plots … registered under the availability rule before publication; at publication … whether d̄ keeps its sign" (plan:1577–1580). "Due plot" and "one wedge state" are undefined, and C052 says "TN or TX alone never serves as a single-state gate" (plan:11364) (TYPE/THR). "Availability rule" conflicts with C052's "FIA lane keeps the strict rule" (plan:11363) (INCOMPAT). Evaluations publish "6.8–14.4 months after their inventory year" (plan:2447), but "Pending … never close[s] a milestone" (plan:9845), so the M1 exit can hang (THR). Pass versus report is ambiguous (DW). Missing edges to BD-186 (registration verb) and BD-285 (cohort scorer) (DAG). |
| BD-357 §16.8 tile-Lagrangian | WP-11 / P3A | **Yes-with-gaps** | The bound identity checks out (plan:3756–3762; RationalDualCheck plan:3555–3557). `BoundAbsent::TileUnbounded` (plan:3624); 148 is exit 3. Gaps: the repair loop "move the member of a violated cross-tile row" (plan:3764) is undefined once a move breaks an internal row (INCOMPAT, minor). The CHECK-01 dominance test is vacuous on one-tile instances, and no test tile cap is set (DW). Unit → tile mapping and the BFS seed are unstated, so tiling is not replay-stable (plan:3756). After the kill, fsci is capped at ≤ 50 while tiles stay ≤ 250 (plan:3746) (THR). |
| BD-386 GATE-OBL-01 | WP-11 / P3C | **Yes** | 12 + 6 + 42 = 60 with 48 others (plan:5675–5679). One-sided 95% Clopper–Pearson: 1 − 0.05^(1/36) = 7.98% (< 8.0%) and 1 − 0.05^(1/144) = 2.06% (< 2.1%). 412 exit 7 and 331 exit 6 exist. Deps are right. Polish: say what each seed re-draws, which licenses the pooled IID bound the bead hedges on. |
| BD-405 MCP sidecar | WP-12 / P4 | **Yes-with-gaps** | Pins agree: fastmcp-rust =0.14.0 and asupersync =0.6.2 in the mcp closure, main =0.7.0 (plan:8287–8332). 570 exit 6; 571 exit 5 or 9 (plan:8475–8476); 269 exit 7. "A verified session binds principal, world and resource scope" (plan:8105) gives no mechanism for MCP authentication (INCOMPAT). The "grant/token/yes/sign-key flags" are not in the plan, which says only "caller grant flags are hidden" (plan:8107) (LAG). 571's "intact" has no predicate (THR). |
| BD-431 resolver verbs, G-PUBAUTH | WP-13 / P5B, P4 | **Partly** | G-PUBAUTH is one line: "Public-lane authorship needs clean lineage; earlier memories and caches count (X5 E)" (plan:7718). "Clean lineage" and "private-clearance row" are undefined (EXT/TYPE/INCOMPAT). §33.7 marks both verbs **M0** (plan:9349–9350), but the bead sits under the M2 closer, and ADR-SURF-07 builds only the active allowlist (plan:7937) (LAG). Missing edges to BD-400 and BD-419 (DAG). 330 and 320 exist with exit 7. |
| BD-478 `car_fpp_v5_1` renderer | WP-15 / P3C | **Partly** | "Until OPEN-CARB-1 puts the edition's equations, term units and signs, eligibility, rounding and boundary cases in plan rule rows" (plan:5342–5343): the renderer is not buildable by design (EXT, owned by OPEN). GATE-CARB-01 is an M3 exit gate with kill "—" (plan:9759), so an OPEN-CARB-1 slip blocks M3 with no fallback (THR/structural). `CategoryInput` and `IssuerId` each appear once (plan:5402–5405) (TYPE). The v5.0 fixture has no content. "§22.9 oracle cases" do not exist in §22.9 (plan:5458–5482) (LAG). 125 is reused for "pinned, not admitted" (CODE). |
| BD-489 contractor registry, work orders | WP-15 / P3C | **Partly** | `WorkOrder { occurrence, unit, maps, smz, rx, bucking, destinations }` (plan:5796–5797) has no contractor field and there is no award type, so "award only while … current, otherwise 414" has no object (TYPE/INCOMPAT). "Capacity current" has no measure (THR). `CertKind` and `RxId` are undefined (plan:5787, 5797) (TYPE). An agent's `contractor verify` has no code (CODE). No verb issues a machine command, so the 420 fixture has no input. BD-402 already owns outbox work orders and 420 (DAG/ownership). No fixture values and no e2e (DW). |
| BD-515 EBITDA → distributable-cash bridge | WP-16 / P3C | **Partly** | ADR-ACCT-08 says "typed steps" (plan:5995–6000), but §25.4 has no bridge type, and `CompanyPeriod` (plan:6487) has no EBITDA field (TYPE). "± working-capital change" has no sign convention (INCOMPAT). "Preserves the … arithmetic" with no numbers, and KA-ACCT-1…5 (plan:6229–6245) have no bridge case (DW). "As-of incompatible version refuses 512", but 512 is `MetricWithoutRulesVersion` (plan:6192) (CODE). |

**Kinds across the 9 Partly fresh beads.**

| Kind | Beads | Count |
|---|---|---:|
| TYPE or INCOMPAT | all but BD-296's core | 8 |
| DAG | BD-193, 211, 296, 431, 489 | 5 |
| CODE | BD-211, 478, 489, 515 | 4 |
| THR | BD-193, 211, 296, 478, 489 | 5 |
| DW | BD-296, 489, 515 | 3 |
| LAG | BD-030, 193, 211, 431, 478 | 5 |
| EXT | BD-431, 478 | 2 |
| LAYER | BD-211 | 1 |

---

## 6. ADR justification

### 6.1 Regression ADRs (R2 grade against R3 grade)

| ADR | Section, line | R2 | R3 | *Why* (quoted, abridged) | Rejected (each with reason?) | Note or fix |
|---|---|---|---|---|---|---|
| ADR-DATA-04 | P5B §33.3, plan:9080 | Pass (polish) | **Pass** | "federal data infrastructure is eroding now (§33.1), and both FIADB … and Southern price series … revise published values, so resolving against a live URL would score forecasts against numbers that did not exist at registration (INV-P4)" | 2/2: "links vanish or silently revise"; "moves targets after registration" | R2's polish was applied. The *Why* is one long sentence carrying two reasons. |
| ADR-SCOPE-02 | P5A §31.3, plan:8546 | Partial | **Pass** | "mining's constraint was closure, not typing speed … so the control bounds what is open, and an unplanned crate or verb fails CI. The alarm does not block, as M0 needs 11 crates." | 2/2: "blocks M0's 11-crate atlas"; "invite standing amendments instead of closing crates" | The "≤ 12" headroom is not argued (nit). |
| ADR-CLAIM-06 | P2 §7.3, plan:707 | Partial | **Pass** | "under misspecification one posterior concentrates on the KL-nearest wrong model … Separate layers fail visibly …" (3 sentences) | 2/2: "it hides misspecification and keeps no per-member record"; "no decision rule" | — |
| ADR-ACCT-04 | P3C §25.3, plan:5969 | Fail | **Pass** | "FA's 13 units have no timber quantity. Money-only legs let M4 book certified dollars while the volume ledger conserves timber …" | 3/3: memo text "FA cannot check"; forking "KILL-FA-BRIDGE forbids"; waiting "blocks tested money accounting" | — |
| ADR-OBL-03 | P3C §23.3, plan:5537 | Fail | **Pass** | "adoption is the owner's priced choice, made by weighing premiums, market access and costs. After it, a breach is a certifier's finding, not a cost to trade." | 2/2 | — |
| ADR-OBL-04 | P3C §23.3, plan:5542 | Fail | **Pass** | "regulators, certifiers and Nations make those determinations, and the system has no authority to. A state shows whether the record is current, stale, conflicted or missing …" | 2/2: "a form is an `Assertion`"; "hides stale and conflicted support" | Nit: "(R2 §1.8)" and "(R2 §1.9)" cite review rounds in normative text (plan:5544, 5548; also 5517, 5525). That is review history, which R3_RULES §1.4 says to remove. |
| ADR-MKT-05 | P3B §19.8, plan:4555 | Fail | **Pass** | "A paid series' licence forbids redistribution, and everything derived from it inherits the limit, including fitted parameters and replay bundles." | 2/2: caching "breaks the licence ceiling (251)"; fitted parameters "leaks the series" | — |
| ADR-VAL-02 | P3B §20.7, plan:4805 | Fail | **Pass** | "$35/ac/yr at 5% subtracts $700/ac and turns KA-1a's +$333.53 into −$366.47 … Carry can decide the sign" | 2/2 | Re-derived: 35/0.05 = 700, and 333.53 − 700 = −366.47. |

### 6.2 Fresh ADRs

| ADR | Section, line | Grade | *Why* | Rejected | Fix (if any) |
|---|---|---|---|---|---|
| ADR-CARB-05 | P3C §22, plan:5313 | **Partial** | 2 sentences: "each member answers a different question … Merging lets one answer stand in for another at release." | "one reconciled carbon balance (128)": a code, no reason | Write: "Rejected: one reconciled carbon balance, which lets a buffer or provision stand in for a credit at release (128)." The "(FM plan :3606–3609)" cite is lineage only. |
| ADR-DEC-05 | P3B §26, plan:6396 | **Pass** (thin) | 2 sentences: "The body rehearsed in Sim is the body ratified and released … Rehearsal therefore tests …" | 1/1: "let rehearsal pass fields release never checks" | — |
| ADR-FCST-04 | P2 §10.3, plan:1318 | **Pass** | Several sentences: Ville under monitoring; non-multiplying shared shocks (E[E²] = 2); worst-value imputation keeps validity | 2/2 | KAT re-derived: (0.2 + 0.1 − 0.1 − 1)/4 = −0.2, so x = 0.4. |
| ADR-FIELD-06 | P3C §24, plan:5763 | **Pass** | "a lost acknowledgement must not become a second crew. The receiver may act before its ack arrives …" | 1/1 | It restates ADR-AUTH-05 (P4 §28, plan:7461), "Stable occurrence identity". The duplication is DEDUP's concern. |
| ADR-GUARD-03 | P2 §11.3, plan:1698 | **Pass** | 1 sentence with three clauses: "agents branch on the exit code alone; an honest unknown sent as a refusal would be retried … and a partial result sent as exit 0 would be acted on as whole." | 1/1 | — |
| ADR-GUARD-04 | P2 §11.3, plan:1705 | **Partial** | 1 sentence, two reasons: "consumers match keys exactly … a flag that could ever be true would make the system a party to a claim …" | `certification_claim` and `disclosure_claim`: only "(superseded spellings; X6:42)", a history label; `appraisal_opinion` is reasoned | Say why the current spelling won, for example "names the act, not the document". |
| ADR-MILL-01 | P3B §18, plan:4292 | **Pass** | 2 sentences | 2/2 | — |
| ADR-MILL-04 | P3B §18, plan:4305 | **Pass** | 2 sentences | 2/2: "cannot close mass (173)"; "double count revenue (172)" | — |
| ADR-RISK-01 | P3C §21, plan:4996 | **Pass** | 2 sentences with arithmetic | 2/2 | Re-derived: 41(1 − (40/41)³⁰) = 21.45 distinct years, and 1 − (40/41)³⁰⁰ = 99.94%. |
| ADR-SCHED-02 | P3A §16.3, plan:3532 | **Pass** | 2 sentences: different semantics, and "Pairwise LPs sit 50–64% above the integer optimum (B4 §3.1)" | 3/3 | The evidence figure is inline; the B4 cite is lineage. |
| ADR-SUP-02 | P2 §9.3, plan:1187 | **Pass** | 1 sentence, three reasons | 2/2 | — |
| ADR-SURF-06 | P4 §29, plan:7934 | **Partial** | 1 sentence: "18/20 cannot separate 0.85 (P = 0.405) from 0.95 (P = 0.925) (B7 T4), and a breach is a mechanism defect." It does not argue the "one gate" half. | "one pass rate mixing breaches with usability": no reason | Re-derived: P(≥18/20 \| 0.85) = 0.405 and P(≥18/20 \| 0.95) = 0.925. Add: "a single breach averages away among usable tasks, and a security defect must fail alone." |

### 6.3 Whole-plan ADR screen

Script: `probe3/scripts/adr_sweep.py` over §0–§41 of the snapshot. It found 220 bullet ADRs; the three section-form ADRs (ADR-NAME-01, ADR-WEDGE-01, ADR-UA-01) were checked by hand.

- **Labels.** 0 ADRs lack a *Why* or a *Rejected* label.
- **Whys under 15 words.** All three are P4:
  - ADR-AUTH-04 (plan:7457): "two 70-ton intents each fit a 100-ton line but not together".
  - ADR-AUTH-10 (plan:7480): "$10 of cash for $10 less inventory nets to zero".
  - ADR-GYM-14 (plan:6707).
  - Each is a real reason but a single clause, so Partial-risk.
- **Rejected text under 8 words: 18 ADRs.** These are candidates for code-only or label-only rejections, not grades:
  - P2: ADR-GUARD-01, 02, 05; ADR-LEDGER-02
  - P3C: ADR-CARB-05, 06, 07; ADR-FIELD-05; ADR-OBL-05, 07, 08; ADR-RISK-09
  - P4: ADR-AUTH-08; ADR-SURF-04, 05, 06, 07
  - P5A: ADR-FSIM-04
- **Single-sentence Whys:** about 69 of 220 by heuristic. Most carry two or more reasons, like ADR-GUARD-03 and ADR-DATA-04.

**Verdict.** Round 3 met R3_RULES §1.3 across the plan. Round 4 polish is concentrated in P3C §21–§24 and P4 §28–§29 rejection lines.

---

## 7. DAG results

### 7.1 Generator

```
$ python3 -I planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md
exit=0            (stderr empty: 0 warnings, including 0 §41.2 cross-WP warnings)
- 503 beads; 1475 dependency edges; 0 cycles; 0 unknown dependencies.
- Milestone closure: 124 exit-gate runs (gate_beads.tsv) match §40's exit-gate lists; each run bead is under its
  milestone's exit bead (BD-330, BD-349, BD-348, BD-499, BD-529) and under no earlier one.
- Root beads (no dependencies): BD-001, BD-115.
- Longest dependency chain: 79 beads (BD-001 → BD-028 → BD-010 → … → BD-517 → BD-529).
- (no "Isolated beads" line: none)
```

It was run at 13:59:08 and again at 14:03:25, after `beads.tsv` was rewritten at 14:00:22. The two outputs are byte-identical.

### 7.2 Orphans (own check)

An orphan here is a non-exit bead that no bead depends on and that is not an ancestor of a milestone closer. That is stricter than `gen_beads.py`'s "isolated" test, which requires no edges at all. Script: `probe3/scripts/orphans.py`.

```
wp exit beads (README): BD-029 BD-059 BD-089 BD-119 BD-149 BD-189 BD-229 BD-269 BD-299 BD-329 BD-349 BD-389 BD-419 BD-439 BD-469 BD-499 BD-529
beads with no dependents: 1 ['BD-529']
orphans (non-exit, no dependents, not under any milestone closer): 0 []
beads not under any milestone closer: 0 []
WP exits not under a closer: []
```

**Milestone placement** (`probe3/scripts/milestone_check.py`):
- No bead titled for a later milestone sits first under an earlier closer.
- Beads sit first under M0: 163, M1: 140, M2: 130, M3: 40, M4: 30.
- Three beads sit under a closer earlier than their WP's milestone, all by design: BD-330 (the M0 closer), BD-331 (GATE-WEDGE-01 at M0) and BD-500 (GATE-FA-02 at M0).

### 7.3 Missing semantic edges

The generator checks syntax only. For each sampled bead, the forks listed the types, codes and engines its done_when tests, and I checked ancestry by script (`probe3/scripts/edges.py`). All 21 edges below are confirmed missing: "reaches?" = False.

| Bead | Missing ancestor | What it needs from it |
|---|---|---|
| BD-105 (and its WP-03 root BD-090) | BD-031, BD-033, BD-042 | `ForestTime`, `ExactQty` and `EvidenceClass` in the S0 DTOs |
| BD-212 | BD-221 | §14.7 VOI engine (gap 166 → `decision voi`) |
| BD-200 | BD-274, BD-286 | the WP-08 e-process behind "E ≥ K/0.05" |
| BD-522 | BD-518 | G-QOE-1 (198) |
| BD-512 | BD-509 | §857 arithmetic and the 509 gate |
| BD-504 | BD-502, BD-503 | the `fa --json` client and pin; the §25.4 outcome table |
| BD-464 | BD-059, BD-061 | `MeasUnit`, `EvidenceClass`, `Digest32`; CAS |
| BD-052 | BD-090 | `DataLaneProvenance`. BD-090 is an internal WP-03 bead, not an interface bead. |
| BD-008 | BD-028 | the M0 std-only registry parser (527) |
| BD-193 | BD-196, BD-195 | `MarketNode.opened_at`; logging cost cards |
| BD-296 | BD-186, BD-285 | the FIA forecast-registration verb; the cohort scorer |
| BD-431 | BD-400, BD-419 | G-PUBAUTH, label and use axes (§28.11) |
| BD-211 (not scripted) | WP-11 scheduler (BD-350/351) | "duals reported" on shared rows |

**Structural cause.**
- WP-03 starts in parallel with WP-01 through the interface bead BD-030 (ids only), yet §33.4/§33.8 S0 DTOs use `ExactQty`, `ForestTime`, `EvidenceClass` and `ProductClass`.
- Either the ingest roots depend on BD-059, or new named interface beads cover the §8 core types.
- A done_when → owner-bead ancestry audit should become a `gen_beads.py` check (§9, lead).

**Ownership gaps.**

| Feature or cluster | Problem |
|---|---|
| `registries/claim_ceiling.toml` and G-CEIL-1 (492) | No owning bead. Cited at plan:1761–1762, 1812, 10175–10176, 11999 and 12287; BD-040 only lists 492. |
| §30.6 P-8 canonical JSON | No owning bead. BD-464, BD-501 and BD-504 use it. |
| BD-449 / BD-460 | Malformed-row and 538 fixtures are duplicated. |
| BD-502 / BD-503 / BD-504 | The 504/505/506 lost-reply recovery is asserted three times. |
| BD-052 / BD-303 | Six-flag compile_fail and `empty_data` are tested twice. |
| BD-489 / BD-402 | Outbox work orders and 420 are owned twice. |
| BD-065 | Its done_when says "six-field SegmentKey" and "seven §10.6 fields" (LAG). |

---

## 8. Steady state

### 8.1 STEADY_STATE_R3.md (R2 snapshot → R3 snapshot, prose without §42)

- **Size.** Lines went from 10,263 to 11,751 (+14.5%): 2,185 removed and 3,673 added.
- **Churn.** Overall churn is 0.266, which is (removed + added) / (old + new). The tool's verdict is **STRUCTURAL**.
- **Highest churn.**

  | Section | Churn |
  |---|---:|
  | §2 (BET and gate alignment) | 0.654 |
  | §25 accounting | 0.630 |
  | §14 growth | 0.437 |
  | §16 scheduling | 0.436 |
  | §34 | 0.417 |
  | §3 | 0.412 |
  | §10 | 0.384 |
  | §13 | 0.382 |

- **Untouched:** front matter, §4, Appendices A, B, C and G.
- **Low churn:** §0 (0.026), §38 (0.026), §39 (0.056) and App. I (0.053).
- **Middle:** most Part III–V sections sit at 0.2–0.37, so they are still being rewritten, not polished.

### 8.2 Structural gaps versus polish, by part (from this sample)

| Part | Structural (changes an interface, a wire format, a milestone path or the DAG) | Polish (local) |
|---|---|---|
| **P2** §7–§12 | FMT-CAS-1 grammar absent on an interface bead (BD-061). Settlement update unit defined three ways, and `SettlementReceipt` lacks its bound fields (BD-432). NL-10 vs G-WORLD join rule (BD-030). GATE-FCST-02 "due plot", state and timing can hang M1 (BD-296). | `ProbeRef`, `Correction`, h₀ floor (BD-276); `DriftMonitor`, Aoa weights, cadence days (BD-274); `map` meet (BD-049); `CeilingId`; ADR-GUARD-04 rejection |
| **P3A** §13–§16 | — | Tile repair loop, tiling determinism, test tile cap (BD-357) |
| **P3B** §17–§20, §26 | §17.6 haul legs and freight card absent (BD-193). §17.3 `AuctionKind`, bid model and contract `SharedRow` arm (BD-211). `CandidateId` collision and the M2 → M4 Road-candidate link (BD-212). Mandate constraints outside `ConstraintRef` (BD-522). | GATE-MKT-03 "≥ 13" (BD-200); rounding scales (BD-200, BD-209); `Blake3`, `Bound`, `CertScheme`; "1.1 per $1m" |
| **P3C** §21–§25 | `WorkOrder` has no contractor and there is no award path (BD-489). No `CashBridge` type or KA (BD-515). GATE-CARB-01 has no kill while OPEN-CARB-1 can block M3 (BD-478, with lead §36). | `Sha256` vs `Digest32`, `CivilDate`, the Replan transition (BD-504); perimeter policy, gross-mismatch code, `TimeInterval` (BD-512); ADR-CARB-05 and the 7 short rejections |
| **P4** §27–§29 | `WorldKind` payload types `TruthCommitment` and `AnchorRef`, plus `TenantId` (BD-030). G-PUBAUTH "clean lineage" undefined (BD-431). MCP session mechanism (BD-405). | δ_c formula and n = 473 vs 475 (BD-247); ADR-SURF-06; three short Whys |
| **P5A** §30–§32, §34 | The §31.5 layer table has no M2–M4 crates (`fforest-capital`, `-woodflow`, `-mill`, `-value`), so the layering law cannot place BD-522's crate or BD-432's driver. | `class: EvidenceClass` vs `Color` and the study registry (BD-464); property → measurand table, half-width naming, `MaterialAxisBound` (BD-449) |
| **P5B** §33 | §33.7 resolver verbs at M0 while their beads are M2 (BD-431). | FMT-MILLEVT-1 keys, the NAICS → `ProductClass` map, code 260 (BD-105); KAT wording (BD-432) |
| **Lead / beads** | 21 missing semantic edges in 12 of 28 sampled beads. Missing named interface beads for the §8 core types used by WP-03. Two unowned features (G-CEIL-1, P-8). Four double-owned test clusters. | GATE-REG-01 code (BD-008); e2e root path (`e2e/` vs `scripts/e2e/`); BD-065 field count |

### 8.3 Whole-plan screens (context for R4, not graded defects)

- **Lineage cites in prose §0–§41** (`probe3/scripts/extcite.py`):
  - 44 `B<n>:<line>` cites, 11 of them in §17;
  - 106 sibling `file:line` cites (§14: 21, §25: 20, §31: 14, §30: 11, §32: 11);
  - 6 `mining §`/`plan:` cites;
  - 92 `[U]` markers.
  - In the sample, every such cite in a probed bead's section had its content inline except three: BD-431's G-PUBAUTH "(X5 E)", BD-274's `DriftMonitor`, and BD-504's FA oid.
- **Undefined-name screen** (`probe3/scripts/undef_types.py`):
  - 165 CamelCase names in field-type position in code blocks, excluding `*Id`, `*Ref`, `*Digest` and `*Hash` names (covered by the §12.4 typed-id rule), have no `struct|enum|type|trait` definition.
  - Some are defined in prose: `KnowledgeState` at plan:780, `Label` at plan:7701, and the `RecordKind` variants in a comment at plan:1902.
  - The sample confirmed these as real: `CivilDate`, `TimeInterval`, `Blake3`, `TruthCommitment`, `QuantityKind`, `CertKind`, `Bound`, `CertScheme`, `LotLineage` (1 hit), `DayOfYear` (1 hit).
  - Densest sections: §17 (13), §15 (13), §27 (13), §11 (13), §14 (12), §8 (15). The per-section list is in `probe3/undef_types.txt`.

---

## 9. Routing by part (round 4)

Each row gives a defect, its plan line, the needed fix and the beads it affects.

| Part | plan:N | Defect (kind) | Needed fix | Bead(s) |
|---|---|---|---|---|
| **P2** | 1908, 12014 | FMT-CAS-1 is one comment (TYPE/INCOMPAT) | Write the grammar: `leaf = derive_key("FMT-CAS-1/leaf")(chunk)`; `node = derive_key("FMT-CAS-1/node")(u8 level ‖ u64le len ‖ ≤16 child digests in order)`; a short last group as is; empty object = node(0, 0); write order chunks → nodes → root; path `cas/<hex[0:2]>/<hex>`. Add an independent golden for 0 B, 1 B and 4 MiB + 1 B. | BD-061 (interface), ingest writers |
| P2 | 1320–1324, 1482–1483, 1589 | Update unit defined three ways (INCOMPAT) | Define one `UpdateUnit` (a quarter merge of snapshot blocks, unless registered conditionally independent). Key `SettlementReceipt`, monitors and BD-432's "once per …" on it. | BD-432, 274, 285 |
| P2 | 1434–1435, 9458 | `SettlementReceipt` lacks snapshots, slot states and resolution refs, and has no FMT id (TYPE) | Add `snapshots: Vec<SnapshotId>` and `slots: Vec<(ForecastId, SlotState { Resolved{resolution: ClaimId} \| Missing \| Void \| Redacted })>`; define the roster digest preimage; register FMT-SETTLE-1 in App. H. | BD-432 |
| P2 | 1436, 1322 | `ScoringRule` has no weights option (TYPE) | Add `weights: Equal \| Volume`, or drop the clause. | BD-432, 285 |
| P2 | 852, 872 | NL-10 vs G-WORLD on joining Sim and Real (INCOMPAT) | Add a join table: same instance, non-Real → that variant; different instances or tenants → 114; Real+Sim → 114. | BD-030, 045 |
| P2 | 1429, 1961–1964 | `ForecastId` representation; `TenantId` absent from the prefix list (TYPE) | State digest or serial for `ForecastId` and `WorldId`, and add the `TEN` prefix for `TenantId`. | BD-030 |
| P2 | 1577–1580 | GATE-FCST-02: "due plot" and "one wedge state" undefined; availability vs strict rule; publication timing (THR/INCOMPAT) | Define due plot (INVYR + cycle within the next EVALID). Name the state, or a rule consistent with C052 (plan:11363–11364). Use the strict rule. Pass on 100% pre-publication registration, with the publication-time sensitivity filed as a dated addendum. | BD-296 |
| P2 | 1450, 1499, 752, 830/1501 | `ProbeRef` and `Correction` undefined; debit target unnamed; floor hard-coded (TYPE/THR) | Define `ProbeRef { measurement: MeasurementId, proposed_by, doc }`. Add `catch_all: ClaimId` to the case, with the debit superseding through `ClaimAssessment`. Use "the family's registered floor (default 0.05)" in both places. Give `Correction` a 2-line body. | BD-276 |
| P2 | 1480, 1475, 1473/1327 | `DriftMonitor` external; Aoa weights and folds; Race arms (EXT/THR/INCOMPAT) | Give `DriftMonitor`'s statistic and window in 2 lines. Default Aoa to equal weights with k = 5 spatial blocks. State that Race is one `BettingEProcess` at m = ½, and rewrite plan:1327's race missing-slot rule. | BD-274 |
| P2 | 1048, 1123, 1022 | `map` output class; "typed-in factor"; edge naming (INCOMPAT/LAG) | Give the signature `fn map(&Claim, &ConversionCard) -> Result<Claim, Refusal>`, with class = meet(input, card). Define a typed-in factor as a conversion naming no registered constant or `CardId`. Render the edge as `domain.<axis>`. | BD-049 |
| P2 | 1675, 1741 | Crate for `Epistemic` and `NoClaimFlags`; `CeilingId` (LAYER/TYPE) | Name the module (e.g. `fforest-claim::envelope_summary`) and define `CeilingId`. | BD-052, 303 |
| P2 | 1025 | `QuantityKind` undefined (TYPE) | Define it in §8.4. | BD-449 |
| P2 | 1705 | ADR-GUARD-04: the superseded-spelling rejection is a label | Add the reason the current spelling won. | — |
| **P3A** | 3764, 3756, 3746 | Repair loop hole; tiling not replay-stable; kill-cap mismatch (INCOMPAT/THR) | Repair moves a member of any violated row, ordered by (row id, least loss per violation). Map unit → tile by the TileId of its lowest CellId, and run BFS from the lowest unit id. Set `test_tile_cap = 3` for CHECK-01. After the kill, tiles are ≤ 50 or U_c comes from RationalDualCheck. | BD-357 |
| **P3B** | 3907–3908, 3814–3815, 4100–4107 | No haul-leg or freight type; `margin` has no value; "conditional" undefined; no haul verb (TYPE/THR/LAG) | Add `HaulLeg { kind: Loaded \| EmptyReturn \| Backhaul \| LoadDelay \| Queue \| Unload, rate: ClaimRef, per }` and `FreightCard`. Give `margin` a value or an OPEN-WOOD row. Conditional = bookable after `ready_at` or a seasonal mask. Name the M1 verb emitting `routes[]`. | BD-193 |
| P3B | 3993, 4146, 3601–3605, 4096 | `AuctionKind` and bid model; stress values; `SharedRow` contract arm; cost-plus refusals (TYPE/THR/CODE) | Define `AuctionKind`, plus a world-parameterised bid model with stressed counts {1, 2, 4, 8}. Add `SharedRow::ContractQuota` (with P3A), or move the duals to a WP-11 bead. Give the Sim-only and baseline case its own code. Drop the M4 covenant clause. | BD-211 |
| P3B | 3892, 4057, 2720, 4865 | M2 Road appraisal names an M4 `CapitalCandidate`; `CandidateId` collides (LAYER/TYPE) | Make `RoadAppraisal.candidate: RoadCandidateId` in `fforest-market::woodflow`, wrapped later by BD-519. Split into `ModelCandidateId` (§14) and `CapitalCandidateId` (§20). | BD-212, 519 |
| P3B | 3894 | The "without" re-solve is unnamed (INCOMPAT) | Name it, e.g. the §17.6 route set with the §16 schedule held fixed, and give its horizon. | BD-212 |
| P3B | 4664 | GATE-MKT-03 "≥ 13 informative mismatches" is wrong at λ = 1.8 (THR) | Replace with "≥ 8 consecutive (1.9⁸ = 169.8; 1.9⁷ = 89.4)", or state the λ that 13 assumes. | BD-206, 200 |
| P3B | 4599, 4471–4473 | `Blake3` undefined; rounding of non-terminating crossings; `CapacityBound` ends (TYPE/THR) | Use `Digest32`. Round half to even at the ExactQty or Money scale. Use min(S_last, D_last). | BD-200 |
| P3B | 6364, 4885, 4889, 4883, 6482, 4764 | Mandate payout and leverage outside `ConstraintRef`; `MandateObjectiveRef`, `Bound`, `CertScheme`; units (INCOMPAT/TYPE) | Add `ConstraintRef::Mandate(MandateTerm)`, tested on complete bundles. Define `MandateCardId`, `Bound` and `CertScheme`. Write "1.1 U per $1m" and give U's unit per objective. | BD-522 |
| P3B | 4713, 4721 | "H" undefined; the grid fixture is unnamed (TYPE/DW) | Define H. Name the 64-bin fixture (process, σ, terminal age) and its expected `unresolved` set. Print the exact rationals. | BD-209 |
| P3B | 4574 | `ResidueOutletRef` vs `Vec<String>`; `per` source (TYPE) | Define it or use `String`, and state `per` in the `From` impl. | BD-105, 199 |
| **P3C** | 5796–5797, 5787, 5826 | `WorkOrder` has no contractor; no award path; `CertKind` and `RxId` undefined; no code for an agent `verify` (TYPE/CODE) | Add `contractor: PrincipalId`. Award is `workorder prepare --contractor`, checking `expires > release` and `capacity ≥ order volume`. Define `CertKind` and `RxId`. An agent `verify` refuses 330. | BD-489, 402 |
| P3C | 5995–6000, 6487, 6229–6245, 6192 | No `CashBridge` type; WC sign; no KA; 512 scope (TYPE/DW/CODE) | Define `CashBridge { rules_version, basis, ebitda, wc_change /* increase negative */, cash_tax, other_op, sustaining_capex, growth_capex, debt_service_outside_ocf, reserve_change, financing_transfers, delta_value }`. Add KA-ACCT-6, where equal-basis harvest nets to $0 and an unequal basis leaves a residual. Extend 512, or add a code for as-of incompatibility. | BD-515 |
| P3C | 5342–5343, 5402–5405, 5458–5482 | Renderer blocked by OPEN-CARB-1; `CategoryInput` and `IssuerId`; v5.0 fixture; §22.9 cases absent; 125 reused (EXT/TYPE/CODE/LAG) | Add a code for "pinned, not admitted", or say 125 covers it. Define the two types and the v5.0 fixture rows. Put the oracle cases in §22.9, or drop the bead clause. | BD-478 |
| P3C | 6061, 6066, 6098, 6104 | SHA-256 values typed `Digest32` (TYPE) | Change `key_id` and `source_digest` to `Sha256`. | BD-504 |
| P3C | 6067, 6116; 6039ff | FA oid derivation; `CivilDate` (EXT/TYPE) | State the oid hash (FA anchor), or make `DocOid` opaque. Define `CivilDate` (proleptic Gregorian, `YYYY-MM-DD`). | BD-504, 505 |
| P3C | 6070–6073, 6120 | No transition table for Replan or Reversal (INCOMPAT) | Add a table: Replan → PlannedAtFa, keeping `Reviewed` unless authority changed; give the reversal key's family and generation. | BD-504 |
| P3C | 5982–5984, 6145–6148, 6078 | Perimeter and cost policies not among the ADR-ACCT-06 objects; control predicate; gross-mismatch code; `TimeInterval` (INCOMPAT/CODE/TYPE) | Add both policy objects. Control = `votes > ½` on an active edge inside the perimeter. Name the mismatch code. Use `Interval<ForestTime>`, half-open. | BD-512 |
| P3C | 5675 | Seeds' re-draw unstated (polish) | Say each seed re-draws units, kinds and footprints IID, and list the 6 terminal states. | BD-386 |
| P3C | 5313 | ADR-CARB-05 rejection is code-only | "… which lets a buffer or provision stand in for a credit at release (128)". | — |
| P3C | 5525–5548 | "R2 §1.8/§1.9" review-history cites in normative text | Remove, or cite the plan section. | — |
| **P4** | 7549 | `TruthCommitment` and `AnchorRef` undefined in `WorldKind` (TYPE/INCOMPAT) | Define `TruthCommitment { root: Digest32, sealer: … }`, `AnchorRef` (FMT-ANCHOR-1 high-water reference) and `WorldId`. | BD-030 |
| P4 | 7718 | G-PUBAUTH "clean lineage" undefined (EXT/TYPE) | Clean lineage = the join of labels over the session principal's AccessEvents since open, plus cached derivatives, is ≤ `tier: Public` with empty walls, NDAs and tenants; otherwise 320. Define "private-clearance row". | BD-431, 400 |
| P4 | 8105–8107 | MCP session mechanism; hidden-flag list; 571 predicate (INCOMPAT/THR) | The stdio sidecar inherits `FFOREST_SESSION`. Mark the flags in the registry (`grant_flag: true`) and name them. 571 fires on an FMT-ENV-1 parse failure, truncation or length mismatch. | BD-405 |
| P4 | 7277, 7302–7307 | n = 473 vs service sizing 475; δ_c formula; pre-run cost (INCOMPAT) | Pin the planted requests to one n, and state P(pass) at that n. Give δ_c = max_j(threshold_j + 0.180·SD_j − Δ̂_j) from the pre-run. Add the pre-run cost. | BD-247, 240 |
| P4 | 7934; 7457, 7480, 6707 | ADR-SURF-06 rejection with no reason; three one-clause Whys | Add the reasons (see §6.2–§6.3). | — |
| **P5A** | 8603–8611 | §31.5 layer table lists no M2–M4 crates (LAYER) | Add rows for `fforest-capital`, `-woodflow`, `-mill`, `-value`, `-schedule`, `-hazard`, `-obligations`, `-authz`, `-effects`, `-field` and `-carbon`, with their permitted dependencies. Home the settlement driver at layer E or U (e.g. `fforest-cli::forecast_settle`). | BD-522, 432, 212 |
| P5A | 8886, 8896, 8897 | `class: EvidenceClass` cannot be "Estimated"; no study registry (TYPE) | Use `color: Color` (Estimated only). Add study rows (output measurand and `MeasUnit`, each axis's unit and kind) to the §32.8 table or `registries/studies.toml` (App. H). | BD-464 |
| P5A | 8808, 8815, 8926, 8928 | No property → measurand table; 538 keys; half-width vs width; `MaterialAxisBound` (TYPE/INCOMPAT) | Add the table (property → QuantityKind, dimension, unit). List the normalised forbidden keys. Rename to `half_width`. Use the core `ValidityBox` or get a lead ruling. | BD-449, 460 |
| **P5B** | 9416–9419 | FMT-MILLEVT-1 key names; 260 misused (INCOMPAT/CODE) | List the TOML keys and types: `notice_days` = effective − document date. Give malformed events a P5B code (exit 8). | BD-105 |
| P5B | 9412–9421 | No NAICS/TPO → `ProductClass` map (INCOMPAT) | Add the table: 321113 → Sawlog (and ChipNSaw by TPO share); 321212 and 321219 → Panelwood; 3221 → Pulpwood; EIA-63C → Pelletwood. Add a multi-class rule. | BD-105 |
| P5B | 9349–9350 | Resolver verbs at M0 vs beads at M2 (LAG) | Set the verbs to M2, or add M0 beads for `list` and `snapshot`. | BD-431, 420, 422 |
| P5B | 9461–9462 | KAT quantity unnamed (DW) | Write "`d_mean` = 0 then 1 (x = 0.5 then 1)". | BD-432 |
| **Lead P6** | 9759 (§36) | GATE-CARB-01 kill "—", so M3 can hang on OPEN-CARB-1 | Add a KILL with a fallback (render stays refused, and M3 closes on a recorded Fail), or move the gate to M4. | BD-478 |
| **Lead P01 / P7** | 10511 (§42), §0.5 | GATE-REG-01 has no refusal code (CODE) | Assign e.g. `FFOREST-REF-528 RegistryCitationMissing` (exit 8). Per H.1 row, state the required citation and the plan file path. | BD-008, 026 |
| Lead beads | `beads.tsv` | 21 missing edges (§7.3) (DAG) | Add BD-031/033/042 (or BD-059) to BD-090 and BD-105; BD-221 → BD-212; BD-518 → BD-522; BD-509 → BD-512; BD-502 and 503 → BD-504; BD-059 and 061 → BD-464; BD-090 (as an interface bead) → BD-052; BD-028 → BD-008; BD-196 and 195 → BD-193; BD-186 and 285 → BD-296; BD-400 or 419 → BD-431. Move BD-200's e-value clause to BD-206. | as listed |
| Lead beads | — | Unowned features | Add a bead for `claim_ceiling.toml` and G-CEIL-1 (492), with an `AboveCeiling` case in BD-052. Add a WP-00/01 bead for §30.6 P-8 canonical JSON, cited from BD-464, 501 and 504. | new |
| Lead beads | — | Double-owned tests | Keep 504/505/506 recovery in BD-503; malformed-row and 538 fixtures in BD-460; flag compile_fail in BD-052; work orders and 420 in BD-402. Fix BD-065 "six-field". | BD-449/460, 502–504, 052/303, 489/402, 065 |
| Lead tools | `gen_beads.py` | Semantic edges are not checked | Add a check that maps each type, code or verb a done_when names to its owning bead, and requires that bead as an ancestor (warning first, then exit 5). | all |
| Lead beads | §42 | Two e2e roots | Pick `e2e/` or `scripts/e2e/` (4 beads use the latter, 12 the former). | BD-061 etc. |

---

## 10. Is the plan ready for bead conversion?

**No, not yet. It is close, and what remains is bounded.**

**What R3 achieved.**
- No sampled bead is No (R2 had 9 of 12).
- R2's twelve beads are now buildable (11/12).
- ADR justification is met plan-wide: 17/20 sampled pass, and every one of the 223 ADRs carries a *Why* and a *Rejected* label.
- The R2 systemic breaks (the mill layer cycle, the `ForecastStreamSpec` rename, the core `ValidityBox`, `UnitId` for units, and the removed L-04 types) are gone.
- The DAG has no cycles, warnings or orphans.

**Why it is not ready.**
1. **A random bead is buildable only 44% of the time** (7/16; 95% CI 23–67%). The R3_RULES §3 sweep reached the beads the probe named, not the rest.
   - Undefined cross-bead types and formats dominate: FMT-CAS-1 on a named interface bead, `WorldKind`'s payloads in every Claim, `SettlementReceipt`, `CashBridge`, `WorkOrder`'s contractor, `AuctionKind` and the haul legs.
   - Converting now would hand agents beads whose interfaces they must invent, and two agents would invent them differently.
2. **The dependency graph is under-connected.** 12 of 28 sampled beads miss an edge to the bead that builds what they test, and two features have no bead at all. A swarm scheduled from this DAG would start beads before their inputs exist.
3. **Churn is still structural** (0.266; §2 and §25 above 0.6). The parts with structural gaps above (P2 §10/§12.4, P3B §17, P3C §24–§25, P4 §28–§29, P5A §31.5) are still moving.

**What R4 must do before conversion.** These are in addition to the planned cross-part de-duplication.
- (a) Run a whole-plan undefined-type pass, starting from `probe3/undef_types.txt`. Treat every field type in a code block as needing a definition or a typed-id rule.
- (b) Write the wire grammars of FMT-CAS-1, the settlement receipt and the update unit, and the `WorldKind` payloads.
- (c) Add the 21 edges, the two owner beads and the four single-owner rulings, and extend `gen_beads.py` with a semantic ancestry check.
- (d) Give GATE-CARB-01 a kill, and settle GATE-FCST-02's timing so that no milestone can hang on an external calendar.
- (e) Apply the 3 ADR polishes and the 18-ADR rejection screen.

**Exit test for R4.** A fresh uniform sample of at least 16 beads at ≥ 80% pass, no TYPE/INCOMPAT gap on a named interface bead, and `gen_beads.py` with semantic edges at exit 0. At that point the plan is ready for `br` conversion.

---

## Method and reproducibility

- **Scripts** (in `$BUILD_SSD/tmp/probe3/scripts/`, all run with `python3 -I`):
  - `sample.py`: the sampling script in §3.
  - `orphans.py`: §7.2.
  - `milestone_check.py`: milestone placement.
  - `edges.py`: the 21 missing-edge checks.
  - `adr_sweep.py`: ADR labels and length.
  - `extcite.py`: lineage-cite census.
  - `undef_types.py`: undefined-name screen.
- **Outputs:** `sample_out.txt`, `sample_rows.txt`, `gen_out.md` (13:59:08), `gen_out2.md` (14:03:25), `beads_1400.tsv`, `undef_types.txt` and `suspicions.md` (14:00:19, before any sampled section was read).
- **Grading.** Bead grading was split across five read-only sub-probes, each given the R2 method. Every load-bearing claim used here was re-checked against the snapshot by the lead prober, including:
  - plan:4664, 8603–8611, 9349–9350, 5796, 9759, 1908, 7549, 991/993/8886, 6066/973, 1434–1435 and 1482;
  - the absence of definitions for `WorldId`, `TenantId`, `TruthCommitment` and `AnchorRef`;
  - all 21 ancestry pairs;
  - the beads that mention `claim_ceiling` or G-CEIL.
- **Arithmetic re-derived:** every KA cited in §4–§6, including binomial tails, one-sided Clopper–Pearson bounds, the timing KAT in exact fractions, the shadow-price step and LP dual, the elimination and §857 fixtures, the FMT-FAKEY-1 golden, the BlockPair e-path, and the GATE-MKT-03 count.
