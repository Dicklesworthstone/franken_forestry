# ADJ — Lead adjudication of cross-examinations X1–X7

Adjudicator: lead operator (not a pane). Method: read each X disposition table; re-run the decisive premises that
change a verdict; record the ruling the plan follows. Rulings here override the B-pass text where they conflict.

## X2 (agy_1, Gemini) on B1 — substrate

Premises re-checked by the adjudicator (2026-11-28 ~01:40Z):
- `frankensim/crates/fs-atmo/src/lib.rs:49` `MAX_Z0_M = 1.0`, enforced at `:108–112` → **VERIFIED**. Forest
  canopies exceed it, so the verbatim fs-atmo lift is dead; canopy wind (log-law with d, z0 > 1 m) is downstream.
- `frankenscipy/crates/fsci-opt/src/linprog.rs:208–216` `linprog` takes dense `&[Vec<f64>]`; `lib.rs:1686` `milp`
  exists → **VERIFIED** dense-only LP; sparse LP/MILP becomes upstream ask UA-FSCI-1; small models only until then.
- `asupersync/Cargo.toml:26`, `asupersync/franken_decision/Cargo.toml:5` license
  `LicenseRef-MIT-OpenAI-Anthropic-Rider` → **VERIFIED**; frankensqlite uses `license-file`. → OPEN-SUB-RIDER
  (owner reads the rider text; fail-closed default: internal use only, no redistribution of binaries).
- `frankensqlite/Cargo.toml:216` declares `asupersync 0.7.0` at HEAD, but crates.io `fsqlite` max is `0.5.1`
  (query 2026-11-28) → **PARTIAL**: collapsing the ingest closure into main needs a git-rev pin of unreleased
  fsqlite. Ruling: keep the ingest closure **separate by default**; collapse it only when a crates.io fsqlite
  release depends on asupersync ^0.7 or a stack-lock git-rev row passes GATE-INT-FSQL-01.
- 10 m vs 30 m Landbase arithmetic (X2 premise 5) → accepted as DERIVATION. Ruling: **30 m analysis grid**
  aligned to TreeMap/LANDFIRE, exact polygon-level coverage for stands/SMZs/parcels, sparse 10 m DEM-derived
  terrain only where slope governs (cable ground, SMZ); add terrain, grid topology, edge bearing and opening
  history (pre-horizon cut years) to the Landbase contract.

Rulings on X2 dispositions: H-B1-A UPHOLD; H-B1-B UPHOLD; H-B1-C AMEND (rider OPEN, UA-FSCI-1, Ed25519 allowlist row
for B7, franken-evidence vs fforest-claim reconciled by Lift-as-analogue — fforest-claim owns persisted formats);
H-B1-D UPHOLD narrowed (OPEN-GEO-TIFF: admit `tiff` crate inside ingest only, owner decision; default = own
minimal GeoTIFF/COG reader); H-B1-E UPHOLD; H-B1-F AMEND (30 m + terrain, above); H-B1-G UPHOLD; H-B1-H AMEND (soil
van Genuchten moves downstream with fuels; GATE-CARD-01 split into 01a M0 TSV/law and 01b M2 worker; verify
`volumetric_shrinkage` in P1/P2); lift table AMEND (kill fs-atmo lift; add det/extended.rs; fs-evidence color →
analogue; note qmc 10-dim cap); SCOPE AMEND (see below); prefix `fforest-` UPHOLD.

SCOPE ruling (B1 SCOPE-1 vs X2/B5): the WIP cap and milestone allowlist are complementary. Adopted:
**milestone-locked crate and verb allowlists** (B5 GATE-FF-WEDGE-LOCK) as the control; a WIP cap of **≤ 12 open
crates in M0** and ≤ 8 thereafter as a smell alarm; small Phase-A leaf crates consolidated (units+time into
fforest-core is allowed if it keeps the M0 list ≤ 12). LOC ceilings are reported, never a control.

## X1 (cod_1, GPT) on B3 — gym

No verdict reversed; every SURVIVE amended. Rulings adopted into the plan:
1. Kernel first: a single event-transition function with replay and checkpoint; batching only after a measured
   need (D01–D03). Deterministic same-date multi-tier event ordering is part of the env contract.
2. Policy artifacts run on a **frozen interpreter** with bounded state and deterministic exception semantics; every
   confirmation includes a lawful **open-loop arm** and a strong frozen alternative (H-B3-B).
3. Regret oracle results are labelled "perfect-information gap" unless the oracle uses only actor-accessible
   information (H-B3-E).
4. League worlds: no fixed market-power premise; price-taker, stress and discretionary-league conditions (H-B3-F).
5. Historical fixtures require held-out event/region lineage; obfuscation alone proves neither freshness nor
   absence of memorization (H-B3-G).
6. Training reward must not be plain cash at a finite cut; harness-computed dated terminal obligations and a
   predefined continuation rule, or RL is exploratory only (D07).
7. One spend ledger and one estimand per confirmation campaign; live comparison is conformance detail until
   separately powered (D08).
8. Counter-based RNG keys derive from linked event ids, process family/member, entity and occurrence (D10).
9. A qualification receipt carries **no release authority**; Sim receipts cannot satisfy a Real release guard
   (check 8; B7 seam).
10. Power arithmetic must be stated once, in the gate register, reconciling B3 (n ≈ 241 at i = 1, 532 at i = 10 for
    a 1% effect at probe SD) with B5 (R ≥ 80 paired worlds, 800-world campaign): per-task power is re-measured;
    the 80-pair floor is a minimum, not a sufficient sample.

## X5 (cod_1, GPT) on B7 — agency and assurance

No verdict reversed. Rulings adopted:
1. Real stays closed until the signature primitive (OPEN-B7-1), separation proof and a scoped deployment exist;
   the M0–M2 build is registry, simulator, Shadow and the authority daemon's contract, not real actuation (D11).
2. Plan-of-record release is **line release**: each prepared effect consumes a typed reservation against a signed
   plan line under a witnessed, atomic conformance check; two intents that together exceed a line can never both
   commit without further authority, under any arrival order or restart (check 1 becomes GATE-AUTH-02).
3. Effects carry a stable **occurrence identity** and an uncertain-send ledger: a lost acknowledgement leaves a
   pending exposure, never a blind resend (check 2 → GATE-EFFECT-01). A contractor work order counts as a
   potential real effect.
4. A ratifier gate must be passed against sealed clean, ambiguous and defective plans; a reject-all reviewer
   cannot pass and a catch rate alone never authorizes release (check 5; amends GATE-REVIEW-01).
5. Information labels, use restrictions and release are separate axes; cached results and refusal metadata
   are covered by the leak test (check 6 → GATE-LEAK-01 scope).
6. Role attribution in the variance tree stays experimental; the default score is whole-chain; an unidentified
   role never gets individually credited gain (H-B7-F).
7. MCP is an optional sidecar projecting the canonical contract; transport adapters and exit code 9 are admitted
   only on their own tests, not on FA precedent (check 8).

## X6 (agy_1, Gemini) on B6 — risk, carbon, obligations

Premises re-checked by the adjudicator:
- CAR U.S. Forest Protocol: Version 5.1, adopted **2023-07-20**, available for project submission (Reserve protocol
  page, web search 2026-11-28) → **VERIFIED**; B6's v5.0 pin is stale. Also noted: Washington Ecology is drafting
  a state U.S. Forest Protocol (WAC 173-446) that adopts parts of CAR 5.1 [U: finality not checked].
  Ruling: first renderer `car_fpp_v5_1`, pinned by URL + SHA-256 of the fetched PDF at M3; v5.0 kept only as an
  edition-change fixture for G-CARB-2 (edition mix).
- `B6:459` G-OBL-2 triggers on `Satisfied` only → **VERIFIED** gap. Ruling: G-OBL-2 fires on any obligation in
  `Open`, `Satisfied` (continuing) or `Stale` intersected by a disturbance footprint.
- `B6:524` KILL-B6-PHYS "> 4 of 12 sign disagreements" → **VERIFIED** too permissive. Ruling: the physics contrast
  lane survives only with **0 of 12 unambiguous sign inversions** and ≥ 9/12 inside a pre-registered magnitude
  band on pinned benchmark cases; otherwise elicited ResponseModifiers only.
- `B6:525` KILL-B6-BACKBONE "≥ 1% of area" denominator → **VERIFIED** undefined. Ruling: area = the analysis
  region (pyrome/ecoregion section containing the ownership), counted on the common 1984–2025 window.
- `B6:548` (175-yr HURDAT2 vs ~41-yr LCMS/MTBS) vs B3 H-B3-G memorization kill → **VERIFIED** collision. Ruling
  (adopts X6 H-B6-D DOWNGRADE/AMEND): the raw historical bootstrap is a **calibration and discovery** device
  (2–3-year blocks on the common window, preserving drought→beetle→salvage lags). **Confirmation** worlds are
  drawn from a fitted, clustered generator calibrated to the backbone, with held-out region/event lineage, so
  B3's freshness rule holds. Tails keep the mandatory UU term.
- Refusal collisions (`B6` 310/311 vs `B7:468–471` 301–312) → **VERIFIED**. Ruling: refusal space allocated in
  PLAN_SPINE §S3; B6 codes move to 4xx; one six-flag spelling frozen in the envelope spec.
- B6 crates: consolidated to `fforest-hazard` (M2; event set, damage, contrast lane, absence, survey),
  `fforest-carbon` (M3), `fforest-obligations` (M2), insurance as a module of `fforest-hazard`.

## X3 (cc_1, Claude) on B4 — decisions, markets, value

Premises re-checked by the adjudicator:
- `git show v0.5.1:crates/fsci-opt/src/lib.rs | grep -c mip_dual_bound` = 0; HEAD = 8; commit `66d59a2ee`
  (2026-11-23) is in no tag → **VERIFIED**: the pinned release has no MILP bound; B&B nodes cold-solve.
- `fsci-opt/src/linprog.rs:769–781` builds an m×m dense basis → **VERIFIED**.
Rulings adopted:
1. B4-SOLVE as specified at M6 is **killed**. Re-gated at **M9–M12** on ≤ 250-block instances with a pre-registered
   formulation and root gap, HiGHS as an external oracle (Oracle posture, test-only, never linked). Until then
   scheduling uses exact small instances, certified heuristics with a separability certificate, and the
   shared-row checker (H-B4-A resurrected as the certified default when the checker passes).
2. UA-FSCI-1 (sparse LP, warm-started B&B, dual bounds) is an upstream ask; forestry pins a release only.
3. Market response families (C′, resurrected in part): Layer-2 response families exist from **M6 as world
   conditions** (no calibration claim; TTPT event-window falsifier) because B3 MarketStructure/Adoption and B6
   salvage/leakage need them.
4. H-B4-E is **DOWNGRADED to an unfired candidate**: two tiers (quote horizon, which carries ≈ 9% of FS-1 PV, and a
   strategic tier); frozen slate rule with leave-one-out stability; B4-RECOURSE (medium certified tier,
   clustered by configuration, M9–M12) must run before any SURVIVE claim. H-B4-D merged into E.
5. B4-MARKET gets a skill margin and clustered test (a no-skill carry-forward passes ≈ 45% as written).
6. One digest chain for PlanCertificate → DecisionCard → PolicyArtifact → PlanOfRecord; DecisionCards emit
   `var95` or an explicit Indeterminate with its estimator path. Indeterminate VaR fails closed (B7 INV-5), so
   mandated classes need a registered estimator; dispatch has none yet → B4-DISPATCH blocked on a named data
   source, mandates for dispatch unavailable until then.
7. FS-1 fixture gains defer and waste arcs, a near-capacity price response, and a thinning yield debit; the
   option sign is reported against stipulated costs (the B4 probe's negative option value was fixture-forced).
8. `mill` deferred to M2 per B5; `fnx-algorithms =0.4.1` row added to the B1 closure table for dispatch graphs.

## X4 (cc_3, Claude) on B5 — wedge, data, pre-mortem

Premises re-checked by the adjudicator:
- `b5_gate_arithmetic.py:116` uses a fixed n_eff grid; no script derives n_eff from the stream calendar →
  **VERIFIED**. Combined with MOR P02 (aggregate price series reach 12–50 resolutions by M24; δ = 0.2 needs ≈ 155,
  ≈ 325 anytime-valid): **no powered Southern stumpage calibration claim is possible inside 24 months**.
- `B5:324` GATE-FF-EXPLOIT has five truth families and no price process; `B3:353` MisspecKind includes
  PriceProcess (value of feedback 0.7% vs 27% of LEV depends on it) → **VERIFIED**. GATE-FF-EXPLOIT as
  specified is **killed**; the exploit gate is B3's GATE-GYM-PX-01 over the B3 MisspecKind family with a minimax rule
  and empirical sensitivity from planted cases.
- LEV with carry: 333.5 − 35/0.05 = −366.5 → **VERIFIED** arithmetic; the "Faustmann refuter" in B5 was a carry
  artefact. Known answers must state whether annual carry is included.
- LDAF suppression (40%/53% of pine cells suppressed in Q1/Q2-2026, a −28% revision): **accepted as reported [U]**;
  the ruling is conservative either way.
Rulings adopted:
1. H-B5-E stands as the wedge at **medium** confidence: geography, M0–M6 exclusions, firewall and Week-1 mirrors
   kept. **TTPT (Texas A&M Forest Service Timber Price Trends) is the sole calibration anchor** for Southern
   stumpage; LA LDAF is a VAL stream with `Redacted` cells, its own unit basis and an `outcome_vintage_rule`.
2. Calibration is reported per domain; release epochs are clusters. The real-world honesty loop at M12–M24 reports
   descriptive scores and e-process paths, not powered calibration claims, for Southern prices. Powered real-world
   resolution comes from high-count streams: sale-level auction bids (WA DNR, BCTS), FIA remeasured plots
   (registered as panels), and disturbance products (LCMS/LANDFIRE annual) where timely (P02).
3. Add **PM-6 "Southern clock never powers"** (signal: < 10 Southern epochs at M12; countermeasure: per-domain
   reporting, FIA panel registration, auction-bid streams).
4. One confirmation protocol (B3), worlds per condition stated; B5's 80-pair floor is a minimum.
5. Baseline slate is B3's B0–B7 (incl. reservation-price DP and B4's certified schedule), not Null-Stand + Faustmann.
6. Exact-DP known-answer tier is an **M1 gate** (GATE-GYM-KA-01).
7. Geometry off the M0 gate: Landbase via the oracle lane by Month 2 (external GIS preprocessing, marked
   Transferred), with `fforest-geo` maturing in the ingest closure; MVC-0 drops lidar/CHM (moves to MVC-1) and uses
   a synthetic cruise observation model.
8. "FVS-SN" as a truth family becomes `FVS-SN-Surrogate@digest` (an action-responsive surrogate fitted offline to
   FVS-SN runs) plus a surrogate-vs-subprocess agreement gate; FVS itself stays an offline Oracle (licence: public
   domain per USFS statement [U], OPEN-B5-2).
9. KILL-FF-DATA keys on TTPT continuity; fallback is East-TX-only, not WA FS-2 Lite.
10. GATE-FF-ROBOT-01 merges into B7 GATE-AGENT-01.

## X7 (agy_1, Gemini) on B2 — forest state and growth

Premises re-checked by the adjudicator:
- ESS/N with N = 2 members: ESS = 1/Σw² ≥ 1, so ESS/N ≥ 0.5 always; at Bayes factor 20:1 (w = 20/21) ESS/N =
  0.5499 → **VERIFIED**: GATE-GROW-FAMILY-01 (pass at ESS/N ≤ 0.5) is unpassable on FS-1's two-member untreated
  axes. Combined with D-9, the gate is **killed and replaced**.
- `frankensim/crates/fs-rand/src/qmc.rs:31` `MAX_SOBOL_DIM = 10`, asserted at `:83` → **VERIFIED**; B2 mixes 13
  flux axes.
- `b2_fermi.py:34` sizes 64 particles with no `r_stand` term, while `B2:329` declares `w_world 64, r_stand 8` →
  **VERIFIED**: the cost estimate omits the R_s = 8 multiplier.
Rulings adopted:
1. **GATE-GROW-FAMILY-01 is replaced** by a held-out skill gate: a preferred-family claim requires paired held-out
   CRPS/MAE better than the null (and than a variance-inflated single member) on a frozen FIA panel; ESS and log
   Bayes factors are reported as diagnostics only (D-9). KILL-B2-FAMILY keys on that gate.
2. **R_s = 1 at world scale**; R_s = 8 tree-list realizations only in single-stand studies and diagnostics; GATE-
   COST-01 split into a world-scale and a single-stand budget. The actor's own belief rollout is costed separately.
3. QMC over > 10 active dimensions: cap active quasi-random dimensions at 10 (remaining axes by keyed Philox draws)
   until an upstream ask extends direction numbers (UA-FSIM-QMC).
4. Lineage split: `DataLineage` (which data fitted it) vs `FormLineage` (which model form); INV-B2-5 lineage
   diversity is scoped to form lineage inside the calibration horizon, so M-FVS and M-FIA (both FIA-data) still
   count as two forms.
5. The M-FVS-SN lift includes the `DGCONS` site/slope/aspect/eco-unit terms and regeneration (`regent.f`), with NVEL
   volume equations; the Landbase contract supplies slope, aspect and eco-unit; `FVS-SN-Surrogate@digest` is the
   KILL-B2-LIFT fallback.
6. M-FIA fitting runs on compiled corpora with hashed `POP_EVAL` snapshots and county-safe covariates; FIA
   availability lag (6.8–14.4 months, P02) enters the holdout design.
7. GATE-GROW-CONTRAST-01 stratified by regime × mechanism (not iid Binomial); GATE-RECON-01 adds a systematic
   moisture/SG conversion-bias probe; GATE-GROW-HOLDOUT-01 stratified across ≥ 2 weather epochs and the multi-state
   Gulf South.
8. Crate homes per spine §S9 (`fforest-growth` modules; fitting on compiled corpora; `ffor-damage` → `fforest-hazard`).
9. E286 closed: FVS is US public domain with a third-party-component carve-out (`license.txt:3-20` at `5315d09e`);
   OPEN narrows to a third-party audit and a Linux build receipt.
