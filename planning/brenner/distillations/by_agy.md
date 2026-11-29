# Gemini (`agy`) family distillation · RS-20261127-how-should-frankenforestry-be

ADJ governs. Anchors cite `B5`, `X2`, `X6`, `X7`, `P5B`, `B4`, `X1`, `X5`, `P02`, and `ADJ`.

## 1. Strongest conclusions (how FrankenForestry should be built)

1. **Close one 10–25k-ac East TX/W. LA pine wood-basket wedge (`Analog-SabinePine-01`) behind milestone-locked crate
   and verb allowlists, never LOC budgets.** Enforce `<= 12` main crates through M1 (WIP alarm `<= 8` thereafter),
   admit `asupersync =0.7.0` in WP-00 with a tracked `Cargo.lock` proof, and enforce a Month-4 M0 freeze (`B5 §§6.1,
   6.5–6.6`, `X2 §3/SCOPE`, `ADJ X2/X4`, `PLAN_SPINE §S9`).
2. **Compile geometry offline into a 30 m coordinate-free Landbase with exact polygon coverage, sparse 10 m terrain,
   edge bearings, pre-horizon openings, and `eco_unit` — off the M0 critical path.** Generate the Month-2 Landbase
   via an isolated GIS oracle (`Transferred`) while `fforest-geo` matures inside `ingest/` (`X2 E-01`, `X7 E-06`,
   `ADJ X2/X4/X7`).
3. **Honor real sibling boundaries rather than aspirational lifts.** Keep `fsqlite =0.5.1` in `ingest/` until
   `GATE-INT-FSQL-01`; build canopy wind downstream (`fs-atmo` refuses `z0/d > 1 m`); cap `fs-rand` QMC at `<= 10`
   active dims (`qmc.rs:31`) or extend direction numbers; contribute only card data + oracle tests to FrankenSim until
   Component v1 (`X2 E-02..E-05`, `X6 A-05`, `X7 E-04`, `ADJ X2/X7`).
4. **Keep forest belief lean, portable, and calibrated against real holdouts.** Use append-only ledger + `BeliefSpec`
   + SoA tree lists with **`R_s = 1` at world/confirmation scale** (`R_s = 8` single-stand only), `M-FVS-SN` lifting
   full `DGCONS` + `regent.f` (`FVS-SN-Surrogate@digest` as `KILL-B2-LIFT` fallback), separate `DataLineage` vs
   `FormLineage`, explicit annual `PartialCycle` law, and held-out paired CRPS/MAE skill gates replacing broken
   `ESS/N <= 0.5` (`X7 E-01..E-06`, `ADJ X7`).
5. **Split hazard history from confirmation freshness, and type every carbon/obligation claim.** Use 2–3 yr common-
   window (`1984–2025`) donor blocks only for calibration and discovery stress fixtures; draw unseen confirmation
   worlds from a fitted clustered multi-hazard generator + tail UU (`X6 E-01`, `ADJ X6`). Enforce World/Contract/
   Counterfactual typing pinned to **CAR v5.1 (`2023-07-20`)** with URL/SHA-256, NL-1/NL-2 input-bounded credit
   classes, `G-OBL-2` over `Open` + continuing obligations, and `G-OBL-3` hard legal constraints (`X6 E-02..E-04`).
6. **Run an M0 Week-1 mirror, a hard 4-tier licence/confidentiality firewall, and per-domain resolution clocks.**
   Mirror at-risk federal data immediately (FIADB, GHGRP AA, Treesearch, TPO, pre-2025 IDS, LF 2025, TreeMap 2023);
   hard-refuse T4 paid/TMS-tainted/ODbL/GEE sources and 7 U.S.C. § 2276 FIA de-fuzzing; anchor Southern stumpage on
   East TX `TTPT` (descriptive inside 24 mo, `PM-6`), demote `LDAF` to `VAL`, and power 24-mo skill gates exclusively
   on FIA remeasured plot panels and WA DNR/BCTS auctions (`B5 §§6.2–6.3`, `P5B §33`, `ADJ X4`).
7. **Pre-compute gate power with realistic dependence and zero silent stand-ins.** Require `Cargo.lock` hashes in
   gate receipts, world/epoch clustering on holdout and recalibration gates, planted systematic conversion-bias
   probes in `GATE-RECON-01`, and typed exit-8 refusals on missing/corrupted files (`B5 §6.5`, `X7 E-05`, `ADJ X7`).

## 2. Where another family is wrong or overconfident (new; checkable propositions)

1. **`cod` (`by_cod §1 #2`, `B4 §6.8`, `ADJ X3 #1`) is overconfident that `fsci-opt` can clear `<= 250`-block
   multi-period forestry MILPs at M9–M12 without upstream sparse LP / warm-start (`UA-FSCI-1`).** A 250-block Model I
   instance (`~1,500` cols, `~850` adjacency/capacity rows) forces cold-started dense `850×850` basis solves at every
   B&B node (`fsci-opt/src/linprog.rs:208,769`), where weak adjacency relaxations (`150` vs `100`) blow up runtime.
   *Cheapest test:* Run `fsci-opt::milp` (`0.5.1` and HEAD `66d59a2ee`) on one 250-block planar adjacency + 3-product
   capacity fixture (120 s / 2 GiB cap) vs HiGHS; if it fails `<= 5%` gap, cap `fsci-opt` MILP at `<= 50`-block
   unit/oracle checks (`B4-CHECK`) until `UA-FSCI-1` lands.
2. **`cod` (`by_cod §1 #3, §2 #1`, `B4 §§6.1, 6.3, 6.8`) over-builds executable `OutletOffer` / `QuoteBook` /
   `DispatchReservation` machinery ahead of any public data source.** Across all of `MVC-0/1` (Appendix E), **0** free
   public sources provide tract delivered quotes, mill receiving slots, or contractor shift capacity (`E261–E263`,
   `E276–E277`); building multi-tier quote recourse before `MVC-2` tenant data invites `PM-1` breadth sprawl on 100%
   synthetic inputs. *Cheapest test:* Count `MVC-0/1` sources populating `OutletOffer` expiry or mill daily slots
   (= `0`); gate `QuoteBook` / `DispatchReservation` / `H-B4-E` recourse strictly behind a Shadow/`MVC-2` data feed.
3. **`cod` (`by_cod §1 #6`, `X5 §2 B`) understates the `Shadow -> Pilot -> L3 Mandate` sample-size cliff under `α_i`
   and `2.1×` anytime-valid inflation (`P02`).** `X5 §2 B` computes `343–951` fixed-n loads (`SD = $3–5/t`,
   `δ = $0.50/t`) against `~80` clustered effective loads/month on a 100k-ac FS-1 owner (`4.3–11.9 mo` before
   anytime-valid inflation, or `9–25 mo` anytime-valid — triggering `KILL-MANDATE` at 12 mo by arithmetic alone!).
   *Cheapest test:* Plug `80` eff. loads/mo + `2.1×` e-process factor into `GATE-PROMOTE` at `δ = $0.50/t`,
   `SD = $4–5/t`; either require `δ >= $1.50/t` / multi-owner pooling for L3 or state plainly that Real ships as
   ratified `PlanOfRecord` + human-token copilot (`L1/L2`).
4. **`cc` (`B1`, `B7`) understates the `MIT + OpenAI/Anthropic Rider` blast radius (`OPEN-SUB-RIDER`).** Primary
   inspection shows **8 of 8** sibling Franken repos (`asupersync`, `frankensqlite`, `frankenscipy`, `frankensim`,
   `franken_networkx`, `franken_accounting`, `fastmcp_rust`, `frankentui`) carry the rider in root `LICENSE:1` — and
   `frankenscipy/Cargo.toml:29` misstates `license = "MIT"`. Because even M0–M1 testing uses Claude/Codex agents,
   `OPEN-SUB-RIDER` must close at **M0**, not M2 (`fforest-mcp`). *Cheapest test:* Run `head -n 20 ~/projects/*/LICENSE`
   and `grep '^license' ~/projects/frankenscipy/Cargo.toml`; record owner exemption + fix `frankenscipy` metadata.

## 3. Cut from scope (M0–M1 / until gated)

- **Cut from M0–M1:** Pure-Rust raster/LAS/CHM (`3DEP` lidar moves to `MVC-1`; oracle-lane Landbase by Month 2);
  `R_s = 8` world-scale stand particles (`R_s = 1` at world scale); executable `QuoteBook`/`DispatchReservation` and
  multi-tier recourse (`H-B4-E`) until Shadow/`MVC-2` quotes exist; `fforest-schedule` `250`-block MILP until
  `UA-FSCI-1`; carbon registries, HBU, spatial PNW/BC, `fforest-firelane` physics, `fforest-mcp`, TUI, and
  `franken_accounting` posting.
- **Cut permanently from free public lane:** `T4` paid/TMS-tainted/ODbL/GEE sources, raw `T3` PDF redistribution,
  `L4 Validated` claims without `MVC-2` physical metrology, and cross-region calibration pooling.
