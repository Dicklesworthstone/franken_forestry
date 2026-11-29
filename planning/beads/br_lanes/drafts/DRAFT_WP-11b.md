# B3 decision draft: WP-11b

Drafter: B3 decider for lane WP-11b, following MO_B3_DECIDER.md. Inputs: `B3_DECISIONS_WP-11b.tsv` (33 requests),
`B3_WP-11b.md`, the WP-11 context pack, and the coupled `DRAFT_WP-11a.tsv`, which I read for consistency.

Files in `planning/beads/br_lanes/drafts/`:

- `DRAFT_WP-11b.tsv`: 33 rows.
- `EDITS_WP-11b.tsv`: 17 plan edits (P3B 3, P3C 12, P5A 2).
- `PATCHES_WP-11b.tsv`: 7 done_when patches.
- `ROUTE_WP-11b.tsv`: 84 routes over 33 beads.

Dry run (never `--apply`): `apply_b3_batch: batch=WP-11b edits=17 parts=3 patches=7 register+=33 mode=dry`, exit 0,
no problems listed.

## Counts

| Scope | Rows |
|---|---:|
| answered | 0 |
| bead-only | 25 |
| plan+beads | 8 |
| undecided | 0 |

## Plan+beads items, ranked by beads unblocked

| Rank | Item | Beads | Plan edit |
|---:|---|---:|---|
| 1 | 11b-01 gate claims | 10 (BD-007, BD-375, 376, 377, 383, 384, 385, 386, 387, 388) | P3B and P3C register lines gain their ClaimType (9 lines) |
| 2 | 11b-30 BD-845 rows and the locked-row sequencing amendment | 8 (BD-845, 364, 381, 580, 474, 475, 302, 004) | P5A FMT-VERBPLACE-1 sentence |
| 3 | 11b-41 KILL-OBL-1 enforcement | 4 (BD-388, 803, 389, 006) | P3C §23.7 KILL-OBL-1 bullet |
| 4 | 11b-35 G-OBL-3 input form | 3 (BD-382, 387, 803) | P3C §23.4 types and a §23.5 bullet |
| 5 | 11b-17 BACKBONE-01 without OPEN-RISK-7 (lead item) | 2 (BD-384, 389) | P3C §21.9 sentence |
| 6 | 11b-11 hazard → growth::state edge | 2 (BD-380, 800) | P5A §31.5 K1 row |
| 7 | 11b-34 FMT-REQSET-1 encoding | 2 (BD-382, 388) | P3C Requirement.effective |
| 8 | 11b-37 LegacyLiability parcels and closing | 2 (BD-802, 803) | P3C LegacyLiability |

## Lead items (each with a recommendation and its plan evidence)

**11b-17: GATE-RISK-BACKBONE-01 while OPEN-RISK-7 is open.**

Recommendation: the lane's (b). The M2 run is registered with the predeclared applicability predicate "no admitted
OPEN-RISK-7 generator card at the run's commit". When that holds, it records NotApplicable, with evidence naming the
OPEN-RISK-7 decision entry or its absence, and the generator stays Assumed with no fitted release.

Evidence:
- §21.9 makes the gate Pending until the card registers both SEs (plan_now:6699-6703).
- §36.1 keeps a Pending required run open. It closes one only on Pass, predeclared NotApplicable with evidence, or
  Fail with a fired kill and verified fallback (plan_now:12760-12762).
- OPEN-RISK-7 is due at M2 with the default "Assumed generator; no fitted release" (plan_now:6731).
- KILL-RISK-BACKBONE fires only below 10 damaging landscape-years (plan_now:6711-6714), so it cannot close the run.
- As written, a late card blocks the WP-11 exit BD-389 with no lawful closure.

Changes: edit P3C §21.9, patch BD-384, and route BD-389.

**11b-18: owners of the §21.7 refusal fields.**

Recommendation:
- BD-580 completes 123, 127 and 403 (their fix_cmds name its rows).
- BD-804 completes 402 when it registers `risk contrast`.
- All four: retryable false, retry_after_s null, docs anchor.
- BD-006 still seeds every row.

Evidence:
- B3D-WP-00-07 lists no §21 owner.
- B3D-WP-04-09 gives each code to the earliest bead at which its fix_cmd resolves.
- The §21.7 fix_cmds name the §21.8 rows (plan_now:6640-6643), which BD-580 (M2) and BD-804 (M3) register
  (plan_now:6658-6660).
- 122, 490 and 491 stay with BD-040, and 619 with BD-230.

**11b-36: owners of the §23.5 refusal fields.**

Recommendation:
- BD-803 completes 408, 409 and 413 (their fix_cmds name its rows).
- BD-485 completes 410 (fix_cmd null, with the §23.5 fix_hint).
- 412 is same as B3D-WP-11a-65 (BD-368 there).
- 266 stays with BD-092, and 491 with BD-040.

Evidence: the §23.5 table (plan_now:7187-7197); the B3D-WP-00-07 split; and check-refusals needs each fix_cmd to
resolve when it is written.

**11b-30: amendment of B3D-WP-00-05 and B3D-WP-09-10 (row before library).**

Recommendation:
- A row at `verb_milestone_ceiling` whose handler adapter is absent is written by FMT-VERBPLACE-1 as
  `["locked-name"]` and refuses 322.
- Below the ceiling that set refuses 523, so every adapter lands before the next unlock.
- When the leaf's library bead lands after the row, that bead writes the adapter and its help, robot-docs and MCP
  parity. That means BD-364 for BD-845's six rows, BD-381 for `risk cvar`, BD-474 for `risk contrast`, and BD-475
  for insurance and transmission.
- Otherwise the registering bead writes the adapter, as B3D-WP-09-10 says.

Evidence:
- §21.8 orders BD-804 before its kernels BD-474 and BD-475, which depend on it (plan_now:6658-6660).
- In br, BD-364 depends on BD-845, and BD-381 on BD-580.
- Under B3D-WP-09-10 as written, check-verbs would refuse 528 at those row commits, because no library function yet
  exists for an adapter to call.

Changes: edit the P5A FMT-VERBPLACE-1 sentence, patch BD-845, and route BD-004, BD-302, BD-364, BD-381, BD-474,
BD-475 and BD-580. The lane asked about BD-845 only; the same gap exists for BD-580 and BD-804, so the rule is
general.

**11b-35 flag: Contract bindings.** The draft treats a crossing of a Law, an adopted Voluntary or a Contract binding
as 409.
- ADR-OBL-03 says adopted standards bind like law (plan_now:7066-7070). The plan says nothing explicit about
  Contract, so binding it like law is the fail-closed reading.
- If the lead or owner wants contract terms priced instead, the change is to the §23.5 bullet and to G-OBL-3's 408
  rule.

## Overrides of the lane, with reasons

| Item | Lane proposal | Draft | Reason |
|---|---|---|---|
| 01 | TAIL-01, OBL-01 and OBL-02 typed Security | KnownAnswer | Seeded generators with planted and lawful controls, the form of sibling ABS-01, which the plan types KnownAnswer (plan_now:6680). §21.9 says zero-failure gates test deterministic guards. |
| 01 | BACKBONE-01 typed KnownAnswer | Reconciliation | It compares the generator with held-out real blocks, which §35.1 says KnownAnswer does not prove. |
| 01 | OBL-01/02 run scopes | `GATE-OBL-01/v1 strata`, `GATE-OBL-02/v1 plans` | App. D.6 rates attach to the generator's own strata (plan_now:14530). |
| 03 | module `absence` | `survey` | §21.1 and §21.5 name it `survey` (plan_now:6360, 6516). |
| 05 | a new witness type | the S0 GateMeasurementRecord, checked by the kernel | The record is S0 and content-addressed (B3D-WP-08-08). No S1 import is needed. |
| 06 | 535 for a closure mismatch; 210 outside the admitted domain | 176 for both | Both are ungated use of the surface (ADR-MILL-05). 535 means no declared closure. |
| 08 | duplicates split per mill, including treating | 3 per GATE-MILL-03 fixture boundary | Treating is not a GATE-MILL-03 fixture. |
| 09 | a new `mill kiln charge list` | `--charge` is a CAS digest with no id_kind | B3D-WP-09-05: only id_kind arguments need a lister. |
| 13 | all format facts deferred to the OPEN-RISK-7 card | EventId, 218 and 619 decided now | Ids and refusals are format facts that a card cannot change. |
| 14 | record_max = the sum over hazards | the minimum over in-scope hazards | plan_now:6542 says "for any in-scope hazard". A sum admits values above every single record without UU. |
| 15 | a new `risk eventset list`; 402 on M2 rows | neither | B3D-WP-09-33 keys; rule (vi): 402's fix_cmd row is M3. |
| 16 | a 25/25 library/verb split | 50 library calls | `risk cvar` takes a world, not marginals (plan_now:6656). |
| 30 | a new `schedule list` | none | B3D-WP-09-05 and 09-33. |
| 31 | confirm_digest_required true on transition; a new landbase lister | false; none | The verified act binds the scope (B3D-WP-11a-58). Accepted commit rows use false (B3D-WP-09-07). |
| 34 | FootprintRef as bare hex | a subtable | FootprintRef is a struct (plan:2619). B3D-WP-00-16 spells a struct as a subtable. |
| 38 | the FA Sent arm cited as pending | that arm left to GATE-EFFECT-01 (BD-412) | BD-412 depends on BD-389, so no WP-11 bead can wait for it. |
| 41 | raise the ceiling to withdraw the automaton | the B3D-WP-04-87 run-time fallback | A row's milestone is a plan fact. A locked row below the ceiling refuses 523. |
| 42 | assert MIT; add a [[bans.deny]] table | the declared SPDX id, matched to the text; no deny table | B3D-WP-00-17 keeps deny.toml to [[bans.skip]]. A licence is recorded, not presumed. |

## Row pattern used (cross-lane consistency)

The FMT-VERBS-1 rows in 11b-09, 15, 30 and 31 follow B3D-WP-09-02, the latest accepted pattern, which supersedes
the 10 s timeout:
- default_timeout_s 30 on every row;
- idempotency "none (read)" on read and explain rows;
- input_schema is the canonical verb name, and output_schema is the FMT id or the canonical verb name;
- exits are 0 and 2 plus each listed code's exit.

B3D-WP-05b-18 supplies the commit and job values: 'principal+inputs' and dry_run available. B3D-WP-11a-45 uses the
same pattern for the other mill rows.

The [verb.mcp] profile is a §29.9 role profile (core, ops, gym, finance or steward; plan_now:10415), and the cluster
is BD-312's bucket:
- schedule and obligations: ops;
- risk: finance;
- `mill kiln run`: as the other mill rows (B3D-WP-11a-45).

Two flags for the lead:
- B3D-WP-06a-05 set the mill, market and value profiles equal to their cluster names, which are not §29.9 profiles.
  11a-45 inherits that through BD-197's row. That is outside this lane, so I flag it rather than change it.
- B3D-WP-11a-55's beads line says "BD-580: rows raise them" for 402 and 403. In 11b-15 each M2 row lists the §21.7
  codes its guards raise, which includes 403, but 402 is on no M2 row: no M2 leaf takes a physics request, and 402's
  fix_cmd names the M3 `risk contrast` row. If the lead reads 11a-55 as putting 402 on an M2 row, 11b-15 and
  11b-18 need that one line changed.

## Same as WP-11a (content left to the 11a drafter)

- 11b-02 is the same as B3D-WP-11a-62 (CONTRACT.md "Verbs and gates" lines land with the rows). It applies to
  fforest-hazard and fforest-obligations too.
- 11b-36's 412 part is the same as B3D-WP-11a-65.
- 11b-43's CELL-OBL Custom numbers and cell-owner crate are the same as B3D-WP-11a-57 and -59.
- 11b-42's fsci adapter module path is the path B3D-WP-11a's module rulings fix for BD-356.
- 11b-30's yield row latency is per B3D-WP-11a-81 (async_job). The propose and yield input_schema is the p.toml
  schema of B3D-WP-11a-04.
- 11b-38 and 11b-41 use B3D-WP-11a-57's T integration target and its fforest-runtime::obligations CELL-OBL
  appender.
- 11b-07 uses B3D-WP-11a-48's 175 triggers. 11b-08 uses B3D-WP-11a-52's masses. 11b-19 uses B3D-WP-11a-56's
  JointLawRow.

## New refusal code

**NEWCODE-B3D-WP-11b-41**
- Name: AutomatonWithdrawn. Exit: 3.
- Table text: "KILL-OBL-1 fired: obligation transitions and relief withdrawn; the read-only requirement mirror serves
  (§23.7)".
- fix_cmd: `fforest obligations req matrix --unit <u>`, with fix_hint "the mirror serves; re-entry needs a passing
  GATE-OBL-03 run".
- Citing bead: BD-803, which raises it and completes its fields. BD-388 files the assessment that activates it.
- BD-006 seeds the row.

The lead assigns the number (§23.5 / P3C range) and adds the P2 table row and any ADR-GUARD-02 range update. The plan
edit names the code without a number.

## Owner action

**11b-37: legal meaning of the indemnity window.** Does the indemnity's first Days field (duration) and its survival
Days run from closing, and do they combine as the shorter or the longer?
- Fail-closed default until the owner rules: the window is [closing, closing + min(duration, survival)], so the
  uncovered tail is never understated.
- Shadow and Real deals need the owner's ruling. Sim fixtures use the default.

## Dependencies between items

- 31 and 39 depend on 35: the PlanProjection file and the Violate/Satisfy terms. 31 also depends on 34 and 33 for
  the predicates `req matrix` evaluates.
- 32 depends on 30, because parity runs in the bead that writes the adapter.
- 41 depends on 30's 523 rule, which is why it does not move the ceiling.
- 05 and 09 depend on 01 (GATE-MILL-02 scope string). 09 depends on 06 (the 176 arms).
- 15 and 18 are paired on 402.
- 38, 39 and 41 depend on B3D-WP-11a-57. 36 depends on B3D-WP-11a-65.
- 40 depends on 33 and 34 (predicates, cells).

## Undecided

None.

## Self-checks (not enforced by the dry run)

- Every EDITS old occurs exactly once in its live part when the edits are applied in file order.
- New prose lines are at most 118 characters. Two register lines go over (GATE-MILL-03 at 128, BACKBONE-01 at
  121), as accepted claim-typed register lines already do (GATE-DATA-03 at 165). The §31.5 table row was already
  over.
- Each patch old occurs once in its bead's done_when. done_when lengths after patching:

  | Bead | Before | After |
  |---|---:|---:|
  | BD-384 | 453 | 563 |
  | BD-386 | 668 | 792 |
  | BD-388 | 284 | 399 |
  | BD-542 | 328 | 394 |
  | BD-580 | 355 | 431 |
  | BD-803 | 445 | 521 |
  | BD-845 | 366 | 468 |

- BD-382 (916) and BD-007 (799) are routed only.
- check_types over the plan with these edits and the patched beads: 0 undefined (baseline 0). The new §23.4 types
  are defined in their fenced block, and enum variants are written without backticks in prose.
- Cross-WP routes (BD-004, BD-006, BD-007, BD-302, BD-474, BD-475) change descriptions only and add no edges. No
  depends+ patches.
- Ancestry checked in br: every row bead descends from BD-329; BD-374 reaches BD-270 and BD-540; BD-382 reaches
  BD-180; BD-803 and BD-368 reach BD-063; BD-388 does not reach BD-803 (hence 41's closure at BD-389).
