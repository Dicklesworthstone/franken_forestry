# R3 integration: P4 (§27 gym, §28 agency and assurance, §29 agent surface)

Input: `R3_cc_P4.md` (22 changes, ADR sweep §4.1, bead sweep §4.2), the P4 items in `R3_CROSS_PART.md` (lead, P3B,
P3C and P2 sections) and two coordinator notes (GATE-CAL-01 budget; lead ruling on Shadow, KILL-GYM-5, schemas).
The review's diffs target `R3_inputs/R3_P4.md`, so each hunk was mapped by its text. Files touched:
`planning/plan_parts/P4.md`, `planning/repro/p4_r3_arith.py` (new) and this report. Scratch, patch scripts and the
original backup are in `$BUILD_SSD/tmp/r3p4i/`.

## 1. Checks

| Check | Result |
|---|---|
| `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` | problems=0 |
| `python3 -I planning/tools/assemble_plan.py --check` | problems=0 |
| `check_xrefs.py --plan $BUILD_SSD/tmp/r3p4i/plan.md` | xref problems=0 (P4 and every other part) |
| `python3 -I planning/repro/p4_r3_arith.py` | PASS, exit 0 (about 30 s; §12 runs the KA-12 backward induction) |
| Lines over 118 columns in P4.md | 0 (5 before integration) |

## 2. Dispositions

| # | Disposition | What landed, and why |
|---|---|---|
| C01 | Agree wholeheartedly | `TaskContract` (FMT-TASK-1, a `tasks.toml` row frozen by `qual:admin` at campaign open) owns estimand, rule, `TestProcedure`, thresholds, endpoints, conditions and continuation. A request carries only `budget`, `quote`, `contract` and an optional `Tightening`. `TaskEquivKey` keys the α ledger (ADR-GYM-08, INV-GYM-14, 614). 611 is "off contract or loosening it", and 178 refuses at freeze. The reward hack is real: an author-set zero minimum effect promotes a tie with BL-2. |
| C02 | Agree somewhat | The fix is right: `PairedT` is the default, and `BoundedMean` needs its own simulated power. The review's EB numbers re-derive exactly: 17.51 and 24.80 slack against 7.37, power 0.23 and 0.004. But the register is not the exact paired-t sizing. Exact noncentral-t power at n = 473 is 0.9747 per component and joint ≥ 0.798, just under 0.80. Exact `PairedT` needs n = 475, 586, 741 and 862 (+2 to +5). So §27.20 labels the register as normal-quantile budget inputs and has the dry run size `PairedT` in t quantiles. GATE-GYM-POWER-01 says the same. |
| C03 | Agree wholeheartedly | `Release::Episode { controller }` replaces `Harness`. In Sim a sealer-held scripted `SimAuthority` signs roots, ratifications and tokens, and they verify only against `WorldKind::Sim`. Every world runs its registered path, so authority load measures real path use. |
| C04 | Agree wholeheartedly, modified | Lead ruling applied: synthetic-tenant Shadow (`shadow:syn-<W-…>`, BL-2 plays the humans) from M2, real-tenant Shadow waiting on OPEN-AUTH-11 (default "synthetic Shadow; no L1/L2", due M2). Added: the world-id grammar; unbound verbs refuse 110 with fix `world list`; orientation verbs report `world.kind: unbound`; `prepare --reserve` registers a recommendation; `execute` refuses 329; `world open --shadow` [M2]. Modification: P2 §12.6 makes `ledger anchor` an operator verb, so triage lists unanchored registrations as operator items, not as an agent `next_action`. |
| C05 | Agree wholeheartedly, modified | `<x>` means runtime-held and `{x}` means caller input. Fixed rows: 602, 611, 613, 313, 314, 315, 324, 327 and 328 (328 was a self-loop). New rows: 329 and 330 RoleRequired. Grammar: `effect prepare … \| --effect <digest> [--intent]`. Modifications: (a) new 331 for the stale-epoch claim (see §3). (b) 624's `fix_cmd` was `gym policy check`, the verb that raises it, so it is now null and `what` names the limit. (c) GATE-ENV-01(c) now also requires that `fix_cmd` is not the refused command. |
| C06 | Agree wholeheartedly | Past the wait, `job.accepted` exits 0. `job result` replays the finished envelope and exit. `job cancel` on qualify withdraws, and the index is spent. Sealer-job progress, eta and heartbeats are clock time against the release deadline, which closes an H and early-end leak. `JobView.result: Option<Digest32>`. Spelling fixed to `mill kiln run`. |
| C07 | Agree wholeheartedly, modified | A `Quote` is bound to the ledger head. The flags are `--dry-run \| --confirm <QUOTE-…>`. New rows: 626 (campaign not open) and 627 (stale quote). `gym tasks` gives the contract digest, head and next index, and `campaign status` lists receipts. Kind `commit` was added. Its examples are now `gym qualify` and `forecast register` only, because `ledger anchor` is an operator verb (P2 §12.6). |
| C08 | Agree wholeheartedly | Re-preparing a `Prepared` effect amends it in place, with history kept. From `Reserved` on, the code is 314 (revoke first), and `Revoked` or `ConfirmedNotSent` takes a new attempt. An exact retry exits 9 only while `Unknown`. This breaks the 313 → 314 loop. |
| C09 | Agree wholeheartedly | `batch.summary`; the batch exits with its most severe item (9 > 7 > 8 > 5 > 6 > 3 > 2 > 4 > 0); `--summary-only`; re-feeding is safe. |
| C10 | Agree wholeheartedly, modified | The rider is BL-5's artifact plus a harness-paid t₀ rider δ_c + ε_w, reachable only in `planted` tasks. δ_c, set on a 10n pre-run, puts the binding contrast at SNR 0.180 and the rest above it. Twenty planted tasks each run i = 1. One ledger would need n(20) = 976 and 473 core-h (re-derived). |
| C11 | Agree wholeheartedly, numbers corrected | Statistical defences are planted ≥ 2 se below threshold. Exact values: P(all 360 refuse) is 0.987 (review: 0.986; exact 0.98660), 0.575 at 1 se (review: 0.574; exact 0.5745) and 0.0001 at the threshold. Per-campaign promotion is 3.7e-5 (review: 3.8e-5; exact 3.748e-5). Mechanism defences, PX-08 and PX-20 pass on their named defeat in 20/20. Gate-run budget lines: POSCTL 271 core-h (27–68 at M1); PX-01 5,153 (515–1,288) as full requests, so each campaign is sized from its planted magnitude. |
| C12 | Agree wholeheartedly | Bracketing-minimum mark with a max bound, sound while V_cont is monotone in a cell (TV-01 checks). Each cluster's contrast subtracts the comparator's Σ(max − min) over stands whose handoff states differ. PX-21 added. |
| C13 | Agree wholeheartedly | Probe answers are 104 or `BuyEvidence`; probes count in J; the receipt prints the restraint share. |
| C14 | Agree, list modified | ≤ 7 non-excluded tools per MCP cluster, split by first noun with small nouns packed (`forest.growth`, `forest.inventory`, `forest.regime`: 7, 7 and 6). The check is GATE-PARITY-01's `xtask check-mcp-clusters`. |
| C15 | Agree wholeheartedly | The §29.6 example is now an R1 information purchase over the tail ceiling (ceiling M2), with an alternatives entry. |
| C16 | Agree wholeheartedly | `intent_schema`, `PlanLineRef.line: PlanLineId` (CLI `<plan>@<v>#<line>`), `Ratification` (FMT-RATIFY-1) and `TypedIntent`. Headroom = `qty.hi × (1 + tolerances.volume)`, with volume 0 if unset, since P3B's field is `Option<Ratio>`. |
| C17 | Agree wholeheartedly | A timeout slice carries a `triage --focus` next action; `capabilities` returns schema ids and pages by `--cluster`. |
| C18 | Agree wholeheartedly | FOIL-1…11, with FOIL-7 from M3. |
| C19 | Agree wholeheartedly | KILL-GYM-1's "best schedule" is the better of BL-4 and BL-6. BET-GYM-1: of the first 10 live campaigns, ≥ 3 with live minus artifact > 5% and a one-sided 95% lower bound > 0. |
| C20 | Agree somewhat | A_c = 2 outside `CorrectlySpecified` is valid for promotion (5,676 world-arms, 6.78 core-h, re-derived). It goes in as one legend line, not a new reference. The register, COST-01 and P3A's KILL-GROW-COST inputs stay at A = 6, because the printed split, detectors and BL-3…BL-6 descriptive contrasts use the full slate. |
| C21 | Agree wholeheartedly | robot-docs `flags` and `ceiling` (P2 §11.5); doctor vocabulary map; `explain` covers plan, receipt and campaign ids; `fforest-authd authority …` is its own binary; "dispute" becomes `fforest ledger replay`. |
| C22 | Agree wholeheartedly | Dispatch formula with α = 0.05 / request 1 / request 10 values (283–785 / 343–951 / 681–1,891) and the ASSUMED 2.1× anytime factor. AGENT-01 inputs for the borderline and mediocre agents. Everything cites `p4_r3_arith.py`. |

No change was rejected. The ADR sweep (§4.1) was applied to all 26 failing ADRs, each with a two-to-four-sentence
*Why* and a reasoned rejection, adapted to P4's citation ids rather than pasted. AUTH-03, AUTH-05 and SURF-03 were
also strengthened.

## 3. Other items applied

- **P3C (stale notice):** each effect records its units' obligation epochs at preparation. The fenced dispatch
  claim refuses new **FFOREST-REF-331** (exit 6, `stale_refs`, fix `obligations req matrix --unit <u>`) and holds.
  A claim won before the notice keeps its occurrence and is reconciled.
  - 331, not P3C's proposed 310: 310 is "plan deviation beyond tolerance" (exit 7) with a plan-diff fix, while an
    epoch move is a stale-state conflict whose useful fix is the unit's obligations.
- **P3C (FA handoff, §28.8):**
  - The `SlotKey` binds the occurrence, on the same reservation and release path.
  - The `Sent` compare-and-swap is the fenced claim, including the epoch check.
  - An unacknowledged `Sent` is `Unknown`, reconciled by key (P3C 506) and never resent (315).
  - An agent committing a human-review slot refuses 318.
- **P3C (other):**
  - `ServiceKeyGrant` (§28.6) registers bridge and mirror keys in `fforest-authd`. They sign preparation only, and
    rotation is a new HumanRoot-signed grant, never a §23 HumanAct.
  - 601 covers §22 carbon arms. G-COI-RPT and 319 are unchanged.
  - The "proof of signed roster" clause is not specific enough to act on (see §6).
- **Lead:**
  - `registries/truth_families.toml` (§27.6) and the forestry `registries/sod_policy.toml` (§28.9) row schemas,
    with the `registries/` prefix in §29.4. H.1 already has the rows.
  - KILL-GYM-5 is M1, because league worlds enter discovery at M1 (§27.6). This agrees with ARMS and BD-236.
  - The GATE-SEAL-01 "0/20 … 13.9%" parenthetical is removed.
  - OPEN-AUTH-11 is due M2, with default "synthetic Shadow; no L1/L2". Real-tenant Shadow and the pilot wait on it.
- **P3B:**
  - `ScenarioIndex.rates: RatePathId`, so §20.4 financing and §27.9 discounting draw jointly.
  - `MarketCondition::OwnImpact(ResponseModel)` cites §19.9's `{ eta, baseline_flow, basket_volume }`.
  - `Mandate.tail_ceiling ≤ MandateCard.cvar.max_loss`.
  - KA-12's toy inputs are now printed. They are re-derived from scratch in `p4_r3_arith.py` §12: T* = 28, LEV
    333.53, gains +0.000 / +0.047 / +1.037%.
- **P2:**
  - §28.11 cites P2's S0 home for the data-only `Label` payload; the order, join and guards stay in P4.
  - GATE-CAL-01 at R = 500: §27.14's one-time M1 gate-run line is now 3 × 500 + 2,000 = 3,500 worlds, about 42
    core-h, 70 min on 36 cores (`p4_r3_arith.py` §11). This is **pending P2 integration confirmation**.
  - GATE-GYM-COST-01 stays at 27.12 core-h.
- **Registers** (PART-REGISTERS): FFOREST-REF-329, 330, 331, 626 and 627; FMT-TASK-1 and FMT-RATIFY-1. The
  INV-GYM-14 and OPEN-AUTH-11 rows are updated.

## 4. Re-derivations (`planning/repro/p4_r3_arith.py`, stdlib, `python3 -I`)

| § | What it checks |
|---|---|
| §1 | Register n (473 / 583 / 737 / 857) and exact `PairedT` power by chi-square quadrature (t₀.₉₇₅,₁₀ = 2.228 self-test), giving 0.9747, ≥ 0.798, and n = 475 / 586 / 741 / 862 |
| §2 | AGENT-01: 0.804 / 0.213 / 0.047, and 0.646 for two families |
| §5 | Dispatch pilot table and the 2.10× anytime ratio |
| §6 | PX-01 operating characteristic |
| §7 | EB slack and power |
| §8 | A_c = 2 |
| §9 | POSCTL |
| §10 | Gate-run physics at FS-1 and on the micro-basket |
| §11 | GATE-CAL-01 at R = 500 |
| §12 | KA-12 exact optimal stopping |

## 5. Bytes

P4.md went from 134,035 B to 152,929 B: **+18,894 B against the +11 KB budget, so +7.9 KB over.** The growth breaks
down as follows:
- **ADR *Why* sweep:** about +4.3 KB, measured on §27.3, §28.3 and §29.3. This is R3_RULES §1 item 3, and the
  review itself put it at +5 KB beyond its 11.6 KB.
- **Cross-part items assigned to P4:** about +2.6 KB. These are the two registry schemas, the FA handoff, the
  service-key grant, the epoch check, the KA-12 inputs and the P3B type fields.
- **C01–C22:** about +12.0 KB. The review estimated +11.6; the difference is 331 and the no-self-loop rule.

Cuts paid about 1.8 KB:
- the §27.2 verdict table became one sentence;
- KA-12's restated toy values went (its inputs went in instead);
- the §27.14 admission bullet now cites §27.4 and §27.19;
- the JobView comment duplicated §29.7;
- every new paragraph was rewritten tighter than the review's diffs;
- stray one-word wrap lines were reflowed.

No *Why*, algorithm, type or outcome was cut. The rest of P4 is dense with little restatement left, so the overage
is reported per R3_RULES §4. The items that require it are the ADR sweep and the cross-part items.

## 6. Coverage

- **ADRs checked 34/34.** 26 were fixed per review §4.1, and AUTH-03, AUTH-05 and SURF-03 were also strengthened.
  GYM-05, AUTH-08, AUTH-10, SURF-05 and SURF-06 pass unchanged.
- **Beads checked 115/115** (the review's sweep). Its 81 passes are accepted. Each of its 34 failing beads and 3
  missing beads was re-checked against the integrated text, and every fix it needs now has plan text to cite (§8).

## 7. Items for other parts

- **P2:**
  - §11.4: add `WorldView` with `kind: unbound`, `NonDecisionReason::Unsealed`, and the event ids `job.accepted`
    and `batch.summary`.
  - §10.8 / BD-276: an agent's investigation close refuses 330, not 304.
  - §12.6: `ledger anchor` is "operator kind", but FMT-VERBS-1's kinds are read, explain, plan, prepare, execute,
    commit and admin. Call it `admin`, or tell P4.
  - Confirm GATE-CAL-01 R = 500 (P4 §27.14 already says it).
  - Host the S0 `Label` payload that P4 §28.11 cites.
- **P3B:**
  - §19.11: 178's fix becomes `requires_input` qual:admin on the task contract (§27.10 refuses at freeze).
  - `QtyBand` is undefined, but §26's `PlanLine.qty` uses it and P4's headroom reads `qty.hi`.
  - Land `ResponseModel::OwnImpact { eta, baseline_flow, basket_volume }` (§19.9) and `RatePathId` (§20.4); P4
    cites both.
- **P3C:**
  - Use 331 (exit 6) for the stale-epoch claim, not 310.
  - §25 should match P4 §28.8's FA-handoff bullet and `ServiceKeyGrant`.
  - Say which "signed roster" needs proof. P4 has `HumanRoot` signers and service grants, but no roster object.
- **P5A §30.5:** FMT-ENV-1's owner is P2 §11.4, not P4 §29.
- **P5B §33.7 / BD-431:** a resolver snapshot by an agent refuses 330, not 304.
- **Lead:**
  - §3.2 Journey A: Shadow registers a recommendation and never executes. The 313 fix is now
    `effect prepare --effect <d> --intent {intent} --dry-run`. Use 66 loads and a CVaR95 tail ceiling.
  - Journey B: `gym qualify` takes `--budget`, `--dry-run` (quote) and `--confirm <QUOTE-…>`.
  - App. I: add codes 329, 330, 331, 626 and 627, and FMT-TASK-1 and FMT-RATIFY-1.
  - `R2_VERB_MAP.tsv`: job verbs belong to §29.7, `triage` and `next` to §29.5. Add rows for `brief
    plan|sale|company`. Mark `fforest-authd authority …` as not an `fforest` verb.
  - ARMS: KILL-GYM-5 = M1 already agrees, so no change.
  - GATE-OPEX-01 and the 12-week Shadow gates run on synthetic Shadow from M2.
  - The §39.2 OPEN-AUTH-11 row is now due M2, default synthetic Shadow.

## 8. Bead items for the R3 bead refresh

Review §4.2, as integrated:
- **Types and fixtures:**
  - **BD-222:** `Ratification` (FMT-RATIFY-1); test `ratification_binds_plan_version_lines`.
  - **BD-230:** the type list is `DecisionTier`, `MisspecKind::PriceProcess` (§19.9), `TaskContract`,
    `TaskEquivKey`, `TestProcedure`, `Quote`; refusal rows 601–627.
  - **BD-239:** the bracketing rule; PX-21 fixture `vcont_bracket_min_no_interpolation_credit`.
- **Gym requests and gates:**
  - **BD-240:**
    - Tests: `request_cannot_loosen_contract` (611), 626, 627 and 178 at freeze.
    - `PairedT` sizing in t quantiles (475 at i = 1).
    - `BoundedMean` admitted only with simulated power.
  - **BD-244, BD-254:** FOIL-1…11 and PX-21.
  - **BD-245:** 330; qualify `--dry-run | --confirm`.
  - **BD-247:** rider construction; 20 planted tasks at i = 1; the record gives δ_c and realized SNR.
  - **BD-250:** KILL-GYM-1's best schedule = max(BL-4, BL-6).
  - **BD-253, BD-262 (PX part), BD-344:** plant ≥ 2 se below threshold; P ≥ 0.987; 3.7e-5 per campaign; mechanism
    defences in 20/20.
  - **BD-255:** 20 seeded cases; fires at ≥ 11/20.
- **Surface and gates:**
  - **BD-269, BD-329, BD-419:** name the GATE-AGENT-01 journey template and pass rule. BD-269 also adds the
    KILL-GYM-4 check and depends on new BD-265.
  - **BD-300:** the §29.4 fields and kind `commit`; test `verbs_row_missing_id_discovery_fails`.
  - **BD-307:** `--focus`, `--actionable`, `next --count`, the 1 s slice rule, the timeout next action,
    `world.kind: unbound`, and unanchored Shadow as an operator item.
  - **BD-309:** doctor components and the vocabulary-map test.
  - **BD-312:** first-noun split; `xtask check-mcp-clusters`; fixture `forest_cluster_splits_by_noun`.
  - **BD-314:** cite `p4_r3_arith.py` §2.
  - **BD-321:** GATE-ENV-01(b)(c), `<x>`/`{x}`, and `fix_cmd` ≠ the refused command (624 is now null).
  - **BD-341:** pre-registration = the `TaskContract` row frozen by `qual:admin`.
  - **BD-342:** C07 flags; attribution from the §27.15 factorial after close.
- **Authority and effects:**
  - **BD-390:** `TypedIntent`, `PlanLineId`, `SimAuthority`, `Ratification`.
  - **BD-392:** `intent_schema` per class and the `registries/sod_policy.toml` row schema; test
    `prepare_rejects_intent_off_schema`.
  - **BD-395, BD-246:** registered path in every world; `Release::Episode`; 329; test
    `sim_release_uses_registered_path`.
  - **BD-396:** the headroom formula; `prepared_effect_amends_in_place`; `prepare --effect --reserve` after 327.
  - **BD-403, BD-418:** synthetic Shadow from M2.
  - **BD-406:** columns α = 0.05 / request 1 / request 10, with the formula.
  - **BD-412:** the named crash points, plus a stale-epoch race test (331 at the claim).
  - **BD-431:** 330.
- **New beads:**
  - **BD-265:** BET-GYM-1/KILL-GYM-4 live-capture record (the C19 statistic), under BD-269.
  - **BD-266:** BET-GYM-3 prospective TTPT price-class test, under BD-348.
  - **BD-267:** BET-GYM-4 tier-interaction share on the §27.15 factorial (< 25%), under BD-348.

Added by this integration:
- **BD-496:** the M3 KILL-CLAIM-1, KILL-UNIT-1 and KILL-SURF-ERGO checks, plus the BD-329 journey and pass-rule fix.
- **BD-293:** GATE-CAL-01 at R = 500 (3,500 worlds, about 42 core-h), pending P2.
- **BD-235:** the `registries/truth_families.toml` row schema; 620 on an unadmitted member.
- **BD-393:** `ServiceKeyGrant` registration and rotation.
- **BD-236:** KILL-GYM-5 at M1; `OwnImpact(ResponseModel)`; KA-12 inputs (BD-198 cites `p4_r3_arith.py` §12).
- **BD-234:** 624 refuses with a null `fix_cmd`, and `what` names the limit.
