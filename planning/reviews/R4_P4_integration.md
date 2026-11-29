# Round-4 integration report for P4 (§27–§29)

Integrated all 13 P4 review items and both route files present at startup. The plan is planning-only.
ADRs checked 34/34 (32 active and 2 retired). Beads checked 120/120 in the current 505-row table, including
BD-030 and BD-418. The reviewer covered 119 at its earlier snapshot. Bead changes are handed off below.

## Files and size

| File | Before (B) | After (B) | Net (B) |
|---|---:|---:|---:|
| `planning/plan_parts/P4.md` | 149,924 | 149,825 | **−99** |
| `planning/reviews/R2_VERB_MAP.tsv` | 12,121 | 12,650 | +529 |
| `planning/repro/r4_p4_checks.py` (new) | 0 | 15,043 | +15,043 |
| `planning/reviews/R4_CROSS_PART_from_P4.md` (new) | 0 | 5,008 | +5,008 |

The part satisfies the net-zero ceiling. The nine TSV rows are append-only. Backups of both existing edited files
are in `$BUILD_SSD/tmp/r4p4/pre/`. No files were deleted or bead sources edited.

## Review dispositions

| Review | Disposition | Integration |
|---|---|---|
| C01 | Applied with changes | One exact-t register, positive-control workload and full reference cost. |
| C02 | Applied with changes | Fixed 32-arm allocation and orthogonal denominator, with distinct dollar residual. |
| C03 | Applied with changes | Prospective TTPT cutoff and fixed, multiplicity-controlled comparison for each class. |
| C04 | Applied with changes | Gym DTOs and durable quote checks with exact retry before closed-campaign refusal. |
| C05 | Applied with changes | Four-world S0 DTOs, shared anchor and external-effect quote type. |
| C06 | Applied with changes | Fenced release, headroom and expiry across all paths, including FA Sent. |
| C07 | Applied with changes | S0 labels, OCAP scope and rights, and a fail-closed public lineage predicate. |
| C08 | Applied with changes | Leaf rows, session and grant filtering, transport and cluster rules. |
| C09 | Applied with changes | Frozen milestone journey routes, roles, separate M2 worlds and replay certificates. |
| C10 | Applied with changes | Two retired aliases, surviving owner rationales and strengthened active ADRs. |
| C11 | Applied with changes | Deduplicated §27 while retaining fixture mechanics and operative conditions. |
| C12 | Applied with changes | Deduplicated §28. Kept Sim review, recovery and Real hold. |
| C13 | Applied with changes | Deduplicated §29 and kept executable verb definitions and parity obligations. |

- **C01.** The register holds exact `PairedT` n = 475/586/741/862. The normal 473/583/737/857 values seed the
  search. At i = 1 their joint bound is 0.7976. Exact-t n = 475 gives 0.9752 component power and a joint bound
  rounding to 0.8015. At the reference size, 11,400 arms take 13.62 core-h and the end-to-end cap is 27.23.
  The continuation workload is 1,900 tables and 2.47 core-h. The POSCTL pre-run uses 4,750 clusters, at
  113.5 full or 62.4 mandatory-only core-h before 272.3 scored core-h. The conditional binomial pass bounds
  round to 0.969 at design power and 0.968 at the 0.80 floor. The 0.132 at 0.50 is a benchmark.
- **C02/C03.** Use the full factorial in Sim, including a scripted capital toggle at M2. Leave unresolved support
  and zero treatment variance Pending. The 80 frozen clusters give 2,560 arms and 3.06 FS-1 core-h. The
  orthogonal share for the two-role fixture is 1/3 while the dollar split is 0, 0 and +100 joint. Retain raw
  and corrected estimates with cluster uncertainty. TTPT fixes a challenger per active class before updating
  the §10.3 race, with bounded log scores from frozen bins and probability floor, and zero resolved issues
  leaves Pending. An adaptively picked leader would invalidate the proposed single-test-per-class threshold.
  The Gaussian OU KL 0.00963 per issue is a toy power illustration.
- **C04–C07.** The sealer's quote binds canonical request inputs without a recursive quote id in its preimage.
  Claims and wire fields keep S0 DTOs. The foreign-effect decoder cannot deserialize Episode authority, and
  each executable path uses the same epoch and single-winner claim fence. The public-lane check uses the
  existing licence join. Neither confirmation credentials nor a Shadow recommendation confer release authority.
- **C08/C09.** The journey inventory has 43 distinct journey leaves plus M4 `brief company`. Nine needed a TSV
  row. Each new leaf has an individual §29.4 row. Existing spelling and ownership win, including §12.6's
  `ledger replay <certificate>`, and the M1 scope-negative case uses the dispatcher without naming an M2 verb.
  MCP fanout applies a final stable partition when the read or action bucket still exceeds seven.
- **C10–C13.** P3C owns ADR-RISK-01 and P5A owns ADR-SCOPE-02. P4 retains ADR-SURF-02, INV-AUTH-7,
  OPEN-AUTH-10 and `Disposition`. The cuts remove repeated indexes, history and longer restatements. They
  keep the kernel transitions, named PX attacks and controls, thresholds, evidence rules and reasoned rejections.

## Incoming routes

| Source and item | Disposition | P4 location |
|---|---|---|
| `R4_CROSS_PART_from_lead.md` P4 #1 | Applied | §27.20 value gate exact-t, first futility and n = 101 |
| `R4_CROSS_PART_from_lead.md` P4 #2 | Applied | §27.19 receipt details and §27.7 quote bookkeeping |
| `R4_CROSS_PART_from_lead.md` P4 #3 | Applied | §28.15 ratify invocation and isolated approval |
| `R4_CROSS_PART_from_lead.md` P4 #4 | Applied with changes | §29.12 journeys, §27.15 share, §28.16 readiness |
| `R4_CROSS_PART_from_lead.md` P4 #5 | Applied | Both requested KILL register statements |
| `R4_CROSS_PART_from_lead.md` P4 #6 | Applied | Literal task and signature-act registry paths in owner sections |
| `R4_CROSS_PART_from_P3C.md` P4 #1 | Applied | ADR-GYM-10 tombstone, §27.6 owner, and §21.6 hazard DTO |
| `R4_CROSS_PART_from_P3C.md` P4 #2 | Applied | Explicit equipment/controller/vendor API boundary and refusal 420 |
| `R4_CROSS_PART_from_P3C.md` P4 #3 | Applied | §28.11 Label and §28.12 shared `Untrusted<T>` |
| `R4_CROSS_PART_from_P3C.md` P4 #4 | Applied | §28.8 fenced absence and new-plan release |

At toy SD 81.76 $/ac, $2.1/ac/yr, J = 8 and α₁ = 0.025, futility-first gives joint bounds 0.785368,
0.795069 and 0.804350 at n = 99, 100 and 101. The fixed-n value gate requires 101, design SE 0.529 $/ac/yr.
The implementation re-estimates SD before freeze. A single preregistered second look uses fresh worlds.

## Numbers changed or declined on re-derivation

- **P3A cost route.** The proposed 230.7 ns loaded limit assumes a fixed table cost. Under §14.4 the
  continuation table depends on c_rec. Use 220.7 ns at d = 0.10 and 234.8 ns at d = 0.05. Pure physics gives
  300.0 ns. At d = 0.10 the 100/300 ns workloads are 17.4/33.7 core-h at the new reference n.
- **PX reference.** The normal 3.7e-5 per-campaign probability and 0.987/0.575 all-refuse figures are replaced by
  the exact-t example at n = 475. The per-campaign value at 2 design SE is 3.812e-5. The all-refuse probabilities
  at 2/1/0 SE are 0.986370/0.572414/0.000110 assuming independent campaigns.
- **POSCTL and live lane.** Round 3's n = 473 is a normal iterate. At that n, POSCTL's exact-t joint and
  binomial bounds are 0.7976 and 0.966. The live lane's n = 20 gives 11.6% one-test power, replacing 12.4%.
- **Factorial and TTPT.** The design does not rely on the review's simulation-specific percentage bias
  reduction or an expected date for crossing an e-process threshold. Equal-weight factorial known answers and
  the OU-to-martingale one-step KL are independently reproduced. The shared-ledger POSCTL cost is 476.35 core-h.
- **Dispatch.** Request 1 takes 4.3–11.9 fixed-n months or 9.0–25.0 months under the assumed 2.1× multiplier.
  Request 10 takes 8.5–23.6 fixed-n months. The 9.0–25.0 value does not belong to request 10.

## Checks

| Check | Result |
|---|---|
| `gen_registers.py planning/plan_parts --out /dev/null` | problems=0 |
| `assemble_plan.py --check` and scratch assembly | problems=0 |
| `check_xrefs.py --plan <assembled>` | 0 global findings |
| `check_types.py --plan <assembled>` | 70 global, zero first used in §§27–29 |
| `planning/repro/r4_p4_checks.py` | drift=0 |
| `planning/repro/appendix_d.py` | drift=0 |
| Added lines and code spans | 0 over 118 characters and 0 split inline-code spans |

All tools use `python3 -I`. Reports and assembled plan are in `$BUILD_SSD/tmp/r4p4/`. The immediate
baseline had 85 undefined names globally and 14 first used in P4, plus P4's `SealedTruth` first used in P2.
The round opened at 98. The type checker returns 4 while global findings remain. The assembler still emits its
legacy line-count warning while the prose is under the one-million-byte cap. The global xref check was repeated
after concurrent P3C updates resolved its earlier 502/503 citation findings.

## Cross-part items routed

`R4_CROSS_PART_from_P4.md` has proposed text for the lead (§3 worked commands and Appendix D), P2 (S0 ids and
external witness), P3A (workload and trigger), P3C (surviving ADR-RISK-01 Why and epoch fence), P5A (MCP alias,
allowlist and transport), and P5B (resolver admission versus milestone exercise).

## Bead items for the lead

- **BD-030, BD-084, BD-230, BD-235, BD-237, BD-240.** Use §28.6's S0 ids/authz ownership and §27.4/7 DTOs.
  Validate quote provenance, expiry, single use, canonical body and campaign/contract/head scope. A stale or
  mutated commit gives 627, changed bytes under the same key give 625, exact retry returns the original
  result, and 613/627 spend no slots, budget or α. Preserve the admission-before-draw and one-finalization checks.
- **BD-157, BD-247, BD-253, BD-256, BD-262, BD-263.** Apply the P3A cost route and the exact-t power and costs
  above. BD-253 should record its per-plant design and exact-t reference example. BD-263 already gives n = 101.
- **BD-081, BD-252, BD-266, BD-267.** Align the e2e root, remove the IID rate inference from deterministic
  GATE-SEAL-01, require the registered TTPT cutoff and separate LDAF VAL, and record all 32 arm outcomes,
  the corrected variance denominator and the zero-denominator disposition. Match BD-267 to the post-close rule.
- **BD-269, BD-313, BD-329, BD-346, BD-419, BD-496.** Bind the §29.12 fixture manifests, exact role/argv/NDJSON
  oracles, recovery and replay. BD-313 seals ids and seeds before sampling. BD-419 checks the distinct
  `JT-M2-AUTH-SHADOW` and `JT-M2-AUTH-SIM` worlds. An M4 FS-3 holdout or its gate rerun needs the same fixture
  custody and an explicit dependency on an M4 surface closer when one is commissioned.
- **BD-300, BD-302, BD-306, BD-308, BD-310, BD-312, BD-405.** Validate `grant_flag`, cite ADR-SCOPE-02,
  use typed `PlanInvalidated`, cover all eight robot-docs topics, assign `brief company` to the M4 surface
  work, test regime=7 and read/action/overflow clustering, and verify MCP session, grant and 571 behavior.
- **BD-246, BD-390, BD-391, BD-394–398, BD-403–404, BD-411–412, BD-504.** Register 329/330/331 under BD-391,
  align the changed 315/627 semantics with their owning work, and use §28.6's DTOs. Test concurrent mandate
  headroom, ancestry, episode exclusion, checked plan bindings, pre-claim revoke, stale epoch and quote expiry,
  Shadow no-adapter behavior, isolated ratify approval, and fenced absence through FA. The effect gate checks
  exposure restoration, one dispatch winner and closure only on evidence.
- **BD-399, BD-400, BD-406, BD-407, BD-414, BD-416–417, BD-431.** Keep solo cents and the interaction share
  distinct. Test clean lineage including cache/memory and expired clearance. Correct the dispatch-month
  labels. Keep the ratifier evidence scoped to Sim and resolver verbs at M0 with their M2 exercise.
- **Edges.** Put the updated §27.7 quote/sealer receipt contract upstream of the BD-269/313 gym templates and
  the §28.15 authority flow upstream of BD-419's M2 run. Keep BD-504's same-head absence proof behind its pin
  evidence and §28 release dependencies. Retired ADRs keep aliases for backward references.
