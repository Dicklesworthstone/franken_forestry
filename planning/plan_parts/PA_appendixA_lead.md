## Appendix A. Design-investigation register (hypotheses, verdicts, cross-examination, rulings)

Each row is a hypothesis from `planning/brenner/` (bead id in brackets). Verdicts follow cross-examination; plan roles
follow the lead adjudication in `planning/brenner/analyses/ADJ_lead_X1-X7.md`.

### A.1 Question of record and the paradox bead

- **Q-001** [bb-h4y]. How should FrankenForestry be architected, and in what order built, so that it is a bottom-up,
  evidence-honest simulation of timberland and a gym in which AI agents manage timberland assets and companies end
  to end, measurably and without being gamed, on asupersync, the franken suite and FrankenSim?
- **Falsifiers pre-checked and not fired:** (a) mining transfers by renaming alone — no: forestry needs biological
  growth and renewable inventory, decades-long resolution, wood-basket spatial markets, counterfactual carbon,
  correlated disturbance and a responsive environment; (b) no region has a growth model with free plot data and a
  free stumpage series — no: FVS (public domain), FIADB remeasured plots, TreeMap 2023, TTPT (E249, E252, E285,
  E286, E289).
- **H-000** [bb-2wm] "A fast-and-honest timberland gym needs sealed misspecified truth families plus a real-data
  forecast registry." **Ruling: SURVIVE (amended).** Part (i) is the gym's core (§27). Part (ii) is narrowed: inside
  24 months only high-count streams (sale-level auction bids, FIA remeasured panels, annual disturbance products)
  can power a calibration claim; aggregate Southern stumpage cannot (C099; X4). The honesty loop reports
  descriptive scores and e-process paths elsewhere.

### A.2 Register

| H | Hypothesis (short) | Verdict | Ruling / plan role |
|---|---|---|---|
| H-B1-A [bb-u74] | Copy mining's substrate posture verbatim | DOWNGRADE | Keep stack-lock, lift registry, deny.toml, FA subprocess, Cx-free kernels; drop the 0.6.2 pin and LOC ceremony (§30) |
| H-B1-B [bb-6zj] | Make forestry a FrankenSim domain (path deps, nightly) | KILL for M0–M3 | Graduation path only, after a reconvergence gate (§32) |
| H-B1-C [bb-3cu] | Posture per dependency closure; one asupersync 0.7.0 | SURVIVE amended | Adopted; ingest closure kept separate by default (fsqlite crates.io 0.5.1); licence-rider OPEN; UA-FSCI-1; Ed25519 allowlist row (§30) |
| H-B1-D [bb-8fs] | Admit the pure-Rust geo ecosystem | KILL as deps (narrowed) | External geo crates out of main; `tiff` inside ingest is an owner decision (OPEN-GEO-TIFF) |
| H-B1-E [bb-9w6] | Full in-kernel GIS | DOWNGRADE | `fforest-geo` in the ingest closure only (§13) |
| H-B1-F [bb-q3m] | Geometry as a compile step → sealed Landbase | SURVIVE amended | Adopted with a 30 m analysis grid, exact polygon coverage, terrain, topology, edge bearings and opening history (§13) |
| H-B1-G [bb-bwu] | Every forestry card into matdb | KILL | Biological/economic cards stay downstream (§32) |
| H-B1-H [bb-oex] | Upstream physical-property cards with oracle tests | SURVIVE amended | Adopted; soil van Genuchten downstream; GATE-CARD-01a/01b (§32) |
| H-B2-A [bb-3x9] | FVS as the growth engine | KILL (engine), high; lift amended | FVS is an Oracle (public domain) generating parity fixtures; equations lifted as M-FVS members incl. DGCONS and regeneration; surrogate fallback (§14) |
| H-B2-B [bb-zx9] | 30 m pixel with imputed tree list as the unit of state | KILL (unit), high | TreeMap is a Transferred prior; cell attributes are projections over the Landbase (§14) |
| H-B2-C [bb-rn4] | Whole-stand yield / diameter-class tables as state | DOWNGRADE, medium | Projections and the cost fallback; downgrade grounded in merchandising and assimilation (§14) |
| H-B2-D [bb-ghv] | Process-based (3-PG-style) state and growth | DOWNGRADE, medium | Clean-room 3-PG-lite climate/water modifier axis; Climate misspecification class |
| H-B2-E [bb-5aa] | Fit own individual-tree models to FIADB | SURVIVE amended, medium | M-FIA member on compiled corpora with hashed POP_EVAL snapshots and county-safe covariates |
| H-B2-F [bb-b67] | Belief over (forest, model): particles carry growth-family identity | SURVIVE amended, low | The forest-state design (§14): R_s = 1 at world scale, ≤ 10 QMC dims, data vs form lineage, skill gate replaces ESS gate |
| H-B3-A [bb-pt0] | VecEnv, agent acts every step | SURVIVE engine; KILL live default, amended | Single event-transition kernel with replay/checkpoint first; deterministic same-date ordering (§27) |
| H-B3-B [bb-lcu] | Submit a contingent policy artifact; no agent in the loop | SURVIVE, amended | The scored unit; frozen interpreter; lawful open-loop arm and strong frozen alternative in every confirmation (§27) |
| H-B3-C [bb-vpt] | Evidence purchase as the unit | DOWNGRADE to an action | Evidence purchase is an action with measured or conditional EVSI (§27) |
| H-B3-D [bb-p40] | Copy mining's sealed generate/predict/score harness | KILL as gym | Seal and real-world registry retained (§10, §27) |
| H-B3-E [bb-i7s] | Score each epoch by sealed counterfactual regret | DOWNGRADE to regret/attribution, amended | Known-answer regret; truth-oracle gaps labelled "perfect-information gap" (§27) |
| H-B3-F [bb-idx] | Wood-basket league of agents | DOWNGRADE to conditions, amended | Price-taker, stress and discretionary-league conditions; no fixed market-power premise |
| H-B3-G [bb-a61] | Historical as-of replay 1985–2025 | KILL as confirmation, amended | Historical fixtures with held-out event/region lineage for discovery only |
| H-B4-A [bb-p3y] | Independent stand Faustmann + fixed stumpage suffice | KILL; resurrected in part | Certified default when the shared-row checker passes (§16) |
| H-B4-B [bb-jw3] | Transfer mining Pushback scheduling by renaming | KILL | Certificate pattern only; regeneration lag and green-up are new laws |
| H-B4-C [bb-buy] | Joint twin with endogenous clearing from day one | KILL; resurrected in part | Layer-2 market response families as world conditions from month 6, no calibration claim (§19) |
| H-B4-D [bb-tv4] | Couple independently solved modules at baseline prices | DOWNGRADE, amended | Merged into H-B4-E |
| H-B4-E [bb-hja] | Contract-backed feasible contingent policies and regret | DOWNGRADE | Unfired candidate: quote and strategic tiers, frozen slate rule; B4-RECOURSE before any SURVIVE (§26) |
| H-B5-A [bb-czv] | Public-issuer mirror first | KILL | Issuer-neutral public lane later (§33) |
| H-B5-B [bb-sao] | Full FS-1 first | DOWNGRADE | FS-1 at M2 (§5.2) |
| H-B5-C [bb-bqi] | FS-2 or FS-3 first | KILL | FS-2 at M3, FS-3 at M4 |
| H-B5-D [bb-ph4] | Single-stand FIA-to-FVS micro-wedge | DOWNGRADE, amended | Stage 1a; exact-DP known-answer tier promoted to an M1 gate |
| H-B5-E [bb-b3d] | Dual-anchor wood-basket micro-gym | SURVIVE amended, medium | The wedge (ADR-WEDGE-01) with TTPT as sole anchor, LDAF as validation, per-domain calibration |
| H-B6-A [bb-ckz] | Rename mining's risk and obligation machinery | DOWNGRADE | Substrate plus six forestry extensions (§21–§23) |
| H-B6-B [bb-o8x] | Incumbent hazard products as per-stand rates | DOWNGRADE | CAL/VAL marginals and protocol renderers only |
| H-B6-C [bb-unn] | Bottom-up physics hazard | DOWNGRADE, amended | Bounded contrasts; kill tightened to 0/12 sign inversions; canopy wind downstream |
| H-B6-D [bb-0dt] | Sealed historical event-set backbone | DOWNGRADE, amended | Calibration and discovery (2–3-year blocks, common window); confirmation from a fitted clustered generator (§21) |
| H-B6-E [bb-w4x] | World / Contract / Counterfactual typing | SURVIVE amended | Adopted; first renderer CAR U.S. Forest Protocol v5.1 (§22) |
| H-B6-F [bb-bxj] | Price obligations as expected penalties | KILL | G-OBL-3: legal constraints are never priced (§23) |
| H-B7-A [bb-quz] | Copy mining's Adit verbatim | DOWNGRADE | Keep envelope, exits, refusals, walls, quarantine, per-effect token; replace HMAC with public-key signatures (§28) |
| H-B7-B [bb-8cm] | Standing mandates per action class | SURVIVE amended | Candidate regime; controlled clustered pilot, hard caps, veto period (§28) |
| H-B7-C [bb-cef] | Full real autonomy with post-hoc audit | KILL in Real; SURVIVE in Sim | Sim authority typed and isolated |
| H-B7-D [bb-9xz] | Authorize plans, not actions | SURVIVE amended | PlanOfRecord with line release, witnessed atomic conformance (§28) |
| H-B7-E [bb-nmz] | MCP-first surface | KILL | CLI canonical; MCP an optional out-of-process sidecar (§29) |
| H-B7-F [bb-p51] | Delegated agent chain with variance-tree accountability | SURVIVE as HYPOTHESIS, amended | Attenuation adopted; whole-chain score default; role attribution experimental |

### A.3 Score

43 hypotheses (plus H-000) over seven passes: authors killed 15, downgraded 14 and amended 14; cross-examination
upheld 22 and amended 17. Counts, resurrections and the re-checked premises with their commands are in
`planning/brenner/analyses/ADJ_lead_X1-X7.md`.
