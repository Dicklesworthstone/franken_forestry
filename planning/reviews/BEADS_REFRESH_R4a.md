# FrankenForestry R4 bead refresh, Pass 1

2026-11-28 · cod_1

Appended 139 field patches across 125 existing beads, one new WP-09 bead and three reviewed ancestry rows. The regenerated graph has 506 beads and 1,527 edges, up from 505 and 1,518. The existing bytes of each append-only source are exact prefixes. The bead README, gate map, WP catalog and other writer files match their starting bytes. Plan parts continued to change during parallel integration and were read only by this pass. No file was deleted.

## Items applied by source

| Input | Pass 1 disposition |
|---|---|
| `R4_lead_integration.md` | Verified the existing gate-record schema, close-reason grammar, calendar and tabular fixtures, oracle checks, locked exit scope, host/build invalidation and checked-at kills from `BEADS_ANCESTRY_R4.md`. BD-008/026/300 now cite registered FFOREST-REF-528. BD-058 still owns P-8 and BD-315 owns render-time G-CEIL-1. BD-052 references BD-315's 492 fixture from its AboveCeiling test. |
| `R4_P2_integration.md` | BD-030–053 use the current S0 ownership, W-/TEN- joins, exact NL-2 meet, 109/114/210 negatives, raised UU floor, INV-SUP-3 and registered absence rule. BD-060–082 cover the CAS roots and framing, crash cutpoints, committed corruption, GC pinning, proofs and sealed replay. BD-274–296 carry the frozen update order, monitor KATs, CaseDisposition, separate registration/SLA evidence and strict C052 due-roster audit. BD-401 names `agent_assertion_fixture`. BD-432/495/526/527 use the shared settlement and study design. BD-105/449/464 retain their S0 and CAS interfaces. |
| `R4_P3C_integration.md` | Verified the prior hazard, carbon, field and FA changes against §§21–25, including the carbon gate's conditional M4 follow-up. BD-386/402 now name the shared epoch fence and human-directed document boundary. BD-490–492 name the synthetic scope and tenant holds. BD-504 uses same-head proof, a separate Original batch check and an epoch-fenced FA Sent. Its BD-502/503 and BD-419 prerequisites already cover the pin, response mapping and §28 release work. |
| `R4_P4_integration.md` | BD-081/084/230/235/237/240 pin the S0 and sealer protocol, quote validation, exact retries, refusal accounting and type seal. BD-157/247/252/253/256/262/266/267/344 use the exact-t workload, deterministic battery, TTPT cutoff and corrected factorial share. BD-263 already gives VALUE n=101. BD-269/313/314/329/342/346/347/419/496 pin journeys, roles, argv, NDJSON and replay. BD-300–312 and BD-405 cover grant flags, scope, typed invalidation, eight documentation topics, cluster projection, MCP credentials and 571. BD-246/390–417/504 cover authority ownership, fence races, clean lineage and Sim-only review. BD-316 owns M4 `brief company` and sealed FS-3 fixture handoff. BD-529 waits on it and owns the CLI/MCP holdout and reruns. The graph carries the quote protocol through BD-081/089 into BD-313 and BD-237 into BD-269. BD-419 reaches BD-404 through BD-405 and BD-410. |
| `R4_CROSS_PART_from_lead.md` | Verified P4's exact-t and scope routes plus the 610 and ratifier contracts. Registered 528 in the consuming beads and applied the no-pin FA fallback in BD-508/527. Covered GATE-CARB-01's distinct disposition, synthetic field closure, all four month-9 geometry gates, growth lift/cost triggers, the LDAF 181 negative, fixed-λ market counts, admitted price modes, eligible TTPT scoring and the evidence-based data kill clocks. BD-331/332/335 retain the pinned EVALID and last-two-expected-issue scope. |
| `R4_CROSS_PART_from_P2.md` | BD-285 owns FMT-SETTLE-1 and BD-432 checks the snapshot/slot receipt, ordinal idempotency, changed-evidence 219, d_mean 0→1, x .5→1 and no monitor advance on restatement. BD-495/526 compare raw n with n_req, retain n_eff as diagnostic, bind the archive F-pivot and full null replay, disqualify live 231 and keep skill separate. BD-437/527 carry the same digest into M4. BD-092/105 separate missing-dialect 260 from malformed mill-event 272. BD-396 cites G-COI-ALLOC. |
| `R4_CROSS_PART_from_P3C.md` | Covered inclusive q_min and canonical P2 evidence/time type homes, ADR-RISK-01 freshness, the equipment refusal in BD-402, S0 Label/Untrusted, and FA absence after the owner is fenced and stopped. Existing BD-512/513/515/516 carry the accounting, CashBridge and sustaining-road evidence. The M3 carbon kill leaves CARB-02/03 independent. |
| `R4_CROSS_PART_from_P4.md` | BD-269/342/347 assert receipt details before and after scripted close. BD-404/419 cover isolated terminal approval, verified digest/version and separate denial paths. BD-157 uses the revised workload and caps. BD-386/412/504 cover the FA Sent epoch fence, BD-405 uses the registered transport predicate, and BD-431 separates M0 resolver availability from M2 exercise. |

## Sweep and ancestry

- Classified all 506 rows by their primary section. Swept the 261 Pass 1 rows for retired register IDs, renamed types, counts, thresholds, paths and section anchors. The 245 rows under §§13–20, §26 and §§30–34 were reserved for Pass 2 except for explicit handoffs in the eight inputs above.
- Retained explanatory tombstone and alias references where the text points to the live owner. CAL-01/02, EFFECT-01 and ACCT-02 each retain one run and one record. Removed the active ADR-SURF-07 citation. BD-341 now points to the task and quote owners in §§27.4/27.7, and BD-342 to the quote and verb owners in §§27.7/27.19. The normal sizing figures appear only as planning iterates. The VALUE, PX, POSCTL and COST closure evidence uses the exact-t register.
- Appended five dependency patches with six edges. BD-030 now waits on BD-031 for Replay's ForestTime. BD-090 reaches BD-031 via that named interface chain and directly reaches the CAS interface BD-061. BD-040 waits on BD-031. BD-043 reaches the document, evidence and measurand DTOs via BD-037/042. BD-529 waits on BD-316. The new row adds three more edges. BD-105, BD-432 and BD-464 already reach both BD-059 and BD-061.
- Three §12.4 candidates surfaced as the live S0 RealizationSetId declaration landed. BD-060, BD-064 and BD-068 build the frame, anchor and witness contracts. Their only appearances of the realization ID came from the checker's shared-section scan. Added reviewed allow rows against BD-159's inventory work and recorded S0 ID ownership in BD-030.

## Checker receipts

Commands ran with `python3 -I`. The scratch plan and full checker logs are under `$BUILD_SSD/tmp/br4/`.

| Check | Final result |
|---|---|
| `planning/beads/assemble_beads.py planning/beads` | Exit 0, 506 rows. |
| `planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md` | Exit 0, empty stderr, 1,527 edges, zero cycles, zero unknown dependencies and 124/124 exit-gate closures. |
| `planning/beads/check_ancestry.py --plan $BUILD_SSD/tmp/br4/plan.md` | Full-table exit 4. Zero Pass 1 candidates and zero ambiguous owners. Seven §14 candidates for FiaPairCorpus remain on BD-150/151/159/161/163/170/171 against BD-166, all reserved for Pass 2. |
| `planning/tools/check_types.py --plan $BUILD_SSD/tmp/br4/plan.md` | Full-table exit 4. Zero Pass 1 findings. Five bead-only names in reserved sections remain: ConvergenceTable (BD-127), FforestGeo (BD-137), PartialCycle (BD-155), ResolvedWoodMoisture (BD-458) and StandState (BD-161). |
| `planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/br4/plan.md` and `--check` | Both exit 0, `problems=0`. The soft line warning is 11,171 prose lines versus 11,000. Prose is 985,571 bytes against the 1,000,000-byte cap. |
| `planning/tools/check_xrefs.py --plan $BUILD_SSD/tmp/br4/plan.md` | Exit 0. Zero unresolved section refs, missing IDs, unknown verbs or uncited IDs. |
| Append-only source verification | 126 done_when, eight title and five depends+ patches. Three ancestry allow rows. The longest done_when is 798 characters at BD-396. |

## Items for the lead and Pass 2

- Name BD-186 as an interface in the bead README if a direct BD-296 → BD-186 edge is desired. BD-296 already reaches BD-285, and BD-349 waits on both the registration implementation and the audit. The direct cross-WP edge would trigger §41.2 with today's interface list.
- BD-052 references the downstream BD-315 guard and retains ownership of the AboveCeiling summary fixture. The provenance fold remains BD-303's, with its permitted BD-119 dependency. The early BD-090 clock ancestry now runs through BD-030.
- If KILL-CARB-RENDER fires at M3, allocate the conditional M4 re-admission bead downstream of OPEN-CARB-1 evidence and the M3 disposition. It must prove v5.1 admission, all §22.9 oracle cases and edition-scoped reopening. WP-16 has no free ID in its current range.
- Pass 2 owns the five undefined names, seven section-driven ancestry candidates and the full sweep of the reserved sections. Resolve the FiaPairCorpus candidates according to whether each bead consumes the corpus or shares a section with it. `PartialCycleLaw` is the defined §14 type. The named upstream moisture API is an external reference in §32.6 and needs an explicit Pass 2 disposition.
