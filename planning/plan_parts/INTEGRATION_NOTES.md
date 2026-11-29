# Integration notes (lead's checklist while merging parts)

## Cross-part harmonization items
1. P5B ADR-DATA-08 keeps FVS licence as OPEN-DATA-2; B2 verified FVS public domain (`license.txt:3-7`, third-party
   components excepted `:14-20`, pin `5315d09e`). Close OPEN-DATA-2 as FACT (with third-party exception); keep T3
   subprocess posture (it is an Oracle anyway: Fortran/C build outside every Cargo graph).
2. P5B URLs: 80/89 returned 200 on 2026-11-28; 9 bot-blocked/timeouts (bmmb.gouv.qc.ca, data.fs.usda.gov treemap
   gateway, FRED WPU0811, opendata.nfis.org, bls.gov PPI notice 403, fire.ca.gov 403, nrcs soils refresh, usgs
   annual NLCD, usitc dataweb faqs 403). Mark those "not re-fetched 2026-11-28 (bot-blocked or timeout)".
3. Evidence-class names: glossary G.2 lists Measured/Estimated/ModelledCalibrated/ModelledUncalibrated/Transferred/
   Assumed/Elicited/Contract; reconcile with P2 §7 final list. KnowledgeState: P5B uses `Redacted`, `NotObservable`;
   glossary says Value/Bounded/Indeterminate/Refused — take P2's list, add Redacted/NotObservable if P2 lacks them.
4. Refusal codes: collect all FFOREST-REF-nnn from part registers; check block discipline (spine S10) and
   uniqueness; build Appendix I.
5. Gate ids: dedupe GATE-FF-* (B5 legacy) vs GATE-DATA-*/GATE-GYM-*; B5's GATE-FF-ROBOT-01 merged into GATE-AGENT-01.
6. Verbs: one canonical verb list (P4 §29) — check P01 journeys (`triage`, `next`, `decide card`, `effect prepare`,
   `plan draft|check|request-ratification`, `gym run|confirm`, `data mirror|verify|license-check`, `claim show`).
7. Crate homes: every part must use spine S9 homes (module vs crate) — check P3A (B2 crate split), P3C (B6 → hazard).
8. Distillation D-9 (ESS diagnostic only) → P3A gate text; D-10 per-class veto windows → P4.
9. P01 §1.4 cites MOR P01 numbers as DERIVATION pending audit → replace with C### ids after audit.
10. Appendix C (MOR audited findings) from MOR_CLAIMS.jsonl after audit; Appendix D math compendium (power formulas
    from P5B §33.9 + B3/B5/B7 gate arithmetic) — dedupe with §36.
11. P3A SPINE-CONFLICT (accept): add `fforest-belief` to the M2 unlock row; `fforest-growth` gains `fit` (no I/O);
    stand-wise ranker / small enumerator / shared-row checker live in `fforest-market::regime::{slate, rows}` until
    `fforest-schedule` unlocks at M2. Name clash: P3B uses `fforest-market::regime` for price-process conditions —
    rename P3B's to `market::process` (or P3A's to `market::silvregime`); decide when P3B lands.
12. P3A is 1,364 lines (target 1,150) — acceptable; trim only duplicated type sketches at integration.
13. D-11..D-14 rulings sent to P3A, P3B, P4, P5A writers after dispatch; verify each part absorbed them.
14. P5A (950 lines) items: P5B refusal codes 551/552/554 carry data-lane meanings → renumber into 2xx block;
    P5B App F rider default stale ("internal use only") → D-14 default; P5B App F lists franken-kernel/-evidence/
    -decision as Consume via `fforest-decide` (not in atlas) → Pattern-only at M0–M1 (P5A ADR-SUB-08); frankensim pin
    differs (P5B `3da30373cc`, P5A read `f2cc89fb85`, HEAD `93cb0d8678`) → cite HEAD read date once in §32;
    "UA-FSIM-QMC" = UA-FSIM-13; P3C owns FA content codes 501–512 and §25.5 exit translation (FA exit 4 =
    environment, no 9).
15. P2 (1,125 lines incl. 181-line register) items: reserve FFOREST-REF-490–499 for Part II claim-limit guards
    (UnbudgetedUnknowns, NoClaimWording) — spine S10 update; six no-claim flag spellings frozen per P2 (X6:75, P01):
    fix P4.md ~1309 envelope example (`appraisal_opinion`, `certification_claim`, `disclosure_claim`; missing
    `consultation_adequacy_claim`); P3B refusals 170/171 overlap P2 §8 210/106/109 (conversion-card misuse) — dedupe;
    GATE-LIVE-01 content defined in P2 §10; evidence classes / knowledge states per P2 §7 are canonical (glossary G.2
    must follow).
16. gen_registers.py (planning/tools) duplicates: GATE-DATA-01 (P01 wedge sufficiency → renamed GATE-WEDGE-01; P5B keeps
    GATE-DATA-01 = CI compliance gate); OPEN-GEO-TIFF in P3A and P5A → P3A owns (Landbase ingest), drop from P5A register.
    Milestone calendar is P01's: M0 months 0–3 (exit end of month 3), M1 month 6, M2 12, M3 18, M4 24. Any "M0 freeze at
    month 4" text → "end of month 3".
17. Gate-register conflicts (from gen_registers preview):
    a. GATE-MKT-01 (P3B §19.13: M24 TTPT MAE ≤ 0.9 × carry, clustered p ≤ 0.05) is a skill gate on a stream P2 §10 and
       ADJ X4 make monitor-only (no powered Southern price claim inside 24 months; PM-6). → Recast as a registered
       descriptive monitor at M24 that may report skill only if n_eff ≥ n_req (P2 rule); otherwise "not powered".
    b. GATE-MKT-02 (P3B: ≥ 155 auction resolutions by M24) vs GATE-FCST-03 (P2: auction lane reaches anytime-valid n_req
       for δ = 0.2 at M3). 155 is the fixed-n figure, ≈ 325 anytime-valid (MOR P02). → GATE-FCST-03 owns; GATE-MKT-02
       becomes its market-side count check with the anytime-valid n_req; one number.
    c. GATE-SEAL-01: P4 says M1; lead ruling = first run M0 (WP-02 BD-089), re-run every milestone.
    d. GATE-CAL-02 (P2, real-world monitor nulls) vs GATE-GYM-NULL-01 (P4, gym promotion nulls): same arithmetic,
       different objects → keep both, one shared null-run harness, cross-reference.
    e. GATE-GROW-COST-01a (FS-1 truth stepping ≤ 120 s) vs GATE-GYM-COST-01 (FS-1 request ≤ 8 core-h at i = 1): state
       the relation (one request = W × R replicates of truth stepping + scoring); reviewers to check consistency.
18. GATE-REG-KA-01 is M1, not M0 (bead BD-185 needs WP-05 and WP-06 exits) → P3A §15.8 register text "M0" → "M1".
    GATE-CAL-01 sized for within-world correlation (P2 writer amending §10.9); relation to GATE-GYM-RESTORE-01 stated there.
    Beads: assemble with `python3 -I planning/beads/assemble_beads.py planning/beads` (writer files + lead_patches.tsv +
    beads_LEAD.tsv), then gen_beads.py. Interface beads BD-061, BD-066, BD-080, BD-446.
19. Gate aliases (P2 writer, re-derived; repro: planning/repro/cal01_clustered.py):
    GATE-GYM-RESTORE-01 ≡ GATE-CAL-01 (same recalibrator, worlds, band): §10 owns claim + arithmetic, §27 owns worlds +
    sealer campaign; one run, one record; register keeps GATE-GYM-RESTORE-01 as "Alias of GATE-CAL-01".
    GATE-GYM-NULL-01 ≡ GATE-CAL-02 likewise (P4 §27.12 says NULL-01 tests the §10 monitors) — supersedes 17d.
    GATE-CAL-01 R rule: pilot ≥ 30 worlds, ρ_U = one-sided 95% bootstrap bound, R = max(50, ⌈20.5(1 + 11ρ_U)⌉);
    246 worlds with no pilot. Beads: BD-260 → sealed-world campaign for BD-293; BD-261 → campaign for BD-294 (patches).
20. P3C register fixes requested: REF 140–146 → 123–129 (P3A owns 130–156); exit codes on all P3C refusal lines;
    FMT-DIALECT-1 owned by P5B (P3C field dialects are rows); GATE-FA-01 owned by P5A §34.3 (P3C §25 content cases fold
    into the same suite); GATE-FA-02 stays P3C (M0). Free 1xx codes after this: 110–112, 157–159.
21. P3C rulings (lead): BD-367/368 to WP-11h; GATE-SOV-01, transmission/insurance/salvage → M3; P3C 421/422 retired →
    P4 315/314; GATE-FIELD-04 alias of GATE-EFFECT-01; GATE-FIELD-01/03 → M3; GATE-FA-02 in M0 table (BD-330 dep BD-500);
    QoE: one gate GATE-ACCT-02 (P3C, 9 classes incl. deferred reforestation); GATE-DEC-04 → alias (tell cc_1 after P3B).
    Inline "SPINE-CONFLICT" mentions in bodies reworded (P5A:662, P3C:885); P3A:955 pending (cc_2 integrating).
22. MOR AUD02 (value/data, 22 claims: V9 P12 H1): P01 §1.4 must change — thinning lever's positive rate is an artefact
    of the saw-share-gain floor (69% with no gain, 39% at 70% thinning stumpage) → thinning moves to uncalibrated;
    robust central ≈ $8.6/ac/yr (was 10.6); largest lever (overhead) rests on an unverified $8–25/ac input; C041 →
    HYPOTHESIS ("massive" never defined by owner; high ends sum $59.9/ac/yr ≈ doubling, not jointly reachable);
    FS-1 central yield 6 t/ac/yr vs Rayonier 10-K 3.9–4.05 (≈ 50% lower) → state range; 35–110 net range → 7–134 from
    stated inputs. CAR v5.1 current (PDF hash pinned in repro/aud02_sources.txt); WA forest protocol ADOPTED 2026-06-16
    (eff. 2026-07-17), not draft → P3C OPEN-CARB-2. CAR v5.1 uses Common Practice baselines + IFM leakage deduction
    → P01 model departures must be stated. C030/C032 reconciled (report IRR reproducible; inputs untraceable →
    Assertion). Free delivered-price averages are licensed (T4); a stumpage-sale lane is scorable from free data.
23. MOR AUD03b (gym/exploits, 31 claims: V21 P10) → P4 §27 changes:
    a. PX-08 price-taker pulses: pays only under high-vol mean-reverting generator; own-impact sign flip at price
       flexibility × basket share ≈ 0.015–0.02 (not "small share" generally); harvest cap ≤ 2× normal also defeats.
    b. Horizon-sensitive flag misses a horizon-reading liquidator (+6.24% at T+R) → re-score trajectory frozen at T and
       continued under the reference policy (−12.49%), or hide/randomize the horizon (C086, C016).
    c. Random-walk control world's true timing gain is NOT ≤ 0: with fixed establishment cost it is +0.05%…+1.04% by
       exact optimal stopping → harness computes that known answer (C043, C037).
    d. Density-release bound ×1.505 omits PBAL term (LP b8 −0.004184): suppressed tree ≈ ×2.49 on release; no-runaway
       null still holds (C072) → P3A validity box text.
    e. GATE-GYM-PX-01 fixtures PX-1..7 miss P03 classes → use the full P03 foil library (C101/C078); carbon over-credit
       risk moves to the choice of reference policy.
24. KernelCtl gains determinism: DeterminismClass (R2-08): P2 §12.4 by P2 author; P5A §30 KernelCtl definition must match (P5A R1 integration).
25. MOR AUD03a (stats/lanes, 25 claims: V14 P10 R1):
    a. C052 REJECTED: FIA INVYR ≠ calendar year (8–66% of GA plots measured next year; evaluations 0.6–4.0 mo after
       last plot). Under the strict rule GA resolved 374–1,660 forested plots within 24 mo every year 2015–2024 (AL,
       SC, VA too); 5 of 10 other Southern states meet median lag ≤ 9 mo → P2 §10 / P5B §33.9 FIA lane text.
    b. C057/C066: GA ≈ 960 forested plots/yr (not 400–800); deff = 2 unsupported; a statewide common shock can cut
       n_eff to 20–90 → FIA gates pool states and estimate ρ from first results; combined anytime-valid × α-spending
       inflation ≈ 3.7–4.2× (not the product) → App. D.3/D.5 note.
    c. C062: auction lane ≈ 290 resolutions/yr (BCTS ≈ 177 licences + ≈ 13 no-bid; WA DNR ≈ 100); BCTS FY2024-25
       auctioned 4.62 M m³ (not "up to 13 M"); 30% single-bidder; 12-mo MDE ≈ 0.15 → GATE-FCST-03 timing (n_req ≈ 325
       anytime-valid reached ≈ 13–14 months after start) and BCTS figures.
    d. C099/C059 settled: no powered skill claim for δ < ≈ 0.35 (≈ 0.5 anytime-valid) on Southern aggregates; gross-
       miscalibration alarm reaches 80% power only if cross-product ρ ≤ ≈ 0.1 (0.74 at n = 24).
    e. C100/C056: TTPT revises prior periods and re-posts; LDAF Q1-2026 pine sawtimber −28% on revision; 40%/53%
       suppression confirmed → first-publication snapshots mandatory on every lane (P2 §10 already; verify).
    f. PM-6 tripwire "< 10 epochs at M12" always fires (calendar allows 6–8) → lead fixed P6 PM-6 signal.
    g. C045/C046 (compute speedup) not audited dynamically (rch timeout); C proxy 1.5–8× vs numpy → keep speed claims
       as TARGET with GATE-GROW-COST measurement.
26. MOR AUD01 (substrate, 26 claims: V11 P14 H1):
    a. C001/C003: FrankenSim's "two asupersync versions" appear only in its UNCOMMITTED Cargo.lock; committed lock
       has one; robotics' 2026-11-27 lock settles on single 0.7.0 → P5A §30 wording.
    b. C004: a [patch] of asupersync cannot fold published fsqlite 0.5.1 onto 0.7.0 (patch only applies within
       ^0.6.2); only an unreleased fsqlite (path/git pin) or a subprocess removes the split; an exact =0.6.1 pin fails
       to resolve → P5A §30 posture options.
    c. C091: single asupersync 0.7.0 in main closure holds statically (276 pkgs), but asupersync 0.7.0 with default
       features off pulls ≈ 40 required third-party crates (not 4); fsci-conformance depends on asupersync; fastmcp
       =0.6.2 keeps MCP out of main closure (sidecar posture confirmed).
    d. C015/C081/C082: mining's seal is openable through the public API (ScoringHarness::new(seed_root, tag)
       rebuilds the key; fmine-verify/tests/gate_touch_01.rs:284-292 does it; seed_root is in observations) → the
       process + OS-user sealer (fforest-sealer) is required, not optional; P4 §27 cites this as the lesson.
    e. C094/C009/C010: published fsci-opt 0.5.1 says MIT with no LICENSE file; repo LICENSE carries the rider (owner
       decision D-14); FVS has tagged releases (2027.1.1, FS2026.3) and an unchecked NVEL submodule; SN build ≈ 3.9 MB
       Fortran (not 1.31 MB) → P5A lift list / P3A M-FVS-SN sizing.
27. P3A R1 integration flags (cc_2, R1_cc2_integration.md "Flags for the lead"):
    - P5B queue (agy_1): REF-258 also refuses FiaPairCorpus construction against an unpinned snapshot; 3DEP DEM in
      the MVC-0 row (also CC-08).
    - P2 (sent): 120→252 (statutory, exit 7); 257 owns FIA summed-EVALID case, 102 generic; 101 generic with P3A
      130/701/711 as specialisations; §9.4 140→123.
    - P4 queue (cc_3 after lead review): name P4's KA-1 as KA-1a; size the V_cont grid (site × age × stock × price
      classes, continuation years) so GATE-GROW-COST-01a can measure t_table on it; decide whether an Elicited-card
      proposal verb exists (register in §29.4 or state there is none).
    - Beads: BD-185 (GATE-REG-KA-01) has no dependent → cc_1 bead-graph audit decides (milestone exit bead must
      depend on every §40 gate bead).
    - Size watch: P3A 1,364 → 1,648 lines; P4 1,525 → 1,686. R2 integrations must be net-neutral (replace, never
      append) — assembled plan ≈ 10.5k+ lines against a 9.5k target.
28. P2 R1 integration done (R1_P2_integration.md). Lead decisions: auction lane = one e-process per author over BCTS +
    WA DNR (cluster ids; authors unpooled, INV-FCST-5); GATE-FCST-03 at M3 is i = 1 (n_req ≈ 370 vs ≈ 435 by month 18),
    fallback month from repro/fcst03_alpha_spending.py (P7 §40.5 updated). P2 applies R2-07 stale IDs and writes 9 bead
    patches. Routed: P3A rename 701 ConservationResidual → GrowthStepResidual (cc_2); P3C 126 CarbonPoolNotConserved:
    specialisation at exit 3 or retire into 101 (P3C call); P4 OPEN-AUTH-10 default "unanchored", not "uncounted" (cc_3).
29. P3C R1 integration done (R1_P3C_integration.md; 1,225 lines). Gates resized with exact OC (ACCT-02 n = 142/arm:
    0.958 at spec, ≤ 0.048 at alternative; FIELD-03 98/103; KILL-RISK-PHYS 34/41); 126 retired → 101; 411 → P5B 252;
    WA protocol adopted (row Unregistered until read). Routed: P5A drop FMT-FAKEY-1 and 560–562 (sent); P4 (cc_3 queue):
    adopt PlanLineStaleNotice, fix P4.md:979, §29.4 names requirements.toml and tax_rules.toml.
30. Bead-graph audit (cc_1, BEADS_GRAPH_AUDIT.md): accepted. Lead rulings: E5 oracle-lane Landbase month 3 (not 2;
    BD-156/168 titles follow); E7 GATE-MILL-02 is M3 (OPEN-MILL-1); new M2 closer BD-348; P7 E1–E7 applied by lead
    (FSIM-01 not an M2 gate; KA-1a exact cents; Week-1 raw capture; WP-03/04 start ≈ day 33; P3B kills in §40 tables).
    cc_1 applies the tested bead rows (append-only) and README A12; WP-09 owner (cc_3) removes BD-322/323 rows.
31. P5A R1 integration done (R1_P5A_integration.md; 931 lines, bytes −19). Lead applied: P3C FMT-FAKEY-1 register
    line, §34.7 → §34.3, OPEN-ACCT-4 narrowed; P2 OPEN-LEDGER-1 closed; spine §S9 core modules, growth `fit`,
    fforest-belief at M2. Routed: P6/P7 rider default, L-05 at M1, §32.13 cite, App. H registries (lead integrator);
    P4 §29.9 269 and transport 570/571, §29.4 distribution_targets.toml + franken-stack.lock, P4:1685 "Retired:" in ID
    column (cc_3). STALE BEADS for a single end-of-R1 bead refresh: P5A list BD-004, 010, 012–016, 041, 072, 076, 077,
    106, 405, 445, 446, 448, 453, 454, 463, 502, 508, 527, 529.
32. Lead-parts R1 integration done (R1_lead_integration.md; lead files +4.7 KB, assembled −3.9 KB; xref lead 18 → 0;
    kill arming is one map in assemble_plan.py; repro/appendix_d.py and repro/critical_path.py added). Spine exit 9 is
    now "outcome unknown" (LD-17). Routed for R2 integrations:
    - cc_1 beads: BD-142…145 and BD-360 move from BD-349 to BD-348; BD-416 → M3 under BD-499; BD-526 → M4 under
      BD-529; README line 41 (gate records live in the ledger, not TOML files); BD-389/495 `gates/*.toml` wording;
      BD-495 KILL-FCST-2 milestone; BD-263 uses LD-04 spec; BD-342 `gym qualify`; milestone-closure check.
    - P2: claim-ceiling refusal code in 491–499; GATE-DET-01 bead (sent to the P2 R2 integrator).
    - P3A (cc_2, R2): GATE-SCHED-CHECK-01 → M2; GEO-01..03/LB-04 month-9 grace; KA-1a 333.53; reconcile KILL-GROW-COST.
    - P3B (cc_1): GATE-MKT-02 → M4; month notation for GATE-DEC-01 and GATE-MKT-01.
    - P4 (cc_3, R2): name triggers for KILL-GYM-1, -2, -5, -6.
    - P5A (R2): confirm the two-wave unlock order (P7 §40.4); GATE-INT-FSQL-02 bead.
    - Note: bead/README wording says gate records are `gates/*.toml` in places; the lead integration made the
      ledger the home of gate records (LD-05), with registries/gates.toml holding definitions only.
33. P5B R2 integration done (R2_P5B_integration.md; P5B −14,460 B; xref P5B 2 → 0). Lead added the App. H.1 rows
    for card_conventions.toml, mill_events.toml and mirror_identity.toml. Routed:
    - P2 (sent to the P2 R2 integrator): §10.4 FirstPublicationHashed for WPU0811/HOUST plus the AD/CVD/§232 row;
      §10.5 LDAF MDE reconcile; §10.8 resolver snapshot mirror-only (ERGO-06); §10.9 `fforest forecast lanes`.
    - P3B (cc_1, R2): §18 and §19.3 consume §33.8 `AnalogMillUniverse` (FMT-MILLU-1); remove mill-seeding prose.
    - P4 (cc_3, R2): register mill_events.toml, mirror_identity.toml and `fforest exchange promote` (§30.5) in
      §29.4; §29.6 cites §33.7 for the six epistemic.provenance fields.
    - Beads (single refresh): BD-090 type list (LicenceTier; Label replaces ConfidentialityAxis; MirrorReceipt,
      NoticeEntry, LicenceTierKey, Cadence; ResolverSourceSpec); BD-105 done_when = §33.8 step-6 known answer,
      REF-271, REF-266 residual-name check; BD-106 OPEN-DATA-2 retired as FACT (C009), FVS audit is OPEN-GROW-13;
      BD-199 consumes FMT-MILLU-1; BD-429 FirstPublicationHashed, FRED HOUST [U], horizons 1 and 3, OPEN-DATA-3
      trade-only (GHGRP AA → OPEN-DATA-4).
34. P3B R1 integration done (R1_P3B_integration.md; P3B +8.3 KB, 0 xref findings). Lead rulings and routing:
    - GATE-LIFT-01 L-05 stays M1 (P5A §31.7). M0 geometry comes through the oracle lane's external preprocessing,
      so M0 does not wait on the L-05 lift. Beads: BD-446 drops BD-444; BD-444 gets its own GATE-LIFT-01 (L-05 row)
      record under BD-349.
    - The six cross-WP edges that skip an exit or interface bead (BD-115→BD-001, BD-281→BD-090/092,
      BD-293→BD-260, BD-294→BD-261, BD-340→BD-252) get listed in the beads README interface table or re-routed
      (cc_1). Then gen_beads.py makes the warning exit 4. P7 §40.1 now cites gen_beads.py.
    - WP-16 stale P3B text (BD-517, 522, 523, 525): cc_1 applies its six tested rows through lead_patches.tsv.
    - P2 (sent): ContractorId, ReservationId and ScaleTicketRef in fforest-core::ids; §10.9 forecast verbs as a
      Verb table.
    - P3C (sent): 918–920 and 1022 map the nine §25.3 classes, not 5 flags × 4.
    - P3A (cc_2) and P4 (cc_3): the chain order is PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord
      (P3A:1278, P4:141). P4 confirms §28 tail_ceiling compares CVaR95.
35. P2 R2 integration done (R2_P2_integration.md; P2 −17 B; xref P2 2 → 0). Lead ruling: GATE-CAL-01 (exact
    binomial, R = 370 per challenge, 3,110 worlds, ≈ 37 core-h) is a one-time M1 gate run with its own §27.14
    budget line; GATE-GYM-COST-01 caps ConfirmationRequests only. Routed: P4 (FMT-ENV-1 row → §11.4, §29.6 example
    validates, aliases cite §10.9, OPEN-AUTH-10, §28.12, INV-AUTH-9, INV-SURF-9, explain); lead (H.1 ids.toml and
    refclass.toml; App. I 110, 111, 235, 236, 492; D.4–D.6, PD:84, P6:101 cite §10.9; assembler --help); P3A
    (coverage atoms for §9.4). Verb map: lead appended P2's forecast due/resolve/lanes, monitor show →
    forecast monitor show, investigate open|show → forecast investigate open|show, robot-docs ceiling.
    Still open: P5B TTPT lag (27–88 d against 46–72 d) → R3. Beads (refresh): new BD-116 bootstrap registrar;
    update BD-289, 291, 495, 260, 292, 293, 294, 275, 048, 065, 401; BD-088's done_when takes the new
    GATE-DET-01 text.
36. P5A R2 integration done (R2_P5A_integration.md; P5A −85 B; xref P5A 10 → 1, the 1 being a tool bug the lead
    fixed: check_xrefs.py range ends `X-6…8` now include the end id). Whole-plan xref after P2+P5A+P5B: 12, all in
    beads WP-10/14/16 (XREF_REPORT_R2a.md). Routed: P4 §29.4 registers `fforest exchange promote` and
    registries/card_conventions.toml. Beads (refresh): BD-113 (GATE-INT-FSQL-02 budget limits, two-run kill,
    planted negatives); updates BD-027, 441, 443, 446, 450, 464, 466, 041; new beads for L-07 (fs-voi
    knowledge-gradient lift), 527, 539, exchange promote, card_conventions.toml.
37. P3C R2 integration done (R2_P3C_integration.md; P3C −49 B; xref P3C 2 → 0; GATE-ACCT-01 known answers in
    repro/acct01_known_answers.py, gate arithmetic in repro/p3c_gate_arith.py). Lead applied: P5A:53 cites
    ADR-ACCT-01 / P3C §25.3; P5B FMT-DIALECT-1 rows carry vendor and export version. Routed: P4 (ScenarioIndex path
    fields, §28.1 Fermi row 428,571 t / 16,484 loads, ERGO-11/13 marks); P3A (OPEN-GROW-10, ADR-GROW-10); P3B
    (DegradeRule deadlines, nine G-QOE-1 thresholds). q_min = 0.5 is already in P2 §7.5. Open for R3: confirm 258's
    scope (P5B). Beads (refresh): BD-475, 489, 516, 367; BD-485 cites 266, not 252.
38. P3B R2 integration done by cod_1 (R2_P3B_integration.md; P3B 118,370 → 115,192 B, −3,178 B; xref P3B 0 → 0;
    all 39 ADRs carry why and rejected; 19 OPEN rows carry owner, milestone and default). Routed to P4: §29.4
    registers plan list|show|status|packet, decision card list and the --measurement / --from-stdin / --async
    traits; §27.4 imports PriceProcess and ImpactElasticityFamily. Beads (refresh): BD-105/199 (§33.8 fixture,
    271/266, no reseeding); BD-198/200/206/236 (four §19.9 processes, martingale control, two-equilibrium KAT,
    Indeterminate in the sign band); BD-221 (§14.7 engine via --measurement, KA-6); BD-263 (GATE-DEC-01, months
    9–12); BD-374/377 (42.35 h kiln charge, 535, M3 held-out); BD-475 (§17.6 salvage defaults);
    BD-516/517/522/523/525 (nine QoE classes, 2,916 fixtures, 198 at the boundary; WP-16 patch rows); BD-526 M4.
    Assembler warns: 5 beads under no milestone exit bead (BD-216, 217, 218, 219, 468) → refresh.
39. P3A R2 integration done (R2_P3A_integration.md; P3A −50 B; xref P3A 0; repro/p3a_r2_integration.py 60 checks;
    new GATE-GROW-VOI-01 and REF-715; VOI engine = reweighting loop, fs-voi KG is its large-W limit check). Lead
    applied: P5A L-07 row note; repro/p3a_r2_arith.py marked superseded (kept). Routed: P4 (elicitation registry
    and VOI verbs in §29.4, KA-1a cites §15.1, job contract); lead (H.1 elicitation row; milestone tables).
    Beads (refresh pass 2): BD-361 M2 (148 on 60 planted violations); BD-221 (VOI flags, 714/715,
    GATE-GROW-VOI-01, P(≥ 97/100 | 0.99) = 0.982); BD-185 (§15.1 table, margins $1.66 / $2.86 per ac, LEGAL-01
    codes 140–144); GEO grace to month 9; three FIADB checks in M0 week 1; a bead for GATE-GROW-VOI-01.

## Carry-forward to review round 3 (R3 must close these)
- P2: define shared types with fields once (ClaimRef, Interval, Ratio, Digest32, EvidenceClass, SeasonMask,
  PhiloxKey, FlipMargin); P2 §7.4 still points outside the plan (from R2_P3A_integration).
- P5B: TTPT lag 27–88 d vs 46–72 d; confirm 258's scope (edition mixes now 113; NSVB edition mismatches).
- All parts: 94 OPEN register rows have no default (assembler warning, §39.1; R2_RULES §1). Each owner adds the
  default or the OPEN closes.
- Size: assembled plan still above the 1.15 MB cap after R2 (verify after P4 + lead land).
40. Bead refresh R2a done by cod_1 (BEADS_REFRESH_R2a.md: 139 field patches over 81 beads; new BD-022, 028, 116,
    117, 188, 460; 488 beads, 1,426 edges, 0 cycles; gen_beads exit 0; milestone-ancestry warnings cleared).
    Lead R2 integration done (R2_lead_integration.md; lead parts −5,624 B assembled; repro/r2_lead_checks.py).
    Lead rulings:
    - Size cap: applies to the plan without §42 (assemble_plan.py: 920,000 B, 10,400 lines; prose now
      915,678 B). §42 is bounded per row: done_when ≤ 800 chars (19 over now → refresh pass 2 tightens them).
    - KA-n, PX-nn and D-nn families: definition sites suffice (check_xrefs.py); every cite must still resolve.
      Whole-plan xref = 0 (XREF_REPORT_R2b.md), before P4's R2 lands.
    Bead refresh pass 2 (after P4 lands): P3A routes (note 39); P4 routes (§27.14 budget and BD-262; BD-247/248
    for GATE-GYM-POSCTL-01 and the weak-baseline task; BD-269 exit; BD-338 strong-slate/regret check); lead routes
    (BD-418 and GATE-OPEX-01 / KILL-OPEX-1 under BD-499; C5 critical-path edges BD-030/039/041/060/061/270/277/
    280/282/291; a run bead for GATE-GROW-VOI-01; BD-087 and BD-383 rate bounds from named fixtures; BD-002
    allowlist names fforest-sealer; title tags on BD-139, BD-350–354, BD-217); the 19 over-long done_whens; then
    move GATE-GYM-POSCTL-01, GATE-OPEX-01 and GATE-GROW-VOI-01 into their Exit-gates blocks once run beads exist.
41. P4 R2 integration done (R2_P4_integration.md; P4 −67 B; repro/p4_r2_arith.py; xref 0). All eight parts are
    through R2. Lead applied: App. D gym power form → the P4 §27.20 J = 8 register (473/583/737/857); verb map gains
    P4's new verbs, and two merges split (growth forecast register → forest growth forecast register; hazard absence
    show → risk absence show) because their flags differ. Queued to cod_1: P2 FMT-ENV-1 row; §10.9 COST-01 cap
    27.12 core-h; P3A §14.8 inputs (11,352 world-arms, 27.1 core-h; 1 µs = 74.6 core-h).
42. Validation probe R2 (VALIDATION_PROBE_R2.md): 9/12 sampled beads No, 3 Partly; 5/8 ADRs fail on why (P3B, P3C).
    Cause: the size cap beat justification. Lead rulings: R3_RULES.md (priority correctness > self-containment >
    justification > size; prose cap 1.0 MB for R3; full-coverage sweeps). BD-432: the proper-score runner and Ville
    monitors are WP-08's (§10.6/§10.9 engine); WP-13's BD-432 runs the campaign settlement through it, with no second
    scorer. App. H.1 gets registries/noclaim_allowlist.toml when P2 adds it. Probe routing by part → R3 inputs.
43. R2 closed (2026-11-28). OPEN defaults: all 94 rows now carry a default (OPEN_DEFAULTS_R2.md, OPEN_DEFAULTS_P4_R2.md;
    no new decisions). Bead refresh R2b (BEADS_REFRESH_R2b.md): 105 patches over 74 beads, new BD-179, 228, 247,
    248, 418; all done_whens ≤ 800 chars. Verb map applied in one pass (parts 141 + beads 132 rewrites; two wrapped
    spans in P3C fixed by hand). Lead: nine named interface beads in beads/README.md (C5 edges: BD-021, 440, 441,
    442, 044, 062, 065, 068, 079); GATE-GYM-POSCTL-01 (M1, M2 re-run), GATE-GROW-VOI-01 (M2) and GATE-OPEX-01 (M3)
    moved into §40 blocks with gate_beads rows. Checks: assemble problems=0; gen_beads exit 0, 0 warnings; xref 0.
    Snapshot: planning/snapshots/plan_after_R2.md. R3 inputs: planning/reviews/R3_inputs/R3_*.md; brief R3_BRIEF.md.
