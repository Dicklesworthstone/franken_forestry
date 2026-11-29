# H_LEDGER: hypothesis ledger for Q-001

Session `RS-20261127-how-should-frankenforestry-be`. This file reconciles the br ledger in `planning/brenner/.beads/` with what the session decided. Every H bead and Q-001 (`bb-h4y`) is now closed. Each one carries a `verdict:<word>` label, notes that cite the evidence and the plan section, and a typed close reason.

**Precedence (later overrides earlier).** (1) B-pass analyses `analyses/B1…B7_*.md`; (2) cross-examinations `analyses/X1…X7_*.md`; (3) the lead's binding rulings `analyses/ADJ_lead_X1-X7.md`; (4) `distillations/meta_synthesis.md` and `distillations/disagreement_register.md`; (5) the adopted plan `planning/snapshots/plan_after_R8.md`, whose Appendix A.2 is the final register. Section numbers below refer to `plan_after_R8.md`.

## Counts by verdict

| Verdict | H beads |
|---|---|
| SURVIVE | 13 |
| DOWNGRADE | 15 |
| KILL | 15 |
| MERGED | 1 |
| UNRESOLVED (left open) | 0 |
| **Total H beads** | **44** |

Q-001 (`bb-h4y`) is closed as answered (`verdict:answered`), so the ledger holds 45 closed beads.

By pass:

| Pass | Survive | Downgrade | Kill | Merged | Total |
|---|---|---|---|---|---|
| H-000 | 1 | 0 | 0 | 0 | 1 |
| H-B1 | 3 | 2 | 3 | 0 | 8 |
| H-B2 | 2 | 2 | 2 | 0 | 6 |
| H-B3 | 2 | 3 | 2 | 0 | 7 |
| H-B4 | 0 | 1 | 3 | 1 | 5 |
| H-B5 | 1 | 2 | 2 | 0 | 5 |
| H-B6 | 1 | 4 | 1 | 0 | 6 |
| H-B7 | 3 | 1 | 2 | 0 | 6 |
| **All** | **13** | **15** | **15** | **1** | **44** |

## Closeout figures

- **Killed:** 15. **Downgraded:** 15. **Merged:** 1 (H-B4-D into H-B4-E). **Survived:** 13. In all, 31 of 44 hypotheses were refuted in whole or in part.
- **Refute attempts: 87 recorded, plus 2 pre-checks.**
  - *B-pass refuter-first tests, 44.* Each of the 43 pass hypotheses was attacked in its pass's §3. The authors killed 15, downgraded 14 and kept 14 as SURVIVE (amended). H-000 was tested at toy scale in `B3_gym.md` §3.7 (PROBE P5): the in-model winner flips in 1 of 3 plausible classes, which is not a majority, so its falsifier did not fire.
  - *Cross-examinations, 43 dispositions (X1–X7).* 22 upheld the B verdict and 17 amended it. 4 reversed it in part: X3 partly resurrected H-B4-C, X3 downgraded H-B4-E, X4 downgraded H-B5-E's confidence from high to medium, and X6 downgraded H-B6-D. X3 also upheld the H-B4-A kill while partly resurrecting it. These counts match plan App. A.3.
  - *Q-001 falsifiers (a) and (b), pre-checked, 2.* Neither fired (plan App. A.1).
- **Verdicts that changed after the B pass, 3:**
  - H-B4-E: SURVIVE to DOWNGRADE (X3, ADJ X3 #4, DR D-3).
  - H-B6-D: SURVIVE to DOWNGRADE (X6, ADJ X6, DR D-2).
  - H-B4-D: DOWNGRADE to MERGED into H-B4-E (X3 A4, ADJ X3 #4).
  - H-B5-E stays SURVIVE. ADJ X4 #1 overrode X4: the wedge stands, at medium confidence.
- **Third alternatives whose title says "Third alternative": 3.** H-B3-E (DOWNGRADE); H-B6-D (DOWNGRADE); H-B7-D (SURVIVE).
  - 4 more beads have `origin: third_alternative` in their description but not in their title: H-B1-F (SURVIVE); H-B2-F (SURVIVE); H-B4-E (DOWNGRADE); H-B5-E (SURVIVE). Counted by origin, there are 7: 4 survive and 3 downgrade.
- **Kills with a partial resurrection, 2.**
  - H-B4-A is the certified default when the shared-row checker passes (§16.3 ADR-SCHED-01).
  - H-B4-C survives as uncalibrated Layer-2 market response families (§19.8 ADR-MKT-01).
- **Mixed verdicts recorded under their dominant label:**
  - H-B3-A: SURVIVE as the kernel; the agent-every-step default is killed.
  - H-B3-D: KILL as the gym; the seal and the forecast ledger are kept.
  - H-B3-G: KILL as confirmation; discovery fixtures are kept.
  - H-B7-C: KILL in Real; it survives in Sim.
  - Each bead's notes state both halves.

## Unresolved

None. No bead is left open or labelled `verdict:unresolved`. In every case where sources conflict, a higher-precedence source settles it explicitly:

- **H-B5-E.** X4 says DOWNGRADE (high to medium). ADJ X4 #1 rules that it "stands as the wedge at medium confidence", and plan App. A.2 says SURVIVE amended, medium.
- **H-B4-D.** Plan App. A.2 lists "DOWNGRADE, amended" with the role "Merged into H-B4-E". ADJ X3 #4 says "H-B4-D merged into E", and X3 says "one bead live, the other superseded".
- **H-B4-E and H-B6-D.** Each B pass said SURVIVE. ADJ and the plan both say DOWNGRADE.

## Ledger

Key: B1…B7 = `analyses/B*_*.md`; X1…X7 = `analyses/X*_*.md`; ADJ = `analyses/ADJ_lead_X1-X7.md`; DR = `distillations/disagreement_register.md`; MS = `distillations/meta_synthesis.md`; Plan = `planning/snapshots/plan_after_R8.md`. Each bead's br notes hold the full evidence line.

| Bead | H | Title | Verdict | Evidence | Plan section |
|---|---|---|---|---|---|
| `bb-2wm` | H-000 | A fast-and-honest timberland gym needs sealed misspecified truth families plus a real-data forecast registry | **SURVIVE** | B3 §3.7 PROBE P5 (flip in 1 of 3 classes, falsifier not fired); X4 §3.1 + ADJ X4 #2 narrow leg (ii); MS items 1, 3; Plan App. A.1 SURVIVE (amended) | §27.6, §27.20 GATE-GYM-FAM-01, §2 BET-1; §10.2, §33.3 ADR-DATA-03 |
| `bb-u74` | H-B1-A | Copy franken_mining's substrate posture verbatim (asupersync 0.6.2+patch, fsqlite projection, FrankenSim lift-only, FA subprocess, 59-crate LOC envelope) | **DOWNGRADE** | B1 §0/§5 DOWNGRADE; X2 §5 UPHOLD (0.6.2 pin lags 0.7.0; LOC budgets waived; fmine-crs lacks rasters); ADJ X2 UPHOLD | §30.3 ADR-SUB-01 (Pattern posture) |
| `bb-6zj` | H-B1-B | Make FrankenForestry a FrankenSim domain (path deps on fs-evidence/fs-matdb/fs-system/fs-porous, nightly toolchain, forestry physics as new fs-* crates) | **KILL** | B1 §0/§5 KILL (M0-M3); X2 §3/§5 UPHOLD (E139-E140 menu, dual asupersync, nightly, 0/27 L3+); ADJ X2 UPHOLD | §32.3 ADR-FSIM-06; §30.3 ADR-SUB-04 |
| `bb-3cu` | H-B1-C | Choose posture per dependency closure: stable runtime-free kernel graph, one asupersync 0.7.0 crate, file-level FrankenSim lifts, separate worker/ingest workspaces | **SURVIVE** | B1 §0/§5 SURVIVE (amended); X2 §2 E-03/§5 AMEND; ADJ X2 AMEND (rider OPEN, UA-FSCI-1, Ed25519 row, ingest separate); DR D-4, D-14 | §30.3 ADR-SUB-01..03 |
| `bb-8fs` | H-B1-D | Admit the pure-Rust geo ecosystem (geo, proj4rs, tiff, las/laz, shapefile, geozero) on a dependency allowlist | **KILL** | B1 §0/§5 KILL (allowlist convention); X2 §3/§5 UPHOLD narrowed (tiff in ingest = OPEN); ADJ X2 UPHOLD narrowed | §13.3 ADR-LB-06; §30.3 ADR-SUB-03 |
| `bb-9w6` | H-B1-E | Build fforest-geo as a full in-kernel GIS (CRS, polygon overlay, GeoTIFF/COG, LAS/LAZ, GeoPackage, shapefile); sim and gym operate on coordinates | **DOWNGRADE** | B1 §0/§5 DOWNGRADE; X2 §5 UPHOLD (no FS decision needs runtime CRS; E253, E255); ADJ X2 UPHOLD | §13.3 ADR-LB-02, ADR-LB-03 |
| `bb-q3m` | H-B1-F | Geometry is a compile step: an ingest compiler emits a sealed Landbase (cells, stands, parcels, road graph, coverage fractions, area-error claims); kernel and gym never see coordinates | **SURVIVE** | B1 §0/§5 SURVIVE (amended); X2 §2 E-01/§5 AMEND (10 m -> 30 m); ADJ X2 AMEND (30 m + terrain, topology, bearings, opening history); MS consensus | §13.3 ADR-LB-01..05; §9.3 ADR-SUP-01 |
| `bb-bwu` | H-B1-G | Put every forestry card (wood, bark, soil, fuels, allometry, taper, site index, growth, kiln schedules) into FrankenSim matdb as the single corpus | **KILL** | B1 §0/§5 KILL; X2 §3/§5 UPHOLD (matdb.pack frozen v8, D6 cap, Rule 2); ADJ X2 UPHOLD | §32.3 ADR-FSIM-03 |
| `bb-oex` | H-B1-H | Upstream only physical-property card data with oracle tests via FrankenSim's patch lane; biological/economic/operating cards stay in a forestry sealed corpus in matdb-compatible format | **SURVIVE** | B1 §0/§5 SURVIVE (amended, Data posture); X2 §2 E-05/§5 AMEND; ADJ X2 AMEND (soil vG downstream; GATE-CARD-01a/01b) | §32.3 ADR-FSIM-01, -02, -04; §2 BET-7 |
| `bb-3x9` | H-B2-A | Run FVS variants as the growth engine over FVS tree lists (incumbent tool) | **KILL** | B2 §3.2/§5 KILL engine (binary PLANT(13), INW-only ffert.f); X7 §3/§5 UPHOLD (amend lift: DGCONS, regent.f); ADJ X7 #5, #9 | §14.3 ADR-GROW-02, ADR-GROW-11; §33.3 ADR-DATA-08; §27.3 ADR-GYM-14 |
| `bb-zx9` | H-B2-B | Make the 30 m pixel with an imputed tree list the unit of state (copy Strata's block model) | **KILL** | B2 §3.3/§5 KILL unit (E255, E253, 180x records); X7 §3/§5 UPHOLD | §14.3 ADR-GROW-01 |
| `bb-rn4` | H-B2-C | Use whole-stand yield and diameter-class tables as state (simplest baseline) | **DOWNGRADE** | B2 §3.4/§5 DOWNGRADE (cubic vs board-feet sign flip); X7 §3/§5 UPHOLD with caveat (re-ground in merchandising and assimilation) | §14.3 ADR-GROW-01; §14.8; §15.3 |
| `bb-ghv` | H-B2-D | Use a process-based carbon/water model (3-PG style) as the state and growth engine | **DOWNGRADE** | B2 §3.5/§5 DOWNGRADE (no size distribution; r3PG GPL E283); X7 §3/§5 UPHOLD | §14.3 ADR-GROW-02; §27.6 MisspecKind::Climate |
| `bb-5aa` | H-B2-E | Fit our own individual-tree models to FIADB remeasurements, with no FVS code | **SURVIVE** | B2 §3.6/§5 SURVIVE (amended, 'no FVS' dropped; M-FIA); X7 §5 AMEND (county-safe covariates, hashed POP_EVAL, FIA lag); ADJ X7 #6 | §14.1 fit; §14.3 ADR-GROW-02, ADR-GROW-10 |
| `bb-b67` | H-B2-F | Hold a belief over (forest, model): tree-list particles carry a growth-family identity that data reweights; decisions use paired contrasts | **SURVIVE** | B2 §3.7/§4/§5 SURVIVE (amended, favoured, low); X7 §2 E-01..E-05/§5 AMEND (core holds; ESS gate killed); ADJ X7 #1-4; DR D-9 | §14 (design), §14.3 ADR-GROW-01..04, -09 |
| `bb-pt0` | H-B3-A | VecEnv with annual/event steps at stand, ownership and company scales (robotics E-1..E-9), agent acts every step | **SURVIVE** | B3 §0/§3.1/§5 SURVIVE as kernel, KILL as agent-every-step default; X1 §4 AMEND; ADJ X1 #1 | §27.3 ADR-GYM-02 (ADR-GYM-01 rejects live-step); §27.5 |
| `bb-lcu` | H-B3-B | Plan evaluation - submit a multi-decade schedule or contingent policy artifact, simulated in sealed worlds with no agent in the loop | **SURVIVE** | B3 §3.1/§5 SURVIVE (amended; P1 open-loop loses 27% LEV); X1 §4 AMEND (frozen interpreter, open-loop arm); ADJ X1 #2; MS item 1 | §27.3 ADR-GYM-01, ADR-GYM-03; §27.4 |
| `bb-vpt` | H-B3-C | Evidence purchase is the unit - buy a cruise, lidar flight or market survey; verdicts move from Indeterminate | **DOWNGRADE** | B3 §3.4/§5 DOWNGRADE to action (P6 EVPI 0-6.4% LEV); X1 §4 UPHOLD (net EVSI) | §27.4 BuyEvidence; §27.6 identifiability probes |
| `bb-p40` | H-B3-D | Copy mining (status quo) - sealed-truth generate/predict/score harness plus register-before-resolve forecasts on real data | **KILL** | B3 §3.2/§5 KILL as gym (no step, action or reward); X1 §4 UPHOLD; seal + ledger retained | §10.2; §27.3 ADR-GYM-04; §27.7 |
| `bb-i7s` | H-B3-E | Third alternative - score each decision epoch by sealed counterfactual regret (paired branches, CRN), not by realized outcome | **DOWNGRADE** | B3 §3.5/§5 DOWNGRADE (P3 regret SD ~1.3x below CRN); X1 §4 AMEND (perfect-information gap label); ADJ X1 #3 | §27.3 ADR-GYM-12; §27.12 |
| `bb-idx` | H-B3-F | Wood-basket league - the environment is other agents (owners, mills) with endogenous stumpage clearing | **DOWNGRADE** | B3 §3.8/§5 DOWNGRADE to conditions (5-6% basin share); X1 §4 AMEND (no fixed market-power premise); ADJ X1 #4 | §27.3 ADR-GYM-11; §27.6; §19.8 ADR-MKT-01 |
| `bb-a61` | H-B3-G | Historical as-of replay - manage FIA-seeded stands through real 1985-2025 prices, disturbance and climate | **KILL** | B3 §3.9/§5 KILL as confirmation (one 30-y window in 41 y; memorization); X1 §4 AMEND; ADJ X1 #5 | §27.6; §21.3 ADR-RISK-01; §21.4 |
| `bb-p3y` | H-B4-A | Independent stand Faustmann and fixed stumpage suffice | **KILL** | B4 §3.1/§5 KILL (pairwise LP 150 vs integer 100); X3 §3/§5 UPHOLD + RESURRECT as certified default; ADJ X3 #1 | §16.3 ADR-SCHED-01 |
| `bb-jw3` | H-B4-B | Transfer Pushback scheduling by renaming blocks | **KILL** | B4 §3.1/§5 KILL (1070 final cuts on 1000 blocks; regeneration laws); X3 §3/§5 UPHOLD (same-period precedence) | §16.3 ADR-SCHED-02 |
| `bb-buy` | H-B4-C | Use a jointly optimized digital twin and endogenous clearing from day one | **KILL** | B4 §3.2/§5 KILL (18.667 vs 19.810 non-identification); X3 §3/§5 RESURRECT(partial) C'; ADJ X3 #3 | §19.8 ADR-MKT-01; §19.3; §16.3 ADR-SCHED-01 |
| `bb-tv4` | H-B4-D | Couple independently solved modules at baseline prices | **MERGED** | B4 §5 DOWNGRADE; X3 §2 A4/§5 AMEND 'merge into E'; ADJ X3 #4 'H-B4-D merged into E'; Plan App. A.2 'Merged into H-B4-E' | App. A.2; §16.3 ADR-SCHED-06; §26 |
| `bb-hja` | H-B4-E | Choose policies through contract-backed feasibility and regret | **DOWNGRADE** | B4 §0/§5 SURVIVE (amended); X3 §2 A1-A2/§5 DOWNGRADE (unfired; ~9% of FS-1 PV; decoy flip); ADJ X3 #4 DOWNGRADED; DR D-3 | §26.7 ADR-DEC-02, ADR-DEC-03; §26.12 GATE-DEC-01 |
| `bb-czv` | H-B5-A | Copy mining public-issuer mirror (Weyerhaeuser/Rayonier 10-K) first, deferring spatial sim and gym | **KILL** | B5 §3.1/§5 KILL (3 macro-regional totals; PU 0/5); X4 §4/§6 UPHOLD | §5.2 ADR-WEDGE-01 (Rejected); §33.3 ADR-DATA-02 |
| `bb-sao` | H-B5-B | Full Flagship FS-1 Southern pine plantation (100k ac, 30-yr, mills, HBU, carbon) first in M0-M12 | **DOWNGRADE** | B5 §3.2/§5 DOWNGRADE (six unbuilt domains, paywalled data); X4 §6 UPHOLD | §5.2 ADR-WEDGE-01; §40.4 M2; §21.1, §22.1 |
| `bb-bqi` | H-B5-C | Full Flagship FS-2 (PNW/coastal BC) or FS-3 (multi-region REIT + FA books) first | **KILL** | B5 §3.3/§5 KILL (4 P0 FA gaps; FS-2 cable, FVS-BC, OCAP); X4 §4/§6 UPHOLD + AMEND fallback; ADJ X4 #9 | §5.2 ADR-WEDGE-01 (Rejected); §40.5 M3; §40.6 M4 |
| `bb-ph4` | H-B5-D | Non-spatial single-stand FIA-to-FVS thinning micro-wedge first, deferring spatial/market layer to M12+ | **DOWNGRADE** | B5 §3.4/§5 DOWNGRADE (haul/merch swing -7% to -41%); X4 §3.9/§6 AMEND (Faustmann refuter a carry artefact; KA tier -> M1 gate); ADJ X4 #5-#6 | §5.2 (Stage 1a); §27.20 GATE-GYM-KA-01 |
| `bb-b3d` | H-B5-E | Dual-Anchor Wood-Basket Micro-Gym (East TX/W.LA + PNW/BC cost/auction bench), dual-clock scoring, 4-tier license firewall | **SURVIVE** | B5 §3.5/§5 SURVIVE (amended, high); X4 §0/§6 DOWNGRADE high->medium (mechanisms replaced); ADJ X4 #1 'stands as the wedge at medium'; DR D-1, D-7 | §5.2 ADR-WEDGE-01; §33.3 ADR-DATA-02/03; §40.3 M1 |
| `bb-ckz` | H-B6-A | Rename mining's risk and obligation machinery (Highwall, Lodestar absence, Freeboard, Hallmark, ScenarioIndex) | **DOWNGRADE** | B6 §3.1/§5 DOWNGRADE (two thirds transfer; six new mechanisms); X6 §5 UPHOLD (12 citations verified) | §21.2; §7.3 ADR-CLAIM-01; §21-§23 |
| `bb-o8x` | H-B6-B | Ingest incumbent hazard products and protocol calculators as exogenous per-stand rates | **DOWNGRADE** | B6 §3.2/§5 DOWNGRADE (independence understates tail by >10^8000); X6 §5 UPHOLD | §21.3 ADR-RISK-01; §21.4; §22.3 ADR-CARB-02 |
| `bb-unn` | H-B6-C | Generate hazard bottom-up with FrankenSim physics (Rothermel on LANDFIRE fuels, fs-atmo wind, fs-thermal char, mechanistic windthrow) | **DOWNGRADE** | B6 §3.3/§5 DOWNGRADE to contrast lane; X6 §2 E-03/§5 AMEND; ADJ X6 (0/12 sign inversions) | §21.3 ADR-RISK-04, ADR-RISK-05 |
| `bb-0dt` | H-B6-D | Third alternative - hazard is a sealed resampling of observed disturbance landscape-years (historical event-set backbone) | **DOWNGRADE** | B6 §3.4/§5 SURVIVE (amended); X6 §2 E-01/§5 DOWNGRADE/AMEND (HURDAT2 vs LCMS windows; lags; INV-GYM-06); ADJ X6 adopts DOWNGRADE; DR D-2 | §21.3 ADR-RISK-01/02; §21.4 |
| `bb-w4x` | H-B6-E | Type every carbon and obligation quantity as World, Contract or Counterfactual; counterfactuals only by paired sealed branches | **SURVIVE** | B6 §3.5/§5 SURVIVE (amended); X6 §2 E-02/§5 AMEND (CAR v5.1); ADJ X6 (car_fpp_v5_1); MS consensus | §22.3 ADR-CARB-01..03; §7.3 ADR-CLAIM-01 |
| `bb-bxj` | H-B6-F | Price obligations - regulation, certification and consultation as expected-penalty costs in the objective | **KILL** | B6 §3.6/§5 KILL -> G-OBL-3; X6 §3/§5 UPHOLD (33 USC 1344(f), FRPA s.108/108.2) | §23.3 ADR-OBL-02; §27.3 ADR-GYM-06 |
| `bb-quz` | H-B7-A | Copy mining's Adit verbatim (agents prepare, humans authorize every effect; 20-task GATE-ROBOT-01) | **DOWNGRADE** | B7 T1-T4/§5 DOWNGRADE (HMAC verifier can mint; GATE-ROBOT-01 68% at 0.9); X5 §4 UPHOLD | §28.3 ADR-AUTH-02; §29.3 ADR-SURF-01; §28.12, §28.14 |
| `bb-8cm` | H-B7-B | Tiered autonomy by action class via standing human-signed Mandates, earned by scored shadow track record | **SURVIVE** | B7 T5-T6/§5 SURVIVE (amended); X5 §4 AMEND (clustered pilot, caps, per-class latency); ADJ X5 #1; DR D-10, D-13 | §28.3 ADR-AUTH-03, ADR-AUTH-09; §28.5 |
| `bb-cef` | H-B7-C | Full real-world autonomy with post-hoc audit and kill switch (the owner's literal ask) | **KILL** | B7 T5/§5 KILL in reality, SURVIVE in sim; X5 §4 UPHOLD; ADJ X5 #1 (Real closed) | §28.3 ADR-AUTH-01; §28.4 |
| `bb-9xz` | H-B7-D | Third alternative - authorize plans, not actions: humans ratify digest-addressed plans-of-record with tolerances; agents execute by conformance | **SURVIVE** | B7 T11/§5 SURVIVE (amended); X5 §4 AMEND (line release, witnessed conformance); ADJ X5 #2, #4; DR D-6 | §28.3 ADR-AUTH-04, ADR-AUTH-06; §28.7; §26.5 |
| `bb-nmz` | H-B7-E | MCP-first agent surface (in-process fastmcp server is canonical; CLI secondary) | **KILL** | B7 T7/§5 KILL; X5 §4 UPHOLD (reject in-process at current pins); ADJ X5 #7 (optional sidecar) | §29.3 ADR-SURF-01, ADR-SURF-02 |
| `bb-p51` | H-B7-F | Company as a chain of delegated agents with attenuated mandates and variance-tree accountability | **SURVIVE** | B7 T12/§5 SURVIVE (amended), HYPOTHESIS, low; X5 §4 AMEND (attribution experimental); ADJ X5 #6 (whole-chain default) | §28.9; §28.10; §28.3 ADR-AUTH-08 |
| `bb-h4y` | Q-001 | How should FrankenForestry be architected as a bottom-up timberland simulation and agent gym | **ANSWERED** | Falsifiers (a), (b) pre-checked, not fired (Plan App. A.1); MS 'Answer to Q-001'; ADJ rulings; Plan App. A.1-A.3 | Whole plan; App. A.1-A.3 |

## Notes on sources

- Q-001's close reason names `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md (plan_after_R8.md)`. The root file `~/projects/franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` is byte-identical to `planning/snapshots/plan_after_R4.md`, not to R8. Appendix A, which holds the verdicts, is identical in R4 and R8. Section numbers in this ledger refer to `plan_after_R8.md`.
- Some bead descriptions still carry a stale `state:` line from before this reconciliation:
  - H-000 says `proposed`.
  - Every B1, B3, B6 and B7 bead says `active`. X2 and X6 flagged this for B1 and B6.
  - H-B4-D says `downgraded`; its final verdict is merged.
  - H-B4-E says `survived`; its final verdict is downgrade.
  - The descriptions were left unedited. The `verdict:` label, the notes and the close reason are now the record of truth.
- The beads were synced to `.beads/issues.jsonl` with `br sync --flush-only`.
