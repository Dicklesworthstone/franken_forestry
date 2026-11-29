# FrankenForestry bead refresh R2a

2026-11-28 · cod_1 · Planning source refresh

Applied Integration Notes 31–38, the routed R1/R2 bead handoffs, and the stale-text and milestone findings. Appended 139 field patches covering 81 existing beads and added six rows in the owning WP files. The six tested WP-16 rows from the R1 P3B report are present verbatim in the patch history. Later patches on those rows follow the current §19, §20, §25 and §26 gate definitions. The single gate-map edit assigns the M1 lift record to BD-444. The generated `beads.tsv` includes the applied projection.

## New beads

| Bead | WP | Outcome |
|---|---|---|
| BD-022 | WP-00 | Register the Sitka FMT-CARDCONV-1 dry-basis row. The missing-row fixture refuses 531 and the restored row gives 10,800 MPa at 12% MC. WP-00 owns registry setup and WP-14 exercises it in the card gate. |
| BD-028 | WP-00 | Round-trip the §30.6 registry subset and refuse the four out-of-subset fixtures with 527 and source location. The stack-lock parser consumes this work. |
| BD-116 | WP-03 | Start auction, TTPT and PPI registration in week 2, with atomic baselines, a hash-chained NDJSON file, daily M0 witness receipts and archive estimates of n, SD[d] and ρ̂. |
| BD-117 | WP-03 | Promote a staged exchange artifact under the mirror role and exercise bad digest, unpinned input and unlisted format refusals without changing the promoted state. The data-lane owner supplies the command path. |
| BD-188 | WP-05 | Lift L-07 into inventory/kg at M2, match origin blobs and 1,000 Gaussian menus, record the due lift row and refuse the edited blob. WP-05 owns the inventory destination. |
| BD-460 | WP-14 | Reject malformed pinned material rows for grammar, unit and dimension faults with 539 and the pack, line and field. Feed those fixtures into GATE-CARD-01a. |

## Existing beads

| Bead | Changes |
|---|---|
| BD-004 | Added bin allowlists, M0 carbon/authd/M3-verb refusals and the WIP alarm outcome. |
| BD-010 | Added the FA exit-table digest, Oracle version and tool digests, and the TOML-subset prerequisite. |
| BD-012 | Restricted worker paths to pinned archive exports and named the pin and feature refusal fixtures. |
| BD-013 | Added closure package caps, S0/K I/O checks, the ingest-clock exception and the process allowlist. |
| BD-014 | Asserted the nine justified duplicate pairs and refusal of an unskipped pair or an unnamed rider crate. |
| BD-015 | Moved to 269, the byte-exact rider slice, repository licence fallback and the empty target allowlist. |
| BD-016 | Added check-crossings, format and package fixtures, and FA link refusal 563. |
| BD-027 | Added substrate-probe read boundaries, NewTag disposition, re-pin/no-op criteria and digest re-derivation. |
| BD-029 | Included the M0 card-conventions registry in the WP-00 exit. |
| BD-041 | Cited §30.8 for KernelCtl and §12.4 for the classes. Specified Philox, cancellation and det selection outcomes. |
| BD-048 | Named the four UU forms, consumption predicate, 0.05 floor, registry fields and 490 fixtures. |
| BD-065 | Made missing principal 235 explicit and checked storage/score separation for two agent sessions. |
| BD-072 | Pinned slim-runtime-profile and the feature-tree outcomes. |
| BD-076 | Distinguished the transitive franken_kernel package from prohibited references and tested fsqlite::blocking. |
| BD-077 | Added closure and skip checks, P-7 JSON/replay goldens and LabRuntime fixture outcomes. |
| BD-088 | Added canonical output and trace equality across both targets, serial/parallel and cancel/resume, with separate certificates and no undeclared dependencies. |
| BD-090 | Updated LicenceTier, P4 Label, the receipt and notice types, Cadence and ResolverSourceSpec. |
| BD-105 | Pinned the two-county mill fixture, exact allocated capacities and the 271/266 negatives. |
| BD-106 | Replaced OPEN-DATA-2 with the FVS licence fact and OPEN-GROW-13. Logged nine rider repositories and the release default without an M0 owner-decision gate. |
| BD-113 | Added FIADB coverage, receipt file size, per-state time/RSS limits, truncated and overrun fixtures, and the Oracle fallback trigger. |
| BD-115 | Made the pre-workspace Week-1 raw capture independent of BD-001. |
| BD-119 | Included the bootstrap producer and exchange promotion in the WP-03 exit. |
| BD-198 | Pinned the four PriceProcess variants, cross-ISA draws and the nonzero/zero KA-12 martingale cases. |
| BD-199 | Used the same FMT-MILLU-1 digest, with dated removal, stress HHI and the two-equilibrium known answer. |
| BD-200 | Specified the Layer-2 condition envelope, equilibrium and tie fixtures, 179/104 and prospective-only removal. |
| BD-206 | Used the registered TTPT event window, 1% sign band, retained slots and the NotRun/Pending/fail dispositions. |
| BD-216 | Placed M2 data admission or its fail-closed OPEN-WOOD-1 decision under BD-348. |
| BD-217 | Defined quote and reserve fixture outcomes, canonical booking and the blocked disposition without admitted data. |
| BD-218 | Defined the conditional 24-schedule atomicity run, all replay counts and its blocked disposition. |
| BD-219 | Defined conditional dispatch at the M3 close, the 24/24 and 21/24 counts and its blocked disposition. |
| BD-221 | Routed the measurement flag and VoiEstimate through §14.7, with KA-6, six no-flip and six unresolved-sign cases, the §14.8 Gaussian gate and explicit refusals. |
| BD-236 | Used §19.9 process variants and elasticity families, the martingale control, release-order fixture and paired league replay outcomes. |
| BD-260 | Froze 370 independent worlds per challenge, onset at 13 and one hidden slot per world for the shared sealer campaign. |
| BD-261 | Fixed the null campaign at 2,000 worlds × 24 blocks, with one count per alarmed world. |
| BD-263 | Aligned GATE-VALUE-01 with the 82-pair logging/haul and rotation task, delivered-share fixtures and the pass/futility/indeterminate outcomes. The separately mapped recourse run is BD-225. |
| BD-275 | Named the §10.6 alarm thresholds, planted 49/28/65-block latency medians and 0/4,000 null alarms. |
| BD-281 | Routed through BD-119 and distinguished source admission, vintage conflict and observation refusals on the first-publication fixture. |
| BD-289 | Required the auction lane and imported the witnessed bootstrap entries without substituting the ledger-import time. |
| BD-291 | Required all three named families by week 6, the anchor record, zero late registrations and seven-day pinned resolution. |
| BD-292 | Specified exact challenge/null allocation and the Pending cost disposition. |
| BD-293 | Routed through BD-269 and asserted S=278–314 and foil S′≤258 on all three challenges, with one alias record. |
| BD-294 | Routed through BD-269 and asserted ≤83 of 2,000 alarms and sharpness loss <0.10 over 24 blocks. |
| BD-340 | Matched on BD-252's unique M1 seal record through BD-269. A changed host/build needs a documented rerun. |
| BD-343 | Fixed the known-answer references and specified exact KA-1a values and cross-target build matching. |
| BD-344 | Used the live KILL-GYM-7 checkpoint and stated wedge PX, foil, exclusion and NC-1 outcomes. |
| BD-348 | Added the M2 L-07 row and the M2 woodflow admission/default disposition. |
| BD-349 | Added the M1 L-05 run. |
| BD-367 | Named survey outcomes and the curator, schema, time and criteria for the registered 41-case risk benchmark. |
| BD-374 | Added the 42.35 h charge, missing closure refusal and M3 in-domain worker admission. |
| BD-377 | Pinned the held-out charge domain, 17/20 moisture and 20/20 mass closure, and the M3 fallback. |
| BD-401 | Adoption appends authority. Independent reconciliation yields Derived and shared roots refuse 236. |
| BD-405 | Made the MCP transport and rider refusals and role-profile limits explicit. |
| BD-429 | Used first-publication WPU0811 and HOUST horizons 1 and 3, trade-only OPEN-DATA-3 and the GHGRP AA routing to OPEN-DATA-4. |
| BD-441 | Added payne.rs and 10,000 trig inputs with half above 2²⁰. |
| BD-443 | Compared 1,000 e-process paths with the archived origin Oracle. |
| BD-444 | Added the separate M1 GATE-LIFT-01 record and origin degeneracy goldens. |
| BD-445 | Corrected the QMC line ranges, exclusion and re-key and specified the ten-dimension hybrid fallback. |
| BD-446 | Removed the M1 prerequisite from the M0 run and named which lift rows are due at each milestone. |
| BD-448 | Added the CardPin BLAKE3 bundle records, digest reproduction and 530 mismatch cases. |
| BD-450 | Added the Sitka inputs and convention refusal, plus the 4-5, 4-9 and 5-3 known answers. |
| BD-453 | Added offline CardPin verification, gate goldens and malformed-row prerequisite and refusals. |
| BD-454 | Corrected §34.9 to §34.4 and verified one-to-one expansion of the upstream-ask ranges. |
| BD-463 | Pinned the three worker archive exports, worker digest, staging output path and failure refusal. |
| BD-464 | Specified the FMT-SURF-1 binary layout, BLAKE3, interpolation, fit, staging and 533/534 fixtures. |
| BD-466 | Asserted the rerun digest and held-out fit equality, off-box 533 and the two-pin fallback. |
| BD-468 | Placed the P5b patch and char-rate oracle under M3 with the downstream HHV disposition while upstream is pending. |
| BD-475 | Used the five transmission channels, seasonal salvage schedules, unscored default and insurance refusal 213. |
| BD-485 | Changed real-entity attribution to 266 and specified the reference-only NDJSON outcome. |
| BD-489 | Made document-backed verification human-only and asserted 414 with contractor show, plus document-only work order and 420. |
| BD-495 | Used measured ρ̂, n_eff and the projected gate month, with null sweep, skill threshold and ledger disposition. |
| BD-499 | Added the conditional dispatch chain and the P5b patch as M3 dispositions. |
| BD-502 | Added the FA executable digest to pin output and named the pin and reachability fixture outcomes. |
| BD-508 | Corrected the §34.3 ownership and stated the one-record FA suite outcomes, including exit 9, Unknown and reconciliation. |
| BD-516 | Specified all nine formulas/thresholds and one explicit FS-3 case per class, including 198 at the recurring-metric boundary. |
| BD-517 | Applied the handoff and pinned all 2,916 fixtures, per-class thresholds, 198 and the single gate/alias record. |
| BD-522 | Applied the 1,000-resample handoff and specified the 799/800 stability boundary, the constrained result and refusals. |
| BD-523 | Applied the handoff and used the current §20.12 enumeration, eight plants, Pending result and time/bounds criteria. |
| BD-525 | Applied the handoff and used §19.13 and §10.6 for the first-release TTPT monitor, coverage, carry error and resolution/power outcomes. |
| BD-526 | Kept M4 and specified the count re-check against BD-495's registered blocks and admission threshold. |
| BD-527 | Corrected §34.3 and retained the two-pin bridge kill, Unknown reconciliation and the four routed M4 dispositions. |
| BD-529 | Corrected §34.3 and specified the M4 ledger evidence, accounting ranking, certificate/fallback outcomes and claim ceiling. |

## Verified existing dispositions

- BD-142–BD-145 and BD-360 already sit under BD-348 with the titles set by the R1 lead routing. BD-416 and BD-417 already sit under BD-499, and BD-526 sits under BD-529 and depends on BD-499.
- BD-007 and BD-389 already use ledger gate records, as does the bead README. BD-290 already owns the M0 KILL-FCST-2 decision. BD-342 already uses the registered gym qualify invocation.
- GATE-DET-01 already has BD-088 and GATE-INT-FSQL-02 already has BD-113. This pass refreshed their criteria.
- The route naming BD-263 alongside GATE-DEC-01 describes two gates. §26.12 and the gate map place GATE-DEC-01 on BD-225, with 36 configurations × 4 disruptions and the months 9–12 run window already in the bead. BD-263 is the §2 GATE-VALUE-01 run.
- Six cross-WP warnings resolved through an independent BD-115, BD-119 for BD-281 and BD-269 for BD-293, BD-294 and BD-340. The generator's existing warning and exit behavior was sufficient for this refresh. Gate status for BD-217–BD-219 is conditional on BD-216's pass, and the M3 close accepts documented blocked dispositions when that evidence is absent.

## Second pass

- **P3A-only routes.** BD-361's M2 BET-SCHED-1 and 148 fixture, the BD-185 stumpage table and $1.66/$2.86 margins, BD-182's LEGAL-01 codes 140–144, and the GEO coverage-atom criteria in BD-142–BD-145 remain for the Part IIIA handoff. Their previously ruled milestone edges are already correct. Also carry BD-157's 300 ns, 4.68 s and 32 B cost terms, BD-168's joint χ² recovery region, the Hargreaves/Ra fixture, and the Week-1 FIADB/NSVB data questions from the newly landed P3A report. BD-221 already had a first-pass P3B route, so its shared interface and outcomes follow the landed §14 text.
- **P4-only routes.** Follow the owner report for the §27.14 request budget and BD-262, the GATE-GYM-POSCTL-01 and weak-baseline beads proposed as BD-247/248, the exit via BD-269, BD-338's strong-slate check, and the remaining gym and authority patches. The R1 P4 open list includes BD-234/237/239/240, BD-252/259, BD-303/304/310/313, and BD-396/397/404. Some of those have prior patches and need checking against the final P4 definitions before any new patch.
- **Lead-only routes.** Follow the finalized lead report for BD-418 and the GATE-OPEX-01/KILL-OPEX-1 addition to BD-499, the critical-path changes and interface decisions affecting BD-030/039/041/060/061/270/277/280/282/289/291/330/440–442/446, and the deterministic-fixture wording for BD-087/383. Reconcile BD-002/080 sealer naming with the existing patches when applying that report.
- **Verb migration.** The lead applies `R2_VERB_MAP.tsv` separately, including the BD-212 remedy. This pass applied routed flags on existing verbs and retained the already-landed BD-342 verb.
- **External plan issues.** TTPT release-lag reconciliation stays with P2/P5B in R3. The register-family policy and plan-wide size and OPEN-default warnings remain with the lead.

## Checks

| Check | Result |
|---|---|
| `python3 -I planning/beads/assemble_beads.py planning/beads` | Exit 0. Generated 488 beads. |
| `python3 -I planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md` | Exit 0 with empty stderr. 488 beads, 1,426 edges, zero cycles and unknown dependencies, and 113 mapped exit-gate runs. |
| `python3 -I planning/tools/assemble_plan.py --check` | Exit 0, `problems=0`. All five milestone-ancestry warnings cleared. The checked plan body was 1,168,367 bytes against the 1,150,000-byte cap, and 94 OPEN register rows lacked a default. No ARMS error on that snapshot. |
| `python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/beads1/plan.md` | Exit 0, `problems=0`. The assembled review copy is at the requested path. |
| `python3 -I planning/tools/check_xrefs.py --plan $BUILD_SSD/tmp/beads1/plan.md` | Exit 8 for the three existing structural families KA, PX and D. Zero section, individual-ID, verb or uncited-row findings and zero bead-owned findings. |
| Source and placement audit | Writer-file prefixes and the patch-history prefix match the pre-refresh bytes. All six IDs occupy free slots in the owning range. Verified 169/128/123/39/29 earliest closures at M0/M1/M2/M3/M4, including BD-216 at M2 and BD-217–BD-219 and BD-468 at M3. |

The R2a report's 12 comprised nine localized stale citations and three structural family counts. The nine localized findings fell to zero (two WP-10 IDs, three WP-14 section cites and four WP-16 section cites). A contemporary reassembly with the saved pre-refresh bead sources reproduced those nine plus an uncited 571 finding. The full 571 transport citation in BD-405 also cleared that finding. The delivery contains planning criteria and assembly evidence. No files were deleted and no Cargo commands were run.
