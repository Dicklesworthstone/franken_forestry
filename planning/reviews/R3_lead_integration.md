# R3 lead integration (R3_agy_lead.md, C01–C19)

Date 2026-11-28. Input: Gemini's lead review (19 changes, +14.1 KB proposed). Every number taken from the review was
re-derived before it was applied. New repro script: `planning/repro/r3_lead_checks.py` (stdlib, seeded, about 10 s,
drift=0). `planning/repro/appendix_d.py` was updated for the App. D and §2 changes (drift=0).

**Coordinator ruling applied (GATE-FCST-03 / GATE-CAL-01).** C14's n_req/deff/ρ text was written and then reverted.
§40.5, §36's GATE-FCST-03 row, BET-4 and App. D.4–D.5 are byte-identical to their pre-R3 state. The §40.5 checks were
removed from `r3_lead_checks.py`. GATE-CAL-01's R = 370 (D.4, §36.2) is also left unchanged. Both are open items
below.

## Checks (final state)

| Check | Result |
|---|---|
| `gen_registers.py planning/plan_parts --out /dev/null` | problems=0 |
| `assemble_plan.py --check` | problems=0 |
| `assemble_plan.py --out …/r3lead/plan.md`, then `check_xrefs.py --plan` | problems=0 (refs, ids, verbs and uncited all 0) |
| `repro/appendix_d.py` | drift=0 |
| `repro/r3_lead_checks.py` | drift=0 |
| `beads/assemble_beads.py planning/beads` | 493 beads |
| `beads/gen_beads.py planning/beads --p7 …/P7_lead.md` | exit 0, 0 warnings; 120 exit-gate runs (was 117); 1,444 edges, 0 cycles |

## Bytes against the +18 KB budget

The delta was measured counterfactually. Both assemblies used the same snapshot of the other parts: one with the
pre-R3 lead files, assembler and beads, one with the current ones.

| Measure | Before | After | Δ |
|---|---|---|---|
| Assembled total | 1,225,818 | 1,238,658 | **+12,840 B** |
| Prose without §42 | 965,335 | 977,915 | +12,580 B |
| §42 (beads) | 260,483 | 260,743 | +260 B |
| Lead source files | 89,597 (the six edited) | 101,644 | +12,047 B |

That is within budget, with about 5.2 KB of headroom. By file: P01 +5,955; P6 +2,457; P7 +1,078; App. D +1,401;
App. H +772; App. I +172. PA, PB, PC and PG are unchanged.

## Dispositions

| # | Verdict | What was applied, and why |
|---|---|---|
| C01 | **Somewhat** | **Applied (union bound).** The bug is real: n = 82 needed four independent conditions, and under the union bound it gives joint power 0.788 < 0.80. I adopted **J = 8**, not J = 4, because GATE-VALUE-01 runs ADR-GYM-07's contrast vector (BL-2…BL-6 in `CorrectlySpecified`, BL-2 in the three other conditions). That gives **n = 99**, se 0.535, per-contrast power 0.976 and joint power ≥ 0.804. PASS has P ≤ 0.025 at $0 and ≤ 0.26 at $0.7. Futility is moved to α_1/8 per contrast, so P ≤ 0.025 at $2.1. The lower bounds on P(futility) assume no independence: 0.88 at $0, 0.45 at $0.7 and 0.08 at $1.4 (1.00, 0.99 and 0.47 if independent). J = 4 would give n = 84. **Rejected: the θ = 0.5 default.** FS-1 sells stumpage (C033), and Rayonier's delivered share is inferred, not verified (C044). Choosing θ to raise PASS odds trades guard strength for upside, which is the owner's call (OPEN-THESIS-1). Instead, one sentence now states that futility at θ = 0 under oligopsony is a finding, not a defect. BET-6 and the register row were updated, and BD-263 was patched. |
| C02 | **Somewhat** | **Applied (bias fix).** The bias is confirmed: the log-mean 90% test passes at a true arithmetic ratio of 0.5 with P 0.217 (log-SD 0.3), 0.327 (0.5) and 0.454 (0.7). **Rejected: Gemini's arithmetic t-test.** It is valid only under normal weeks. With lognormal weeks its seeded false-PASS rate is 0.081 (CV 0.3) and 0.106 (CV 0.5). I adopted **Cox's lognormal-mean bound at one-sided 95%**. Seeded results over 12 weeks: P(pass) 0.97 at 0.35, 0.06 at 0.5 (0.05 under gamma weeks); P(kill) 0.04 at 1.0, 0.88 at 1.3. Also applied: 95%, quarterly and annual proration, r_w > 0, and an autocorrelation rule. At lag-1 correlation > 0.25, the bound uses 4-week block means and waits for ≥ 6 blocks (AR(1) at ρ = 0.25 inflates the variance of the 12-week mean by 1.59×). BD-418's planted fixture is now UB 0.410 and LB 1.109; the bead was patched. |
| C03 | **Somewhat** | **Applied.** 313's `fix_cmd` is now `fforest plan status <plan>` (amend, then ratify). 71 → about 66 loads a workday (§28.5). "VaR estimator" → "tail estimator". The full `effect prepare --class --intent --plan-line --dry-run` / `--reserve` sequence is written out. The users table was updated: owner gets `plan packet`, `decision inspect --one-screen`, `authority ratify` (in `fforest-authd`) and `world mandate show`; the agent gets `plan request-ratification`. **Rejected: `--world shadow` on every command.** §28.4 binds the world through `FFOREST_WORLD`, and only Real must be explicit (FFOREST-REF-308); one binding clause replaces the flags. **Added beyond the review (R3_CROSS_PART item 6):** Shadow has no outbox (§28.4, rung L1). The journey therefore registers recommendations and scores them (`world score card`), and `effect execute` / exit-9 reconcile appear only "where effects leave". |
| C04 | **Agree** | **Journey B:** `gym policy compile|check`; `gym qualify` as an `async_job` (`job status|result`); only the disposition before close; detail refuses 610 (exit 6, `gym campaign status C`); after `gym campaign close C` (`qual:admin`), the effects and waterfall. **Journey D:** `data mirror` → `MirrorReceipt`; `data quarantine --file --dialect --source` → `QuarantineReport`; `data license-check`; `data exchange promote` (mirror role); LDAF is VAL-only (ADR-DATA-02, 181). Steward row: `mirror|quarantine|verify|license-check`. All spellings match §27.19, §28.15, §29.5, P5A §30.5 and P5B §33.7. BD-342 was patched. |
| C05 | **Somewhat** | **Applied.** "central $65, C033"; the robust row's unrounded components (5.25 + 2.11 + 1.20); the lead-proposed seven-loss order, stated as unratified (C024); four upside-for-guard trades (MinimaxVsStatusQuo, robust-only GATE-VALUE-01, §40.7 ceiling, closed Real); and OPEN-THESIS-1 as one closed question. The product claim is rewritten as a floor (BET-8) plus measured upside: BET-6 at M2, `fs1-value-nipf` labelled, FS-3 mill recovery at M4, and the uncalibrated silvicultural class once calibrated. **Rejected: the tier-2 text.** It conflated the weak NIPF baseline with robust headroom over the strong slate. |
| C06 | **Agree** | **ADR-WEDGE-01:** a C025 Why sentence and four reasoned Rejected lines (H-B5-A…D, from the Brenner verdicts). **ADR-NAME-01:** a new §6.1 with Decision, a three-sentence Why and three Rejected lines (`ffor` 0.0.7 published; `ffs-` is frankenfs; `franken-forestry-` verbose). The register row, §6 L10 and §39.2 now point to §6.1, and BD-002's title was patched. |
| C07 | **Agree** | D.1's terminal mark is now `M_w(s_H) − L_w(s_H)` per §27.9: ContinuationSpec, reference price path, tabulated V_cont for separable stands, otherwise rollout or enclosure, and KA-10. KA-1b's thin is $160/ac (20 t/ac at $8/t; P3A §15) worth +$103.32. ×3.2 → ×3.23. |
| C08 | **Agree** | D.9 now defines EVSI and the net value EVSI − c, with bounds 0 ≤ EVSI ≤ EVPI; EVPI is the zero-noise case. §14.7 and GATE-GROW-VOI-01 compute EVSI, and KA-6 is printed as $119.68. D.10 now separates the K = 6 lever Shapley waterfall (64 subsets) from the k = 5 tier factorial (32 arms, §27.15). The interaction share is the L2 variance share, matching BET-GYM-4's "of value variance". A counterexample shows the two forms differ: L1 0.2857 vs L2 0.0741. |
| C09 | **Somewhat** | **Applied:** D.2 MDE δ = 2.486/√n (P5B §33.9); D.8 in Rockafellar–Uryasev min form (P3B §20.4); D.11 k_BA = π/576 as a `units.toml` definitional constant (not `lift::det`). appendix_d.py checks all three. **Withheld (D.5 normal-mixture vs PairwiseRace n_req), per the coordinator's ruling:** P2's R3 C1 re-derives n_req. |
| C10 | **Agree** | RISK-11: 22.4 → 27.12 core-h (GATE-GYM-COST-01, §14.8). |
| C11 | **Agree, except M4** | **Added:** GATE-SUB-02 to §40.2 (run bead BD-027, under BD-029 → BD-330); GATE-LIFT-01's L-07 row to M2 (BD-188, under BD-348 only); GATE-LIVE-01 to M2 (BD-436, under BD-439 → BD-348 only). gate_beads.tsv gained the three rows in the same edit, and BD-348's done_when names both. The geometry grace was reworded: those gates are M2 exit gates, due at month 9. **Left out: GATE-LIVE-01 at M4.** No bead under BD-529 runs it, and LD-01 would fail; this is a bead item. |
| C12 | **Agree** | **Applied in ARMS:** KILL-LEDGER-1 M0 M1; KILL-DATA-03 M0 M2; KILL-GYM-7 M1 M2 (POSCTL-01 runs at M1, BD-247); KILL-CLAIM-1, KILL-UNIT-1 and KILL-SURF-ERGO M1 M3 (GATE-AGENT-01 re-runs at M3). The generated §40 kill lists show them. **Routed to P4:** KILL-GYM-5 (M1 in ARMS and BD-236, M2 in §27.20). |
| C13 | **Somewhat** | **Rejected: Gemini's 23 work beads / day 69.** It does not reproduce. Its lifts skip CI (BD-021), and its BD-120 → BD-043 edge lacks `Claim`, `ForestTime` and `EvidenceClass`, which the Landbase types use. **Adopted:** BD-440, BD-441 and BD-442 now depend on BD-017 + BD-021 (not BD-029); BD-120 on BD-021 + BD-044 (not BD-029 or BD-059). BD-017 joins the README's interface table. **Result** (generated §41.2): M0 28 → **24** work beads (day 84 → 72); M4 70 → 69 (day 207); BD-030 day 30 → 27; BD-120 day 60 → 42. The M0 chain now runs WP-00 → WP-14 → WP-01 → WP-02. §41.2 items 1–2 and the parallelism rule collapse into one edge rule (exit or named interface bead; gen_beads warns otherwise), which removes the internal contradiction. §41.1 gained one sentence on package-level two-way listings (BD-056, BD-057, BD-120). |
| C14 | **Somewhat** | **Applied:** §40.1 now names FFOREST-REF-492 ClaimAboveCeiling (exit 3, §11.5). **Withheld per the ruling:** the §40.5 ρ translation, which I had computed as ρ ≤ 0.04 at m ≈ 4 (month 20.4 at ρ 0.10, 24.9 at ρ 0.20). P2's registered-process n_req supersedes the 370 it rested on. **Routed to P2:** lane remediation (BLM O&C, IDL, OPEN-FCST-4). |
| C15 | **Agree, extended** | **H.1 rows added:** `noclaim_allowlist.toml` (§11.5), `truth_families.toml` (§27.6), forestry `sod_policy.toml` (§28.9, where P4 defines it; the review said §28.5) and, beyond the review, `tasks.toml` (FMT-TASK-1, §27.4), which P4 §29 says H.1 indexes. The intro now separates FA's pinned `sod_policy.toml` from forestry's, and `sod_policy` was dropped from FA_REGISTRIES. **Routed to P2 and P4:** the row schemas. |
| C16 | **Agree** | §39.2 now matches the §39.3 registers. OPEN-AUTH-8: M2, dual-control classes unavailable. The bundled row is split into OPEN-WOOD-1 (M2, fixed prices and shocks), OPEN-FIELD-2 (M3, no Shadow field lane) and OPEN-AUTH-11 (after M4, no L1/L2, Shadow unavailable). ADR-NAME-01 points to §6.1. |
| C17 | **Agree (verified)** | Mill KAs come from M2 (GATE-MILL-01 and -03 are M2), the `fs1-value-nipf` row needs its receipt (BD-248), and Southern stumpage is descriptive from M2 if GATE-LIVE-01 passes (BD-439 covers descriptive Southern streams). |
| C18 | **Agree, modified** | §36.1 now types `ClaimType`, `GateDef` (FMT-GATE-1), `Verdict {Pass, Fail, Indeterminate, Pending}` and `GateMeasurementRecord` (FMT-GATEREC-1). The fields match BD-007 and BD-270: run index and α_run, exit code, commit, Cargo.lock, n and n_eff, `synthetic`, `kill_fired`. `xtask gate record` writes it from M0 and `fforest-verify::gates` re-validates it. Definition-digest mismatch, a command that did not run, or missing arithmetic exits 8; synthetic + Reconciliation refuses 259 (exit 8). `Pending`/`Indeterminate` never close a milestone. §41.3's WP-08 row now says WP-13's settlement calls WP-08's scorer (the R2 BD-432 ruling). **Not invented:** a dedicated refusal code for gate-record rejection; that is routed. |
| C19 | **Somewhat** | **Applied:** the §0.4 check-close-reasons predicate (JSONL id/status/close_reason; command + 16–64-hex digest or GateMeasurementRecord id; normalized duplicates; exit 8). §35.2 gets a typed `OracleCaptureRecord` (FMT-ORACLE-1, registered in P6), with testpit rejections (exit 8: no record, digest mismatch, self-oracle) and `e2e/testpit.sh`. App. I gets the check-refusals rule and a generated sub-block line (assembler `SUB_BLOCKS`, from spine §S10). BD-006 and BD-271 were patched. **Rejected: FMT-REFUSAL-1 in App. I.** The refusal registry's row schema is P2's (§11.4, ADR-GUARD-01); routed. |

## Open items (lead, after other integrations)

1. **GATE-FCST-03 follow-up after the P2 integration** (coordinator ruling). Replace n_req ≈ 370 and deff ≤ 1.13 in
   §40.5, §36's row, BET-4 and App. D.5 with P2's registered-process n_req and its archive conditions. Then rerun
   the ρ translation in `r3_lead_checks.py` on the new n_req.
2. **GATE-CAL-01 R = 370 → 500 (3,500 worlds, about 42 core-h)** once P2 and P4 settle it. App. D.4 ("R = 370 …
   3,110 worlds, about 37 core-h") and §36.2 (same figures) still carry the old numbers.
3. **OPEN-AUTH-11 / Shadow availability.** The live default is "Shadow unavailable" until after M4, yet GATE-OPEX-01
   (BD-418) needs 12 weeks of FS-1 Shadow from M2. P4's R3 C04 (synthetic tenant) resolves this. When it lands,
   update §39.2's OPEN-AUTH-11 row and Journey A (P4's 329 for `effect execute` in Shadow).
4. Journey B gains `--budget` and `--confirm` on `gym qualify` only if P4's R3 C07 registers them.

## Items for other parts

- **P2.**
  - FMT-REFUSAL-1 row schema for `registries/refusals.toml` (§11.4; BD-006).
  - Name `registries/noclaim_allowlist.toml` in §11.5 and give its row schema (the H.1 row now exists).
  - A refusal code for gate-record rejection, now a generic exit 8 in §36.1 (or P5A's 515–549).
  - Confirm or define the id types §36.1 and §35.2 use: `GateId`, `KillId`, `BeadId`, `HostId`, `OracleId`,
    `SectionRef`, `Milestone`.
  - KILL-DET-1 decision-entry check in BD-088.
  - Lane remediation when ρ̂ breaks the deff bound (C14).
- **P4.**
  - Row schemas for `truth_families.toml` and `sod_policy.toml`, with the `registries/` prefix in §29.4 (BD-300).
  - KILL-GYM-5: M1 (ARMS, BD-236) vs M2 (§27.20).
  - Remove the "0/20 bounds a rate" parenthetical on deterministic GATE-SEAL-01 in §27.20 (App. D.6, BD-087).
  - KILL-GYM-4 check in BD-269.
  - M3 KILL-CLAIM-1, KILL-UNIT-1 and KILL-SURF-ERGO checks in BD-496 (now armed M1 M3).
  - Open items 3 and 4 above.
- **P5A.**
  - KILL-SUB-RUNTIME evaluation in BD-077.
  - A KILL-SUB-CLOSURES check bead under BD-348.
  - Note that the M0 critical chain now runs through WP-02 (BD-059 → BD-073 … BD-089 → BD-330), with 19 days of
    slack at day 72.
- **P5B.**
  - BD-092 vs App. I (251–271 live; in 550–559 only 553).
  - Confirm the `la-ldaf-quarterly` source id in `registries/sources.toml` (Journey D uses it).
  - BD-432 per §41.3's WP-08 row (settlement through WP-08's scorer).
- **P3A.** BD-120 is re-routed by lead patch to BD-021 + BD-044 (Landbase types no longer wait for the WP-01 exit).
- **Coordinator / bead refresh.**
  - R2_VERB_MAP.tsv corrections from R3_CROSS_PART item 8 (not a lead-owned file this round).
  - FFOREST-REF-157 is free (150–156 are used); allocate it to P3B's `CapitalProgramInfeasible` (exit 3).
  - NB-1 and NB-2 bead ids.
  - `r3_p3b_arith.py` copy.
  - FMT-RATIFY-1 and codes 329, 330, 626 and 627 reach H.2 and App. I automatically once P4 registers them.
- `planning/repro/r2_lead_checks.py`'s GATE-VALUE-01 and GATE-OPEX-01 sections are superseded by
  `r3_lead_checks.py`. The plan no longer cites r2_lead_checks.py for them, and the file was not edited.

## Bead items

- **Appended to `lead_patches.tsv`** (22 rows; 359 → 381 lines):
  - BD-440, BD-441, BD-442: `depends` BD-029 → BD-017, then `depends+` BD-021.
  - BD-120: `depends` BD-029 → BD-021 and BD-059 → BD-044.
  - BD-263: 99 pairs, J = 8, futility at α₁/8.
  - BD-418: Cox 95% bound, block rule, planted UB 0.410 and LB 1.109, P 0.97/0.06; one row shortens it to 797 chars.
  - BD-342: disposition only before close, detail refuses 610.
  - BD-002: title §6.1.
  - BD-348: LIVE-01 (BD-436) and the LIFT-01 L-07 row (BD-188).
  - BD-006: App. I title and exit list.
  - BD-271: FMT-ORACLE-1, exit 8 rejections, `e2e/testpit.sh`.
- **`gate_beads.tsv`** (with the P7 edit): M0 GATE-SUB-02 BD-027; M2 GATE-LIFT-01 BD-188; M2 GATE-LIVE-01 BD-436.
- **`README.md`** (with the §41.2 edit): BD-017 added as a named interface bead.
- **Still needed:**
  - A GATE-LIVE-01 M4 run bead under BD-529 (then add it to §40.6 and gate_beads).
  - Kill-check coverage for the new arming: KILL-LEDGER-1 at M0 (BD-330 or a WP-02 bead), KILL-DATA-03 at M2
    (under BD-348), and KILL-CLAIM-1, KILL-UNIT-1 and KILL-SURF-ERGO at M3 (BD-496).
  - A KILL-FIELD-1 check bead at M4.

## Files touched

- **Plan parts:** `planning/plan_parts/P01_lead.md`, `P6_lead.md`, `P7_lead.md`, `PD_appendixD_lead.md`,
  `PH_appendixH_lead.md`, `PI_appendixI_lead.md`.
- **Assembler:** `planning/tools/assemble_plan.py` (ARMS, FA_REGISTRIES, SUB_BLOCKS).
- **Beads:** `planning/beads/gate_beads.tsv`, `README.md`, `lead_patches.tsv` (appended) and `beads.tsv`
  (rebuilt).
- **Repro:** `planning/repro/appendix_d.py` (updated) and `planning/repro/r3_lead_checks.py` (new).
- **Scratch:** `$BUILD_SSD/tmp/r3lead/` (originals in `orig/`, counterfactual assemblies in `cfA3/` and
  `cfB3/`). No file was deleted.
