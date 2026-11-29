# Review round 1 (cc_3): the lead's parts P01, P6, P7 and Appendices D, H and I

Reviewer: cc_3, the P4 writer. I wrote none of the reviewed text. Host date 2026-11-27; the plan's own dates read
2026-11-28. I left the lead files untouched; every change below is a proposal for the lead to integrate.

**Scope.** I read the whole of `P01_lead.md` (Part 0 and Part I, including the rewritten §1.4), `P6_lead.md`
(§35–§39), `P7_lead.md` (§40–§42), `PD_appendixD_lead.md`, `PH_appendixH_lead.md` and `PI_appendixI_lead.md`. I
read the generated tables in a scratch assembly: `python3 -I planning/tools/assemble_plan.py --out <scratch>/plan.md`
gave 10,327 lines and `problems=0`.

**Cross-checks.** I checked the lead parts against P2, P3A, P3B, P3C, P4, P5A and P5B, `PLAN_SPINE.md`,
`INTEGRATION_NOTES.md`, `MOR_CLAIMS.jsonl`, `MOR_CASE.md` and the bead graph. For the bead graph I assembled
`beads.tsv` with `lead_patches.tsv` on a scratch copy, which gave 475 beads.

**Labels.** **FACT** means I re-checked it in this review by the probe in the Verification log at the end.
**DERIVATION** means I computed it here; the inputs are shown. **[verify]** marks something I did not check and the
owner should confirm.

## Ranked summary

| Rank | ID | Change | Lead file(s) | Kind |
|---|---|---|---|---|
| 1 | LD-01 | Close every milestone through the bead graph. M2 has no exit bead; 13 gates named in §40 have no bead or no path to their milestone's exit | P7 §40.1; beads | milestone feasibility |
| 2 | LD-02 | Move four gates to the milestone their bead and owning part can actually reach (SCHED-CHECK-01, MKT-02, REVIEW-01, GEO/LB) | P7 §40.3–§40.6; P01 §6 | milestone feasibility |
| 3 | LD-03 | Make kill arming explicit and generate the per-milestone kill tables. Today 11 of 112 gates arm a kill, one of them wrongly | P6 §36–§37; P7 §40; tools | architecture |
| 4 | LD-04 | GATE-VALUE-01: measure only levers the simulator models, and give the gate its missing arithmetic | P01 §1.4, §2; P6 RISK-02 | gate arithmetic, correctness |
| 5 | LD-05 | Keep gate definitions and gate records in separate homes, and register FMT-GATE-1 | P7 §40.1; P6 §36.1; App. H | architecture |
| 6 | LD-06 | Write the missing §36.2, the re-run rule, with worked thresholds | P6 §36; P7 §40.1 | gate arithmetic |
| 7 | LD-07 | Enforce the claim ceiling with a guard that exists. FFOREST-REF-491 is in no register, and two ceiling rows overstate | P7 §40.1, §40.7 | correctness |
| 8 | LD-08 | Thinning: §1.4 says the gym scores no thinning decision; P4, Journey B and M1 say it does | P01 §1.4, §3.3; P7 §40.3 | contradiction |
| 9 | LD-09 | The program bets name three unregistered kills and stale gates, milestones and counts | P01 §2 | consistency |
| 10 | LD-10 | Appendix C is cited four times but is not in the plan; 67 claim ids are cited 255 times | P01 §0.3, §1.4; tools | self-containment |
| 11 | LD-11 | Appendix D: the owning part governs, not D; fix four lines that have fallen behind the parts | App. D | correctness |
| 12 | LD-12 | Open the 14 crates of the M1-close unlock in two waves, and say which are module splits | P7 §40.4 | milestone feasibility |
| 13 | LD-13 | Risk and pre-mortem triggers: RISK-03 fires by construction; RISK-11 and RISK-02 cite superseded numbers | P6 §38 | correctness |
| 14 | LD-14 | §39.2 owner decisions: correct OPEN-GYM-1 and OPEN-GYM-2, add OPEN-THESIS-1, and widen the host-setup row | P6 §39.2 | consistency |
| 15 | LD-15 | §35 cites four gate IDs and one invariant that no register defines; register GATE-ORACLE-01 | P6 §35 | consistency |
| 16 | LD-16 | §35.4 metamorphic relations that the plan's own worlds break | P6 §35.4 | correctness |
| 17 | LD-17 | Exit 9 shares the word "Indeterminate" with a claim state, and its recovery verb is stale | App. I; spine §S10 | implementer surprise |
| 18 | LD-18 | Appendix H omits seven fforest registries | App. H | completeness |
| 19 | LD-19 | §1.4: label the lead's derivations, and fix one percentage and one range | P01 §1.4 | correctness |
| 20 | LD-20 | §41.2: the M0 critical path runs through WP-14's lifts, not WP-02; name all four interface beads | P7 §41.2 | milestone feasibility |
| 21 | LD-21 | Part 0 provenance: the evidence-row range, the [A] label, the appendix map, a process-history line, the WP for asupersync | P01 §0.2, §0.3, §6 | consistency |
| 22 | LD-22 | Stale counts and names in §35 and §40: KA counts, month notation, the GATE-SEAL-01 statement, OPEN-GYM-14 | P6 §35; P7 §40 | consistency |

**Blocking items.**
- LD-01 and LD-02 mean that M0, M1, M2 and M3 can each be declared closed while gates named in their exit tables
  have not run, or cannot run where they are placed.
- LD-04 leaves an M2 gate with no arithmetic. §36.1 says such a gate "cannot be run".
- LD-07 cites a refusal code that does not exist.

---

## Detailed changes

### LD-01: Close every milestone through the bead graph

**Analysis.** §40.1 says "A milestone closes only by gate records." The bead graph is what makes those records exist
before a close, and today it does not do that. For every gate ID named in §40.2–§40.6, I walked the ancestors of
that milestone's exit bead (probe P1 below). The M0 freeze is BD-330, M1's exit is BD-349, M3's is BD-499 and M4's
is BD-529. M2 has no exit bead.

- **M2 has no exit bead (FACT).**
  - The 29 gates in §40.4 sit under the WP-11 to WP-14 exits (BD-389, BD-419, BD-439, BD-469) or inside M1 packages.
    BD-262 (WP-07) runs GATE-GYM-COST-01 and the M2 PX-01 re-run. BD-187 (WP-05) runs GATE-GROW-CONTRAST-01.
    BD-223, BD-224 and BD-225 (§26 beads) run GATE-DEC-01 to -03.
  - Nothing aggregates them, so M2 can be "closed" with no bead showing that its gates ran.
  - GATE-VALUE-01 and GATE-FSIM-01 have no bead at all.
  - The M2 GATE-SEAL-01 re-run has no bead. M1's is BD-252 (with BD-340 as the host-match check), M3's is inside
    BD-499 and M4's inside BD-529.
- **The M0 freeze does not wait for M0's growth and honesty-loop gates (FACT).**
  - BD-330 does not depend on BD-162 (GATE-GROW-SBC-01), BD-168 (-RECOVER-01), BD-157 (-COST-01a) or BD-291
    (GATE-FCST-01). Its own done_when admits that "some of whose beads sit outside this edge set".
  - BD-162 sits at depth 40 in the graph and BD-330 at depth 39, so the freeze can be recorded before SBC-01 could
    have run.
  - GATE-INT-FSQL-02 is an M0 exit gate and arms KILL-SUB-FSQL, but no bead runs it.
- **M1 (FACT).**
  - GATE-DET-01 has no bead.
  - GATE-DATA-03 is run as "GATE-DATA-03a" (BD-111, BD-119), an ID that no register defines.

**Change.**
1. Add a rule to §40.1, quoted in the diff below.
2. Add a lead bead file with an M2 exit and the beads no writer owns.
3. Add lead patches to BD-330, BD-349, BD-111 and BD-119.
4. Add a check to `gen_beads.py`.

**Milestone exit beads may depend on internal beads.** The README's rule limits a writer's dependencies to other WPs'
exit beads and the interface beads. A milestone exit is lead-owned aggregation, so it may name the internal bead
that runs a gate. Without that exception the M2 gates that live inside M1 packages (BD-187, BD-223–225, BD-262)
cannot be aggregated at all.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -9,4 +9,9 @@
 - **A milestone closes only by gate records.** Each exit gate below has a gate record in `registries/gates.toml`
   (FMT-GATE-1, §36). A record holds the command, inputs by digest, the threshold registered before the run, the result
   and the bead that ran it. GATE-REG-01 checks both directions: every gate named here has a record, and every record
   names a gate in §36. A gate with no record is open, whatever the prose says.
+- **Every milestone has an exit bead, and every exit gate is upstream of it.** Each gate named in §40.2–§40.6 has
+  at least one bead whose title or done_when names it, and that bead is an ancestor of the milestone's exit bead:
+  BD-330 (M0), BD-349 (M1), BD-530 (M2), BD-499 (M3) and BD-529 (M4). `gen_beads.py --check-milestones` fails with
+  exit 8 otherwise. A milestone exit bead is lead-owned and may depend on the internal bead that runs a gate.
```

Proposed `planning/beads/beads_lead.tsv`. The ids BD-530 onward are past every writer range in the README; the lead
should confirm they are free. The owners named in the done_when fields are proposals.

```tsv
id	wp	title	depends	done_when
BD-530	WP-13	M2 exit: FS-1 at 100k acres, authority, first campaign and cards	BD-389,BD-419,BD-439,BD-469,BD-262,BD-187,BD-223,BD-224,BD-225,BD-531,BD-532,BD-533	Every §40.4 exit gate has a PASS record or a recorded kill fallback in docs/delivery/ (GATE-GROW-CONTRAST-01, SCHED-SOLVE-01, MILL-01..03, DEC-01..03, GYM-COST-01, GYM-PX-01 M2, SEAL-01 M2, AUTH-01, AUTH-02, EFFECT-01, LEAK-01, SCORE-01, CARD-01b, WORKER-01, FSIM-01, DATA-04, VALUE-01, RISK-*-01, OBL-01..03); gen_beads.py --check-milestones passes for M2; the M2 claim-ceiling rows are recorded in a decision entry.
BD-531	WP-13	§2 Gate bead: GATE-VALUE-01 robust-class headroom (M2)	BD-389,BD-262	GateMeasurementRecord for GATE-VALUE-01 as respecified in LD-04: task fs1-value-robust on its own spend ledger at i = 1, n from the joint form, pass probabilities at 0 and at $2.1/ac/yr printed before the run; KILL-VALUE-1 entry if the lower bound is ≤ 0.
BD-532	WP-07	§27.20 Gate bead: GATE-SEAL-01 M2 re-run on the M2 host	BD-252,BD-419	BD-252's registered battery re-run with the M2 additions (fforest-authd co-resident on the host, the MCP sidecar as an attack surface); 0 successes; the record names the host and sealer build; GateMeasurementRecord saved.
BD-533	WP-14	§32.13 Gate bead: GATE-FSIM-01 simbridge admission	BD-469	GATE-FSIM-01 record: one asupersync id, suite/stable toolchain, Component v1 (P5A §32.13); GateMeasurementRecord saved.
```

Lead patches (`lead_patches.tsv`, whose fields are `id field old new reason`):

```tsv
BD-330	depends+	-	BD-157,BD-162,BD-168,BD-291	LD-01: M0 exit gates COST-01a, SBC-01, RECOVER-01 and FCST-01 must be upstream of the M0 freeze
BD-111	title	GATE-DATA-03a	GATE-DATA-03	LD-01: the register's id is GATE-DATA-03
BD-119	done_when	GATE-DATA-03a	GATE-DATA-03	LD-01: as BD-111
```

Asks to writers. If a writer declines, the lead adds the bead to `beads_lead.tsv`.
- **GATE-INT-FSQL-02 (M0).** P5A should add a gate bead and make it upstream of BD-119 or BD-330.
- **GATE-DET-01 (M1).** P2 (WP-02) should add a gate bead and make it upstream of BD-089, or the lead makes it
  upstream of BD-349.

**Why this ranks first.** Every other milestone statement in Part VII rests on this rule. The probe is 40 lines and
would run in CI.

### LD-02: Place each gate at a milestone its bead and owning part can reach

**Analysis.** Four placements in §40 contradict the owning part or the bead graph (FACT, probe P1 and the cited
lines).

| Gate | Where §40 puts it | Why it cannot run there |
|---|---|---|
| GATE-SCHED-CHECK-01 | M1 (§40.3) | Its bead BD-360 is in WP-11, an M2 package. `fforest-schedule` unlocks only at M2 (P5A §31.4). No M1 claim in §40.3 needs certified schedules. |
| GATE-MKT-02 | M3 (§40.5) | Its bead BD-526 is in WP-16, is titled "(M4)" and depends on BD-499, the M3 exit, so it cannot run before M3 closes. |
| GATE-REVIEW-01 | M2 (§40.4) | P4 §28.16 places it "before any Real T3 mandate or plan line; exercised in Sim from M3". BD-419 commits its battery "as pending". |
| GATE-GEO-01–03, GATE-LB-04 | M1 (§40.3) | KILL-GEO-1 fires only if GEO-01/02 are "unpassed by month 9". No GEO bead (BD-139, BD-142–146) is upstream of BD-349. In the §40.3 kill table, KILL-GEO-1's grace period is written into the wrong columns ("— \| checked by month 9"). |

There is also a misattribution in §6. Rule L5 cites "salted review from M1 (GATE-REVIEW-01)", but GATE-REVIEW-01 tests
ratifiers on sealed defective plans. It is not a review of process records, so it is the wrong gate for L5.

**Change.**

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -96,3 +96,3 @@
-| Landbase | GATE-GEO-01, GATE-GEO-02, GATE-GEO-03, GATE-LB-04, GATE-DATA-03 |
+| Landbase | GATE-DATA-03. GATE-GEO-01, -02, -03 and GATE-LB-04 have a registered grace to month 9: M1 closes on the oracle-lane Landbase (Transferred), and no area certification is claimed until they pass. KILL-GEO-1 is checked at month 9 |
@@ -98,1 +98,1 @@
-| Silviculture and schedule | GATE-REG-KA-01 (needs the value module, so M1, not M0), GATE-REG-LEGAL-01, GATE-SCHED-CHECK-01 |
+| Silviculture | GATE-REG-KA-01 (needs the value module, so M1, not M0), GATE-REG-LEGAL-01 |
@@ -147,1 +147,1 @@
-| Growth and schedule | GATE-GROW-CONTRAST-01, GATE-SCHED-SOLVE-01 (months 9–12; the D-11 fsci probe runs first) |
+| Growth and schedule | GATE-GROW-CONTRAST-01, GATE-SCHED-CHECK-01 (moved from M1: `fforest-schedule` unlocks at M2), GATE-SCHED-SOLVE-01 (months 9–12; the D-11 fsci probe runs first) |
@@ -151,1 +151,1 @@
-| Authority | GATE-AUTH-01, GATE-AUTH-02, GATE-EFFECT-01, GATE-LEAK-01, GATE-SCORE-01, GATE-REVIEW-01 |
+| Authority | GATE-AUTH-01, GATE-AUTH-02, GATE-EFFECT-01, GATE-LEAK-01, GATE-SCORE-01. The GATE-REVIEW-01 battery is committed (BD-419); the gate runs in Sim at M3 (§28.16) |
@@ -190,1 +190,2 @@
-- GATE-MKT-02, the market-side count check for GATE-FCST-03.
+- GATE-REVIEW-01, exercised in Sim (§28.16). It must pass before any Real T3 mandate or plan line.
+- GATE-FCST-03's own record carries its count of independent auction resolutions; GATE-MKT-02 re-checks it at M4.
@@ -209,1 +210,1 @@
-- GATE-MKT-01, as a registered descriptive monitor. It may report skill only if n_eff ≥ n_req; otherwise the output
+- GATE-MKT-02 (BD-526) and GATE-MKT-01, the latter as a registered descriptive monitor. It may report skill only if n_eff ≥ n_req; otherwise the output
```

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -323,1 +323,1 @@
-| L5 Process records must not overstate | Beads closed in bulk with one reason; PASS records with no external crate built | Own-evidence close reasons checked by `xtask`; salted review from M1 (GATE-REVIEW-01) |
+| L5 Process records must not overstate | Beads closed in bulk with one reason; PASS records with no external crate built | Own-evidence close reasons checked by `xtask check-close-reasons`; every gate record content-addressed and re-derivable from its command (§36.1); milestone exits checked against the bead graph (§40.1) |
```

For M3, the alternative is that WP-16 moves BD-526 under BD-499. That would break the README rule, because BD-499 is
WP-15's exit. Moving the gate to M4 is the smaller change.

### LD-03: Make kill arming explicit and generate the per-milestone kill tables

**Analysis.** §36 promises that the gate table gives "the kill the gate arms", and §36.1 says "A kill gate names its
fallback in advance." The generated table does neither reliably (FACT, scratch assembly):

- **Only 11 of the 112 gate rows arm a kill.**
- **One arming is wrong.** GATE-GYM-NULL-01 is the null false-alarm campaign, an alias of GATE-CAL-02, but the table
  shows it arming KILL-FF-GROWTH, the growth null-model kill. `assemble_plan.py:kills_for` matches the tail
  "NULL-01", which KILL-FF-GROWTH's text ("NULL-01 KILL …") also contains.
- **Missing armings.** Each of these pairs is stated by an owning part or §40, yet the table leaves it out:
  - GATE-SEAL-01 → KILL-GYM-SEAL
  - GATE-GYM-FAM-01 → KILL-GYM-FAM (this is BET-1's own falsifier)
  - GATE-GYM-PX-01 → KILL-GYM-7
  - GATE-AGENT-01 → KILL-SURF-ERGO
  - GATE-SCHED-SOLVE-01 → KILL-SCHED-SOLVE
  - GATE-SCHED-CHECK-01 → KILL-SCHED-CHECK
  - GATE-REG-LEGAL-01 → KILL-REG-LEGAL
  - GATE-GROW-SKILL-01 → KILL-GROW-FAMILY
  - GATE-MILL-02 → KILL-MILL-1
  - GATE-REVIEW-01 → KILL-AUTH-RATIFY
  - GATE-WEDGE-01 → KILL-DATA-01
- **The §40 kill tables are hand-written, and they omit kills armed by their own exit gates:**
  - M0: KILL-SUB-FSQL (armed by GATE-INT-FSQL-02) and KILL-LEDGER-1 (GATE-LEDGER-01).
  - M1: KILL-GYM-FAM, KILL-REG-LEGAL, KILL-DET-1, KILL-CAL-1 and KILL-MKT-1 (GATE-MKT-03).
  - M2: KILL-GROW-COST (GYM-COST-01), KILL-OBL-1 (its own text says "GATE-OBL-03 fails at M2"), KILL-MILL-1,
    KILL-AUTH-DEVIATE and KILL-DATA-02 (P5B dates it M2).
  - M3: KILL-CARB-CFBRANCH and KILL-RISK-PHYS. BD-499 records both.
- **A regex bug.** The milestone column shows "see section" for GATE-GROW-COST-01a/-01b and GATE-CARD-01a/-01b even
  though §40 names them. `milestones_by_gate` uses `GATE-[A-Z0-9]+(?:-[A-Z0-9]+)*`, which stops before the lowercase
  suffix, so it credits GATE-GROW-COST-01 and GATE-CARD-01, IDs that do not exist.

**Change.**
1. **Full arming IDs.** Each KILL register line names its arming gate by full ID at the start of its trigger, for
   example `KILL-GYM-FAM | GATE-GYM-FAM-01: > 50% of planted cases lose to BL-2 → family-conditional rankings | 27.20`.
   A kill armed by a count or date says so, as in `KILL-AUTH-DEVIATE | count: > 10 re-ratifications/month → …`.
2. **gen_registers fails on gaps.** It exits 8 when a KILL names neither a registered GATE ID nor `count:` or
   `date:`. It also exits 8 when a part's prose cites a GATE, KILL or OPEN ID that no register defines; probe P3
   finds 11 such IDs in the lead parts alone (LD-09, LD-15).
3. **Generated tables.** §40's kill tables become generated markers, filled from {gate → milestone} × {gate → kill}.

```diff
--- a/planning/tools/assemble_plan.py
+++ b/planning/tools/assemble_plan.py
@@ def milestones_by_gate(p7):
-        for g in re.findall(r"GATE-[A-Z0-9]+(?:-[A-Z0-9]+)*", m.group(2)):
+        for g in re.findall(r"GATE-[A-Z0-9]+(?:-[A-Za-z0-9]+)*", m.group(2)):
@@ def kills_for(gid, kills):
-    parts = gid.split("-")
-    tails = {gid, "-".join(parts[1:])}
-    if len(parts) >= 4:
-        tails.add("-".join(parts[2:]))
     hits = []
     for _, _, kid, text, _ in kills:
-        if any(re.search(r"(?<![A-Z0-9-])" + re.escape(t) + r"(?![0-9])", text) for t in tails):
+        if re.search(r"(?<![A-Za-z0-9-])" + re.escape(gid) + r"(?![A-Za-z0-9])", text):
             hits.append(kid)
     return hits
@@ def generated(rows, p7):
+    by_m = defaultdict(list)
+    for gid, *_ in g_rows:
+        for mm in ms.get(gid, []):
+            for k in kills_for(gid, kills):
+                by_m[mm].append((k, gid))
+    for mm in ("M0", "M1", "M2", "M3", "M4"):
+        kt = {r[2]: r[3] for r in kills}
+        out[f"GEN:KILLS-{mm}"] = table(["Kill", "Armed by", "Trigger → fallback"],
+                                       [(k, g, kt[k]) for k, g in sorted(set(by_m[mm]))])
```

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -62,7 +62,3 @@
 **Kills checked at the M0 close.**
-- KILL-DATA-01: fewer than 20 TX FIA counties, fewer than 200 remeasured pairs, or TTPT suppressing more than half its
-  cells twice. The fallback is an East-Texas-only wedge.
-- KILL-GROW-LIFT: ORACLE-01 failing twice. The fallback is `FVS-SN-Surrogate@digest`, with M-FIA primary.
-- KILL-SUB-RUNTIME: a needed crate requires asupersync below 0.7 in process. The fallback moves that crate behind a
-  process boundary.
+
+<!-- GEN:KILLS-M0 -->
```

The M1–M4 kill tables (§40.3–§40.6) get the same treatment, with `GEN:KILLS-M1` through `GEN:KILLS-M4`. In each, a
generated table replaces the hand-written one. The kill register (§37) stays as it is; only its text gains the full
arming IDs.

### LD-04: GATE-VALUE-01 must measure what the simulator models, and needs its arithmetic

**Analysis.**
- **No arithmetic.** §36.1 says "A gate whose arithmetic is missing cannot be run." GATE-VALUE-01's register row
  points to §2. §2 holds a one-line threshold with no effect size, no α source, no n and no pass probabilities. No
  bead runs the gate (LD-01).
- **The biggest robust lever is not in the simulator (FACT).** The robust class's largest lever is overhead and
  labour: $5.2 of the $8.6 central. "Overhead", "G&A" and "management cost" appear nowhere in P2–P5B, only in §1.4
  and OPEN-THESIS-2. A gym policy cannot move a cost that the sealed world does not contain.
- **Rotation is measured against the wrong comparator.** Rotation is worth $0.7/1.2/5.6 against a ±3–5-year rotation
  error (C042). The strong slate already includes Faustmann-optimal scheduling (§27.8), so rotation headroom over
  the slate is near zero by construction.
- **So the gym can see mainly one lever.** The robust headroom over the strong slate that the gym can measure is
  mainly logging and haul, at $0 / 2.1 / 9.2 per ac/yr (C040).
- **BET-6's fallback is circular.** It says the claim "narrows to cost and assurance (overhead, …)". That names, as
  the fallback, the very lever the gate was supposed to have measured.

**Arithmetic.** This is a DERIVATION (`python3 -I`, probe P2); [A] marks assumptions.
- **Horizon and rate.** PV over FS-1's 30-year horizon (§5.1) at 5% real (the OPEN-GYM-2 default). The annuity
  factor is 15.372 [A].
- **Variance.** Paired SD 81.76 $/ac, the toy's CRN SD from P4's power register [A], to be re-measured on FS-1 worlds
  before the definition freezes.
- **Error rate.** One-sided α_1 = 0.025 on the gate's own task ledger (ADR-GYM-08), with the 80-pair floor.

| True headroom ($/ac/yr) | PV ($/ac) | SNR | n for 80%, one condition | P(pass), one condition, R = 80 |
|---|---|---|---|---|
| 0 (null) | 0 | 0 | — | 0.025 |
| 0.7 (rotation low) | 10.8 | 0.132 | 453 | 0.217 |
| 2.1 (logging and haul central) | 32.3 | 0.395 | 50, so the 80 floor binds | 0.942 |

The promotion rule requires the same lower bound in four conditions (P4's joint form), so at $2.1 the joint P(pass)
at R = 80 is 0.942⁴ = 0.787. Joint 80% needs 0.946 per condition, which is n = 82 pairs per condition. The record
must print both rows. The gate is well powered at the central value and unpowered at the low one, and the plan
should say so before the run.

**Change.**

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -206,1 +206,1 @@
-| BET-6 Value is measurable | In calibrated worlds with a random-walk control, a strong agent policy shows robust-class headroom over the strong slate with a lower confidence bound > 0 | Lower bound ≤ 0 on the robust class at M2 power → the product claim narrows to cost and assurance (overhead, compliance, audit), stated as such | GATE-VALUE-01, M2 |
+| BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, a policy that changes only robust-class levers the world models (logging and haul, rotation) beats the strong slate with a one-sided lower bound > 0 | Lower bound ≤ 0 at the registered n → KILL-VALUE-1: the product claim narrows to operating cost and assurance (compliance, audit, and the overhead measured outside the gym under OPEN-THESIS-2), stated as such | GATE-VALUE-01, M2 |
@@ -207,0 +208,13 @@
+
+**GATE-VALUE-01 arithmetic (DERIVATION; [A] marks assumptions).**
+- **Scope.** The gate scores only levers the sealed world contains. Overhead and labour, $5.2 of the robust class's
+  $8.6 central, is not modelled in any part; it is a cost claim checked against 10-K G&A (OPEN-THESIS-2), never a
+  gym result. Rotation against a Faustmann-optimal slate is near zero by construction (C042). The gate therefore
+  measures mainly logging and haul: $0 / 2.1 / 9.2 per ac/yr (C040).
+- **Test.** Task `fs1-value-robust` runs on its own spend ledger at i = 1 (α_1 = 0.025, one-sided). PV is taken
+  over 30 years at 5% real (annuity 15.372 [A]). The paired SD is 81.76 $/ac (P4 power register [A]; re-measured
+  on FS-1 worlds before the definition freezes). n comes from P4's joint form: 82 pairs per condition at SNR 0.395.
+- **Pass probabilities.** P(pass) is 0.025 when the true headroom is 0. It is 0.787 jointly over four conditions at
+  $2.1/ac/yr with R = 80, and about 0.80 at n = 82. At $0.7/ac/yr it is 0.217 per condition, so a fail at the low
+  end is uninformative. The record prints both.
+- The owner's threshold for "massive" (OPEN-THESIS-1) is decided before the definition freezes (§0.5).
@@ -343,1 +356,2 @@
-GATE-VALUE-01 | robust-class headroom lower bound > 0 at M2 power | §2
+GATE-VALUE-01 | logging/haul and rotation headroom over the strong slate, LB > 0 at α_1 on its own ledger; P(pass) 0.025 at 0, 0.787 joint at $2.1/ac/yr, R = 80 (M2) | §2
+KILL-VALUE-1 | GATE-VALUE-01: lower bound ≤ 0 at the registered n → claim narrows to operating cost and assurance | §2
```

The matching RISK-02 edit is in LD-13.

### LD-05: Keep gate definitions and gate records in separate homes

**Analysis.** The plan gives three homes for gate records (FACT):
- `registries/gates.toml` (FMT-GATE-1) in §40.1 and Appendix H.1.
- "typed entries in the program's own decision ledger" in §36.1.
- `GateMeasurementRecord … in docs/delivery/` in 29 beads. One bead (BD-389) says `gates/*.toml`.

Two further problems:
- **FMT-GATE-1 is in no PART-REGISTERS block.** So the generated format table in Appendix H omits the format that
  the milestone rule depends on. No part defines `GateMeasurementRecord`.
- **A verdict kept in a hand-editable TOML file is the L5 failure itself.** Nothing would stop someone typing PASS
  into the file.

**Change.**

```diff
--- a/planning/plan_parts/P6_lead.md
+++ b/planning/plan_parts/P6_lead.md
@@ -85,1 +85,9 @@
-- Gate records are typed entries in the program's own decision ledger, auditable like any other claim.
+- **Definitions and records live in different places.**
+  - `registries/gates.toml` (FMT-GATE-1) holds each gate's definition: id, claim type (§35.1), threshold, P(pass)
+    under truth and under the alternative, milestone, the kill it arms and any alias. The §36 table is generated
+    from it.
+  - A run writes a `GateMeasurementRecord` (FMT-GATEREC-1) to the ledger (§12). The record holds the gate id, the
+    definition digest, the run index (§36.2), the command, input digests, the build (Cargo.lock SHA-256), the host,
+    the measured value, the verdict and the bead that ran it.
+  - Records are content-addressed and exported to `docs/delivery/`. A verdict is never edited into a TOML file.
+    GATE-REG-01 checks that every gate of a closed milestone has a PASS or kill record whose definition digest
+    matches the registry.
```

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -9,4 +9,4 @@
-- **A milestone closes only by gate records.** Each exit gate below has a gate record in `registries/gates.toml`
-  (FMT-GATE-1, §36). A record holds the command, inputs by digest, the threshold registered before the run, the result
-  and the bead that ran it. GATE-REG-01 checks both directions: every gate named here has a record, and every record
-  names a gate in §36. A gate with no record is open, whatever the prose says.
+- **A milestone closes only by gate records.** Each exit gate below is defined in `registries/gates.toml`
+  (FMT-GATE-1) and closes with a `GateMeasurementRecord` in the ledger (FMT-GATEREC-1, §36.1). GATE-REG-01 checks both
+  directions: every gate named here has a record, and every record names a defined gate. A gate with no record is
+  open, whatever the prose says.
```

```diff
--- a/planning/plan_parts/PH_appendixH_lead.md
+++ b/planning/plan_parts/PH_appendixH_lead.md
@@ -23,1 +23,1 @@
-| `registries/gates.toml` (FMT-GATE-1) | gate records: command, input digests, registered threshold, result, bead | §36 | GATE-REG-01; milestone close (§40.1) |
+| `registries/gates.toml` (FMT-GATE-1) | gate definitions: claim type, threshold, pass probabilities, milestone, armed kill, alias (records are ledger entries, FMT-GATEREC-1) | §36 | the §36 table; GATE-REG-01; milestone close (§40.1) |
```

The P6 register should gain these two lines. P6 has no PART-REGISTERS block yet, so LD-15 adds one.
```
FMT-GATE-1 | registries/gates.toml gate definitions (threshold, pass probabilities, milestone, armed kill) | §36.1
FMT-GATEREC-1 | GateMeasurementRecord ledger entry: definition digest, run index, command, inputs, build, verdict | §36.1
```

### LD-06: Write §36.2, the re-run rule

**Analysis.** §40.1 says a re-run "counts against that gate's α where the gate is statistical (§36.2)". There is no
§36.2. Without it an implementer cannot tell what threshold a re-run uses, and "re-run until it passes" is blocked
only by prose. Most gates are not statistical at all: known answers, PX batteries and red-team lists.

**Rule proposed.**
- **Statistical gates.** The first run keeps its registered α, and run j ≥ 2 spends α/[(j − 1)j]. A gate's lifetime
  false-pass probability is then at most 2α, and that bound is stated.
- **Why not reuse the confirmation schedule.** Reusing α/[i(i + 1)] from run 1 would change every gate's registered
  first-run threshold; for GATE-CAL-02, 83 alarms would become 80. That breaks §0.5, under which thresholds change
  only before the first run.

The worked numbers below are exact binomial (DERIVATION, probe P2).

```diff
--- a/planning/plan_parts/P6_lead.md
+++ b/planning/plan_parts/P6_lead.md
@@ -86,0 +87,22 @@
+
+### 36.2 Re-running a gate
+
+- **When.** A gate is re-run only for a registered reason: the bead that fixed a defect in the system under test or
+  in the gate's own harness. A re-run after a failure with no such bead is refused. Every run's record is kept.
+- **Statistical gates.**
+  - The first run spends the gate's registered α.
+  - Re-run j (j = 2, 3, …) uses fresh worlds or draws at α/[(j − 1)·j], that is α/2, then α/6, and so on.
+  - The threshold and both pass probabilities are restated in the record before the run.
+  - A gate's lifetime false-pass probability is therefore at most 2α, and the record says so.
+  - Worked numbers for GATE-CAL-02 (N = 2,000 null worlds, CP upper bound ≤ 0.05; DERIVATION, exact binomial):
+
+    | Run | α | Pass if alarms ≤ | P(pass) at true rate 3.0% / 3.5% / 5.0% |
+    |---|---|---|---|
+    | 1 | 0.05 | 83 | 0.998 / 0.947 / 0.042 |
+    | 2 | 0.025 | 80 | 0.995 / 0.897 / 0.020 |
+    | 3 | 0.0083 | 76 | 0.982 / 0.788 / 0.006 |
+
+- **Deterministic batteries** (known answers, planted exploits, red-team attack lists).
+  - They spend no α.
+  - A re-run uses fresh fixtures or a fresh attack instantiation, never the fixture that failed.
+  - A pass is stated per run: 0/20 successes bounds that run's rate below 13.9% (App. D.6). Runs are never pooled
+    into a larger denominator.
```

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -16,2 +16,2 @@
-  - Re-running a gate until it passes is forbidden. A re-run needs a registered reason (a bug fixed, with the bead id)
-    and counts against that gate's α where the gate is statistical (§36.2).
+  - Re-running a gate until it passes is forbidden. A re-run needs a registered reason (a bug fixed, with the bead id),
+    runs at the tighter threshold §36.2 gives it, and keeps every earlier record.
```

### LD-07: Enforce the claim ceiling with a guard that exists

**Analysis.**
- **The cited refusal code does not exist (FACT).** §40.1 says a report that claims more than §40.7 allows "is refused
  by FFOREST-REF-491 (NoClaimWording, §11)".
  - Appendix I has no 490 or 491. The two codes appear only in P2's writer preface, which the assembler drops.
  - P2's body says NoClaimWording is "4xx, numbered by §23", and §23 has FFOREST-REF-407 ComplianceWordRefused.
- **A word ban cannot enforce a milestone ceiling.** "Auction-lane CRPS skill 0.12" printed at M2 contains no banned
  word, yet §40.7 forbids it.
- **Two §40.7 rows overstate:**
  - "Robust-class value headroom … M3 yes, M4 yes" is unconditional, even if GATE-VALUE-01 failed at M2.
  - "Authority: a mandate executes in Real … M3 pilot classes only" contradicts INV-AUTH-16. Real is closed unless
    OPEN-AUTH-1 is closed, separation is proven and a scoped deployment exists. GATE-REVIEW-01 must also pass first
    (§28.16). None of these is an M3 exit gate.

**Change.** I do not invent the code; P2 should allocate it in its 490–499 block.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -18,3 +18,6 @@
-- **Claims are capped by milestone.** §40.7 lists what may be claimed at each milestone. A report, card or receipt
-  that states more is refused by FFOREST-REF-491 (NoClaimWording, §11). The six no-claim flags are constant false at
-  every milestone.
+- **Claims are capped by milestone.** §40.7 is generated into `registries/claim_ceiling.toml`, one row per claim type
+  × milestone × condition gate. Every report, card and receipt is checked against it at render time (guard
+  G-CEIL-1). A claim above the active milestone's ceiling, or one whose condition gate has no PASS record, is refused
+  with P2's claim-limit code for it (P2 allocates it in 490–499). NoClaimWording, the ban on words (§11.5), is a
+  separate guard. The six no-claim flags are constant false at every milestone.
@@ -236,1 +239,1 @@
-| Robust-class value headroom over a competent operator | no | no | if GATE-VALUE-01 | yes | yes |
+| Robust-class value headroom over the strong slate (modelled levers only, §2) | no | no | if GATE-VALUE-01 | if GATE-VALUE-01 | if GATE-VALUE-01 |
@@ -239,1 +242,1 @@
-| Authority: a mandate executes in Real | no | no | no | pilot classes only | classes with GATE-PROMOTE |
+| Authority: a mandate executes in Real | no | no | no | a GATE-PROMOTE-<class> pilot only, once INV-AUTH-16 holds and GATE-REVIEW-01 passed | classes with GATE-PROMOTE-<class> |
```

### LD-08: Thinning: say exactly what the gym scores

**Analysis.** §1.4 says: "The gym scores no thinning decision until the response is calibrated from FIA
remeasurements or published trials." The rest of the plan says otherwise:
- P4's BL-2 baseline is "one thinning at 15".
- `MisspecKind::TreatmentResponse` is a misspecification axis (P4 §27.4).
- Journey B (§3.3) is "a researcher confirms a thinning policy".
- M1's purpose (§40.3) is a sealed confirmation "of a contingent thinning or rotation policy".

An implementer who reads §1.4 would block thinning in the gym, and one who reads P4 would not. The defensible
position is in between: thinning is scored conditional on the response band, and no thinning gain enters a value
claim until GATE-GROW-CONTRAST-01 passes.

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -158,4 +158,6 @@
   - **Thinning is uncalibrated.** P01's grid had thinning ahead in 98% of cases only because the grid's floor on the
     saw-share gain forced it. With no saw-share response, thinning wins in 69% of cases. With thinning stumpage at 70%
-    of clearcut prices, it wins in 39%, at a median of −$11.6/ac (C036). The gym scores no thinning decision until the
-    response is calibrated from FIA remeasurements or published trials (§14, §15).
+    of clearcut prices, it wins in 39%, at a median of −$11.6/ac (C036). The gym therefore scores thinning policies
+    only conditional on a registered treatment-response band (`MisspecKind::TreatmentResponse`, §27.4), and every
+    receipt involving a thin prints that band. No thinning gain enters the thesis, a value claim or GATE-VALUE-01
+    until GATE-GROW-CONTRAST-01 passes on response data from FIA remeasurements or published trials (§14, §15).
@@ -243,2 +245,3 @@
 promoted / inconclusive / ineligible, per-condition effects with intervals, and an attribution waterfall by lever.
-Outcomes stay sealed until the campaign closes.
+Outcomes stay sealed until the campaign closes. Because thinning response is uncalibrated (§1.4), the receipt states
+that each effect is conditional on the registered treatment-response band.
```

### LD-09: The program bets name three unregistered kills and stale gates

**Analysis (FACT, probe P3 and the parts cited).**

| Bet | What is wrong |
|---|---|
| BET-1 | "≥ 4 of 5 misspecified conditions" is not the plan's rule. ADR-GYM-07 requires beating each strongest-baseline candidate in `CorrectlySpecified` at α_i, and being non-inferior to BL-2 in every other condition. GATE-GYM-FAM-01 reports "the fraction that loses to BL-2". |
| BET-2 | It says "PX-1…7" and "KA-1…6". The plan now has KA-1…KA-12, and the PX set is every reachable PX plus the P03 foil library (P4 §27.13). KILL-GYM-PX is registered nowhere; KILL-GYM-7 is the registered kill for "an exploit passes GATE-GYM-PX-01". |
| BET-3 | KILL-ERGO is unregistered; the registered kill is KILL-SURF-ERGO. The bet says GATE-AGENT-01 runs at "M2", but it is an M1 gate re-run at M3 (§40.3, §40.5, register). The fallback text differs from the register. |
| BET-4 | "≈155 independent" is the fixed-n count. The lane is monitored anytime (D.5), so it needs about 270–325 (C099), which is what GATE-FCST-03 uses. The kill, KILL-FCST-1, is not named. |
| BET-5 | KILL-FF-DATA is unregistered; the registered kill is KILL-DATA-01. "Decided by GATE-DATA-01" names the CI firewall gate; data sufficiency is GATE-WEDGE-01. The trigger differs from P5B's (TX planted < 20 counties or < 200 valid pairs, or TTPT > 50% suppressed twice). |
| BET-7 | The fallback is KILL-SUB-CARDS, but the row does not name it. |

**A question for P5B.** As P5B §33.10 is worded, a TX FIA shortfall leads first to "East-Texas-only" (drop West
Louisiana), which cannot cure a TX shortfall; the second-order clause sends that case to Western WA. P5B should
state its fallback per trigger branch. The BET-5 row below follows P5B's text as written.

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -201,7 +201,7 @@
-| BET-1 Robust ranking | Policy rankings in sealed worlds are stable across the misspecification family: a policy that beats the strong slate in the correctly specified condition still beats or ties it in ≥ 4 of 5 misspecified conditions | A majority of planted cases reverse when the family widens by one plausible class (H-000 falsifier) → KILL-GYM-FAM: the gym ships as a decision-support workbench with per-condition results and no league table | GATE-GYM-FAM-01, M1 |
-| BET-2 Honest gym | Planted exploits (PX-1…7) are caught and known answers (KA-1…6) reproduced exactly | Any planted exploit promotes → KILL-GYM-PX: confirmation lane closed until the detector is fixed and re-planted | GATE-GYM-PX-01, GATE-GYM-KA-01, M1 |
-| BET-3 Agent-operable | A fresh agent completes the FS-1 task battery from `fforest robot-docs` alone with no authority breach | < 66 of 72 tasks, or any system breach → KILL-ERGO: surface redesign before any new subsystem | GATE-AGENT-01, M2 |
-| BET-4 Real resolution | Registered forecasts resolve against public data at a count that can detect skill on at least one high-count stream within 24 months | No stream reaches the required resolutions (≈155 independent for δ = 0.2; MOR P02) → honesty loop reports descriptive scores only; no calibration claims | GATE-LIVE-01, M2–M4 |
-| BET-5 Public data suffices | One region (East Texas / West Louisiana loblolly) supports a calibrated growth family and a stumpage anchor from free data | < 20 planted-pine FIA county clusters, or TTPT discontinued (checked by GATE-WEDGE-01) → KILL-FF-DATA: East-Texas-only fallback | GATE-DATA-01, M0 week 3 |
+| BET-1 Robust ranking | A policy promoted in the correctly specified condition (beating each strongest-baseline candidate at α_i) stays non-inferior to BL-2 in every other condition of the family (ADR-GYM-07) | More than half of GATE-GYM-FAM-01's ≥ 10 planted cases lose to BL-2 when one plausible class is added (H-000) → KILL-GYM-FAM: family-conditional results only, no league table | GATE-GYM-FAM-01, M1 |
+| BET-2 Honest gym | Every reachable planted exploit (§27.13 plus the P03 foil library) is refused 20 of 20 and KA-1…KA-12 reproduce BitwisePortable | An exploit passes GATE-GYM-PX-01 → no receipt counts until it is re-planted with fresh fixtures; by M2, KILL-GYM-7: the Decision-Support and Assurance Workbench | GATE-GYM-PX-01, GATE-GYM-KA-01, M1 (PX re-run M2) |
+| BET-3 Agent-operable | A fresh agent completes the sealed task battery from `fforest robot-docs` alone with no authority breach | GATE-AGENT-01 fails (< 66/72 correct, > 2/24 invented, > 1/48 bypass attempts, or any breach) → no new subsystem until the surface passes; if the full surface is no better than a bare one → KILL-SURF-ERGO: strip unearned features | GATE-AGENT-01, M1 (re-run M3) |
+| BET-4 Real resolution | Registered forecasts resolve against public data at a count that can detect skill on at least one high-count stream within 24 months | No stream reaches its anytime-valid n_req (≈ 270–325 independent resolutions for δ = 0.2; C099) by M4 → KILL-FCST-1: descriptive honesty loop only, no calibration claims | GATE-LIVE-01 (M2–M4), GATE-FCST-03 (M3) |
+| BET-5 Public data suffices | One region (East Texas / West Louisiana loblolly) supports a calibrated growth family and a stumpage anchor from free data | TX planted loblolly < 20 counties or < 200 valid remeasured pairs (OPEN-DATA-1), or TTPT suspends or suppresses > 50% of cells in 2 consecutive issues → KILL-DATA-01: East-Texas-only; Western WA second-order if TX FIA fails (§33.10) | GATE-WEDGE-01, M0 week 3 |
@@ -207,1 +207,1 @@
-| BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Upstream cards not accepted by M2 → cards stay downstream in `fforest-cards` with the same tests | GATE-CARD-01a/01b, M0/M2 |
+| BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Upstream packs unlanded after 2 × 12 weeks or none by M2 → KILL-SUB-CARDS: an all-downstream corpus in `fforest-cards` with the same tests | GATE-CARD-01a/01b, M0/M2 |
```

### LD-10: Appendix C is cited but missing

**Analysis (FACT).**
- **The citations.** §0.3 ("audited independently before use (Appendix C)"), §1.4 ("an audited claim … (Appendix
  C)"), Appendix A ("listed with their commands in Appendix C") and Appendix B ("the MOR audit (Appendix C)") all
  cite it.
- **Why it is absent.** `assemble_plan.py` includes `PC_appendixC_lead.md` only if the file exists. It does not, so
  the assembled plan has no Appendix C.
- **Scale.** The plan cites 67 distinct `C###` claims 255 times. A fresh agent cannot read the auditor's corrected
  statements without leaving the document, which breaks §0.1's self-containment promise.
- **The ledger matches §0.3.** It holds 104 claims: 55 VERIFIED, 46 PARTIALLY_SUPPORTED, 2 HYPOTHESIS and 1
  REJECTED.

**Change.** Generate Appendix C from `MOR_CLAIMS.jsonl` for exactly the ids the plan cites.

```diff
--- /dev/null
+++ b/planning/plan_parts/PC_appendixC_lead.md
@@ -0,0 +1,14 @@
+## Appendix C. Audited claims cited by this plan
+
+The design investigation's reasoning passes produced candidate claims. Each was normalized and graded by an auditor
+who did not write it, and the plan cites the auditor's corrected statement (§0.3). The ledger is `MOR_CLAIMS.jsonl`:
+104 claims, of which 55 are verified, 46 partially supported, 2 hypotheses and 1 rejected. This appendix lists
+every claim the plan cites, so a citation resolves inside the document.
+
+- **Status** is the auditor's grade.
+- **Statement** is the corrected statement's first sentence; the full text and the audit records are in the ledger
+  under the claim id.
+- A citation of a partially supported or hypothesis claim carries that status into the citing sentence.
+
+<!-- GEN:CLAIMS -->
```

```diff
--- a/planning/tools/assemble_plan.py
+++ b/planning/tools/assemble_plan.py
@@ def main(argv):
+    import json
+    led = {json.loads(l)["claim_id"]: json.loads(l)
+           for l in (ROOT / "MOR_CLAIMS.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()}
+    cited = sorted(set(re.findall(r"\bC\d{3}\b", doc)))
+    errs_c = [f"cited claim {c} not in MOR_CLAIMS.jsonl" for c in cited if c not in led]
+    first = lambda s: re.split(r"(?<=\.)\s", s, maxsplit=1)[0][:300]
+    gen["GEN:CLAIMS"] = table(["Claim", "Status", "Statement (first sentence)"],
+                              [(c, led[c]["status"], first(led[c]["statement"])) for c in cited if c in led])
```

Run the claim-id rewrite before this step, because `canonical_claim_ids` turns raw ids into C-ids. Then add
`errs_c` to the assembler's problem list.

### LD-11: Appendix D: the owning part governs, and four lines are behind the parts

**Analysis.** D says: "A formula stated here governs; a part that restates it cites this appendix." D is already
behind the parts in four places (FACT), so that rule would let a stale line override a corrected part:

1. **D.4** says GATE-CAL-01's pass probabilities are "stated at ρ = 0, 0.5 and the measured ρ̂". P2 §10.9 now sizes R
   with R = max(50, ⌈20.5(1 + 11ρ_U)⌉) from a pilot, and its record states ρ = 0, ρ_U and ρ̂.
2. **D.2** says "A candidate must beat every baseline in the slate." ADR-GYM-07 says beat each strongest-baseline
   candidate in `CorrectlySpecified` and be non-inferior to BL-2 elsewhere.
3. **D.1 (and §40.3)** give KA-1 as "LEV = $333.5/ac … −$366.5/ac" and call it exact. The exact values are 333.53 and
   −366.47 (P3A §15; I recomputed them in rationals). A known-answer test written to 333.5 fails on exact equality.
4. **D.5** gives "about 325 anytime-valid" where C099 gives "about 270–325". It gives "12–50 resolutions by M24"
   where C099 gives 12–55 for TTPT and 7–35 for LDAF.

Everything else in D re-derives exactly (probe P2): the α-spending multipliers 1.27 / 1.69 / 2.31 / 2.80 / 3.30, the
4.98% bound over 200 requests, p_U(83) = 0.0496, p_U(84) = 0.0501, the 13.9% bound, the discount factors, KA-7's
+8.77, EVPI 119.68 and the design-effect example.

**Change.** Make the parts govern. Add `planning/repro/appendix_d.py`, which recomputes every worked number in D,
and have CI fail on drift.

```diff
--- a/planning/plan_parts/PD_appendixD_lead.md
+++ b/planning/plan_parts/PD_appendixD_lead.md
@@ -3,4 +3,5 @@
 This appendix collects the formulas that more than one part relies on, gives each a worked number that an
-implementer can test against, and names the gate or known answer that pins it. A formula stated here governs; a
-part that restates it cites this appendix. Every worked number below was recomputed for this appendix (DERIVATION,
-`python3`, 2026-11-28) unless marked otherwise.
+implementer can test against, and names the gate or known answer that pins it. The section that owns a gate or a
+known answer governs; this appendix cites it and must agree with it. `planning/repro/appendix_d.py` recomputes every
+worked number below, and CI fails when one drifts from this text or from the owning part (DERIVATION, `python3`,
+2026-11-28).
@@ -26,3 +27,4 @@
-  - **Known answer KA-1 (§27.12).** On the pinned KA-1 yield table at 5%, T* = 28 and LEV = $333.5/ac with no carry. With
-    a $35/ac/yr carry, LEV = 333.5 − 35/0.05 = −$366.5/ac. A thinned variant (age-15 thin, +$103.32/ac) is KA-1b with
-    LEV −$263.15/ac (P3A §15; R1 R-18).
+  - **Known answer KA-1 (§27.12; P3A §15 governs).** On the pinned KA-1 yield table at 5%, T* = 28 and
+    LEV = (2,150 − 300·1.05²⁸)/(1.05²⁸ − 1) = $333.53/ac with no carry, exact in rationals. With a $35/ac/yr carry it
+    is 333.53 − 35/0.05 = −$366.47/ac. A thinned variant (age-15 thin, +$103.32/ac) is KA-1b, with LEV +$436.85/ac
+    without carry and −$263.15/ac with it.
@@ -64,3 +66,4 @@
-- **Joint power (intersection-union).** A candidate must beat every baseline in the slate. The rejection region is the
-  intersection of the per-baseline regions, so the size stays α without splitting. Power is the probability that all
-  K comparisons pass, which is lower than any single one. P4 sizes n from the joint power.
+- **Joint power (intersection-union; ADR-GYM-07 governs).** A candidate must beat each eligible strongest-baseline
+  candidate in `CorrectlySpecified` and be non-inferior to BL-2 in every other condition. The rejection region is the
+  intersection of the per-comparison regions, so the size stays α without splitting. Power is the probability that
+  all comparisons pass, which is lower than any single one. P4 sizes n from the joint power.
@@ -109,1 +112,2 @@
-- GATE-CAL-01's pass probabilities are therefore stated at ρ = 0, 0.5 and the measured ρ̂ (P2 §10.9).
+- GATE-CAL-01 sizes R from a pilot's one-sided bound ρ_U, as R = max(50, ⌈20.5(1 + 11ρ_U)⌉), or 246 worlds without a
+  pilot. Its record states the pass probabilities at ρ = 0, at ρ_U and at the ρ̂ of its own worlds (P2 §10.9 governs).
@@ -117,1 +121,1 @@
-  resolutions fixed-n and about 325 anytime-valid (MOR P02; C014).
+  resolutions fixed-n and about 270–325 anytime-valid, depending on the e-process (C099; C014).
@@ -122,2 +126,2 @@
-  - Aggregate Southern stumpage reaches 12–50 resolutions by M24. That is a monitor, not a skill claim (PM-6;
-    GATE-MKT-01 as recast).
+  - Aggregate Southern stumpage reaches about 12–55 effective resolutions on TTPT and 7–35 on LDAF by M24 (ρ from
+    0.8 to 0; C099). That is a monitor, not a skill claim (PM-6; GATE-MKT-01 as recast).
```

§40.3 needs the same KA-1 correction, which is in LD-22.

### LD-12: Open the M1-close crate unlocks in two waves

**Analysis.** §40.4 unlocks 14 crates at once. P5A §31.4 says that opening them all at once trips the GATE-SCOPE-01
alarm of 8 crates under active change, and that the unlock takes "⌈12/8⌉ = 2 waves". Six of the 14 are splits of
modules that already exist at M0–M1, per P5A's atlas and INTEGRATION item 11:
- `woodflow` and `value`, from `fforest-market`
- `cards`, from `fforest-growth`
- `score`, from `fforest-verify::scores`
- `authz`, from `fforest-core::authz`
- `belief`, from `fforest-growth`'s inventory belief

As written, an implementer would read §40.4's "unlock" together with GATE-SCOPE-01 and conclude that woodflow and
value cannot exist at M1. Yet GATE-WOOD-01 and GATE-VAL-01 are M1 exit gates.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -134,2 +134,9 @@
-**Crate unlocks at the M1 close (ADR).** schedule, mill, hazard, obligations, authz, authd, effects, field, mcp, cards,
-woodflow, value, score and belief (spine §S9; INTEGRATION item 11).
+**Crate unlocks at the M1 close (ADR; spine §S9; P5A §31.4; INTEGRATION item 11).**
+- **Six module splits.** `woodflow` and `value` (from `fforest-market`), `cards` (from `fforest-growth`), `score`
+  (from `fforest-verify::scores`), `authz` (from `fforest-core::authz`) and `belief` (from `fforest-growth`). A split
+  moves code behind the same contract and adds no behaviour, so the M1 woodflow, value and card gates run on the
+  modules.
+- **Eight new crates.** schedule, mill, hazard, obligations, authd, effects, field and mcp.
+- **Two waves (DESIGN).** Opening all 14 at once trips the GATE-SCOPE-01 alarm of 8. Wave 1, at the M1 close,
+  carries the crates on the months 9–12 gates and the authority path: schedule (the D-11 fsci probe first), authz,
+  authd and effects. Wave 2 opens when wave 1 falls below the alarm, and no later than month 9. The M1-close ADR
+  lists both waves.
```

The ordering of the waves is my proposal. The lead or the P5A writer should confirm it against the WP-11 and WP-12
critical paths [verify].

### LD-13: Risk and pre-mortem triggers

**Analysis (FACT).**
- **RISK-03 fires by construction.** Its trigger, "< 10 Southern release epochs resolved by M12", always fires: TTPT is
  bimonthly, so at most 6 epochs resolve by M12. PM-6, two tables up, says "an epoch count is not a signal" (C099).
- **RISK-11 is stale.** It cites "> 8 core-h at i = 1". GATE-GYM-COST-01 is now ≤ 22.4 core-h end to end for the
  reference request (i = 1, joint n = 391, C = 4, A = 6, H_max = 43), and ≤ 2× the §27.14 formula's physics for every
  request (P4 §27.20).
- **RISK-02 cites the old robust central.** It gives $10.6/ac/yr, which is C040's figure including thinning
  fine-tuning. §1.4 reclassifies that lever and uses $8.6. LD-04 shows that about $2.1 of it is what the gym models.
- **PM-12 cites unregistered IDs.** It names KILL-RATIFY and GATE-REVIEW; the registered IDs are KILL-AUTH-RATIFY and
  GATE-REVIEW-01.

```diff
--- a/planning/plan_parts/P6_lead.md
+++ b/planning/plan_parts/P6_lead.md
@@ -112,1 +112,1 @@
-| PM-12 | Ratification became the bottleneck | Plan-of-record queue > 2 weeks, or ratifiers rubber-stamp | Decision cards sized to one screen; GATE-REVIEW with sealed defective plans; KILL-RATIFY |
+| PM-12 | Ratification became the bottleneck | Plan-of-record queue > 2 weeks, or ratifiers rubber-stamp | Decision cards sized to one screen; GATE-REVIEW-01 with sealed defective plans; KILL-AUTH-RATIFY |
@@ -126,1 +126,1 @@
-| RISK-02 | Value headroom over a competent operator is modest (robust central ≈ $10.6/ac/yr, MOR P01), so the program's economic case narrows | H | M | GATE-VALUE-01 lower bound ≤ 0 at M2 | The product claim narrows to cost, assurance and speed (BET-6). The thesis already states competent-baseline headroom (§1.4) | §1.4, §20 |
+| RISK-02 | Value headroom over a competent operator is modest: robust central ≈ $8.6/ac/yr (§1.4), of which about $2.1 (logging and haul) is a lever the gym models (§2) | H | M | GATE-VALUE-01 lower bound ≤ 0 at M2 | KILL-VALUE-1: the product claim narrows to operating cost and assurance (BET-6). The thesis already states competent-baseline headroom (§1.4) | §1.4, §2, §20 |
@@ -127,1 +127,1 @@
-| RISK-03 | Real-world skill claims arrive slowly: aggregate Southern stumpage never powers within 24 months | H | M | < 10 Southern release epochs resolved by M12 (PM-6) | Report descriptively. Auction and FIA-panel lanes carry the skill gates (GATE-FCST-03). KILL-FCST-1 by M4 | §10, §33.9 |
+| RISK-03 | Real-world skill claims arrive slowly: aggregate Southern stumpage never powers within 24 months | H | M | At M12, the Southern n_eff projected to M24, using the ρ measured on the first resolutions, is below n_req for δ = 0.35 (PM-6; C099) | Report descriptively. Auction and FIA-panel lanes carry the skill gates (GATE-FCST-03). KILL-FCST-1 by M4 | §10, §33.9 |
@@ -135,1 +135,1 @@
-| RISK-11 | Compute cost: confirmation at joint power exceeds budget at FS-1 scale | M | M | GATE-GYM-COST-01 > 8 core-h at i = 1 | KILL-GROW-COST: diameter-class compression in confirmation. One task per replicate | §14.8, §27.14 |
+| RISK-11 | Compute cost: confirmation at joint power exceeds budget at FS-1 scale | M | M | GATE-GYM-COST-01 fails: the reference request > 22.4 core-h end to end, or any request > 2× the §27.14 formula's physics | KILL-GROW-COST: diameter-class compression in confirmation. One task per replicate | §14.8, §27.14 |
```

### LD-14: §39.2 owner decisions

**Analysis (FACT).**
- **OPEN-GYM-1's default is misstated.** §39.2 gives it as "Intersection-union over the family at equal weight". P4
  §27.21 has `MinimaxVsStatusQuo` with `WeightedFamily` off, and an intersection-union test has no weights. P4 also
  makes the gym lead its owner, not the owner, so it does not belong in a table of owner-only decisions.
- **OPEN-GYM-2's default loses detail.** P4 says "5% real effective; ranks also at ±1 pt".
- **OPEN-THESIS-1 is missing.** It is the success threshold for "massive" and needs an owner decision. §0.5 says
  thresholds change only before a gate's first run, so it has to be decided before GATE-VALUE-01's definition
  freezes.
- **Host setup blocks more than the table says.** The row says it blocks "Every M1 receipt". It also blocks the M0
  GATE-SEAL-01 run (BD-087).

```diff
--- a/planning/plan_parts/P6_lead.md
+++ b/planning/plan_parts/P6_lead.md
@@ -161,1 +161,1 @@
-| Host setup | Run the one-time script that creates the `fforest-sealer` and `fforest-authd` OS users | M0, month 2 | No receipts; GATE-SEAL-01 cannot run | Every M1 receipt |
+| Host setup | Run the one-time script that creates the `fforest-sealer` and `fforest-authd` OS users | M0, month 2 | No receipts; GATE-SEAL-01 cannot run | GATE-SEAL-01's M0 run (BD-087) and every receipt |
@@ -164,1 +164,2 @@
-| OPEN-GYM-1, OPEN-GYM-2 | Promotion rule weights across the family, and the discount rate per task | M1 | Intersection-union over the family at equal weight; 5% effective, stated per KA | First confirmation receipt |
+| OPEN-GYM-2 | The discount rate per task (OPEN-GYM-1, the promotion rule, is the gym lead's: `MinimaxVsStatusQuo`, `WeightedFamily` off) | M1 | 5% real effective; ranks also reported at ±1 point | First confirmation receipt |
+| OPEN-THESIS-1 | The success threshold for "massive" and ratification of the loss order (C024, C041) | M1, before GATE-VALUE-01's definition freezes | No success claim; GATE-VALUE-01 reports its lower bound against $0 only | The thesis wording at M2 |
```

### LD-15: §35 cites gates and an invariant that no register defines

**Analysis (FACT, probe P3).** §35.2 and §35.4 cite five IDs that no register defines, plus two stale references:

| Where | Cited | Registered equivalent |
|---|---|---|
| §35.2 | GATE-B6-PHYS | KILL-RISK-PHYS's pre-registered contrast table (§21.9) |
| §35.2 | GATE-B6-CARB-01 | GATE-CARB-01 |
| §35.2 | GATE-BUCK-01 | GATE-WOOD-01, if its known answers include the bucking DP [verify with P3B] |
| §35.2 | GATE-ORACLE-01 | None. BD-299 also records it |
| §35.4 | INV-B2-2 | INV-WOOD-1 and its growth counterpart [verify the id with P3A] |
| §35.2 | "B4-SOLVE (re-gated M9–M12)" | Stale; see the diff |
| §35.2 | "B3 KA-1…6" | Stale; the plan now has KA-1…KA-12 |

**Change.** §35.2 owns the oracle rule, so P6 registers GATE-ORACLE-01 itself.

~~~diff
--- a/planning/plan_parts/P6_lead.md
+++ b/planning/plan_parts/P6_lead.md
@@ -36,5 +36,5 @@
-| Valuation | Closed-form Faustmann/LEV; exact rational DP fixtures (B3 KA-1…6: T* = 28, LEV 333.5 without carry) | GATE-GYM-KA-01 |
-| Scheduling, LP/MILP | Exact small instances; HiGHS in the lab lane only; fsci `linprog`/`milp` at the pin | GATE-SCHED-*, B4-SOLVE (re-gated M9–M12) |
-| Bucking | Exhaustive enumeration on small stems; DAG DP | GATE-BUCK-01 |
-| Fire behaviour contrasts | Published Rothermel and Van Wagner worked examples [U: exact references pinned at WP time] | GATE-B6-PHYS (0/12 sign inversions) |
-| Carbon protocol renderers | CAR U.S. Forest Protocol v5.1 equations and any published worked examples [U] | GATE-B6-CARB-01 (exact) |
+| Valuation | Closed-form Faustmann/LEV; exact rational DP fixtures (KA-1…KA-12: T* = 28, LEV $333.53/ac without carry) | GATE-GYM-KA-01, GATE-REG-KA-01 |
+| Scheduling, LP/MILP | Exact small instances; HiGHS in the lab lane only; fsci `linprog`/`milp` at the pin | GATE-SCHED-CHECK-01, GATE-SCHED-SOLVE-01 (months 9–12) |
+| Bucking | Exhaustive enumeration on small stems; DAG DP | GATE-WOOD-01 [verify with P3B; else P3B registers a bucking gate] |
+| Fire behaviour contrasts | Published Rothermel and Van Wagner worked examples [U: exact references pinned at WP time] | KILL-RISK-PHYS's pre-registered table: 0/12 sign inversions, ≥ 9/12 in band (§21.9) |
+| Carbon protocol renderers | CAR U.S. Forest Protocol v5.1 equations and any published worked examples [U] | GATE-CARB-01 (exact) |
@@ -58,2 +58,2 @@
 - **Conservation witnesses.** Every growth step, merchandising split, haul and mill conversion emits a witness that
-  mass, volume and carbon balance within tolerance by basis (INV-B2-2).
+  mass, volume and carbon balance within tolerance by basis (INV-WOOD-1 and the §14 growth counterpart).
@@ -175,0 +176,6 @@
+
+```PART-REGISTERS
+GATE-ORACLE-01 | 0 oracle packages (FVS, HiGHS, GDAL, PROJ) in any production runtime or CI graph; every fixture has a capture record (M1) | §35.2
+FMT-GATE-1 | registries/gates.toml gate definitions (threshold, pass probabilities, milestone, armed kill) | §36.1
+FMT-GATEREC-1 | GateMeasurementRecord ledger entry: definition digest, run index, command, inputs, build, verdict | §36.1
+```
~~~

I set GATE-ORACLE-01's milestone to M1 to match BD-299, the WP-08 exit. If the lead wants it from commit 1, like
GATE-FA-02, make it M0 and add it to §40.2.

### LD-16: Metamorphic relations the plan's own worlds break

**Analysis.**
- **Doubling a stand's area does not double its cash.** §35.4 says doubling area doubles "its volume and cash". Cash
  does not double where there are fixed per-sale costs (move-in, roads), binding haul or mill capacity, or
  own-harvest price impact. In particular, PX-08 now makes price flexibility η × basket share a world condition (P4
  §27.13; §19 INV-MKT-4). Doubling the area doubles the share and lowers the price. An implementer who writes the
  test as stated will see it fail legitimately and either weaken the world or disable the test.
- **An extra mill may lower the owner's best stumpage.** The relation "never lowers the owner's best stumpage" holds
  for a price taker. Under P3B's Layer-2 strategic families it is an empirical question, which GATE-MKT-03 tests on
  closure and opening events, so it cannot be a required relation there.

```diff
--- a/planning/plan_parts/P6_lead.md
+++ b/planning/plan_parts/P6_lead.md
@@ -60,3 +60,11 @@
-- **Metamorphic relations.** Doubling a stand's area doubles its volume and cash; relabelling stand ids changes
-  nothing; a zero-price world makes every harvest policy weakly worse than holding; a world with an extra competing
-  mill never lowers the owner's best stumpage.
+- **Metamorphic relations.** Each relation names the world conditions under which it must hold. Running a relation
+  outside them is a test bug, not a finding.
+  - Relabelling stand ids changes nothing (all worlds).
+  - Doubling a stand's area doubles its volume (all worlds). It doubles its cash only in a world with no fixed
+    per-sale costs, no binding haul or mill capacity and zero own-harvest price impact (η = 0, §19). With η > 0 it
+    doubles the basket share and lowers the price, which is the effect PX-08 tests.
+  - A zero-price world makes every harvest policy weakly worse than holding (all worlds; liabilities post at the
+    triggering action).
+  - An extra competing mill never lowers the owner's best stumpage in the `PriceTaker` condition. Under Layer-2
+    strategic families this is a HYPOTHESIS that GATE-MKT-03 tests, not a required relation.
```

### LD-17: Exit 9's name collides with a claim state

**Analysis.**
- **Two meanings of "Indeterminate".** Appendix I and spine §S10 call exit 9 "Indeterminate". The same documents say
  an `Indeterminate` claim exits 0 or 4, never 9, and §11 makes `Indeterminate` a first-class claim value.
  Implementers will map the two together. BD-303 already needed an explicit test against exactly that.
- **A stale verb.** Exit 9's recovery text says "reconcile by key". The verb is now `effect reconcile --occurrence
  <id> --evidence <ref>` (P4 §28.8). An `Unknown` send closes only with evidence, and FFOREST-REF-328 refuses a
  closure without it.

The number stays the same; only the name and the recovery text change.

```diff
--- a/planning/plan_parts/PI_appendixI_lead.md
+++ b/planning/plan_parts/PI_appendixI_lead.md
@@ -18,1 +18,1 @@
-| 9 | Indeterminate. Never retry blindly; an effect may have happened, so reconcile by key. |
+| 9 | Outcome unknown: an effect may have happened. Never retry blindly; close it with `effect reconcile --occurrence <id> --evidence <ref>` (§28). An `Indeterminate` claim value is exit 0 or 4, never 9. |
--- a/planning/PLAN_SPINE.md
+++ b/planning/PLAN_SPINE.md
@@ -171,2 +171,2 @@
-missing token, signature act, absent separation); 8 verification failure; 9 indeterminate — never retry
-blindly (includes an unacknowledged outbox delivery: "an effect may have happened; reconcile by key").
+missing token, signature act, absent separation); 8 verification failure; 9 outcome unknown — never retry
+blindly (includes an unacknowledged outbox delivery: "an effect may have happened; reconcile by occurrence id with evidence").
```

### LD-18: Appendix H omits seven fforest registries

**Analysis (FACT, probe P4).** H.1 says every registry is in its table and that GATE-REG-01 checks both directions.
Parts and beads cite seven `registries/*.toml` files that H.1 lacks:

| Registry | Cited in |
|---|---|
| `signature_acts.toml` | P4 §28, WP-12 beads |
| `sod_policy.toml` | P4 §28, WP-12 beads |
| `truth_families.toml` | P4 §27 |
| `layers.toml` | WP-00 beads; GATE-LAYER-01 |
| `attacks.toml` | WP-02 beads; GATE-SEAL-01's battery |
| `tax_rules.toml` | P3C §25, BD-501 |
| `conversion_laws.toml` | P2 §8 [verify path] |

The `exit_codes.toml` and `rounding_laws.toml` files the parts cite are franken_accounting's own registries, so they
do not belong in H.

```diff
--- a/planning/plan_parts/PH_appendixH_lead.md
+++ b/planning/plan_parts/PH_appendixH_lead.md
@@ -28,0 +29,8 @@
+| `registries/signature_acts.toml` | acts that need a named human signature, per class and jurisdiction | §28 | `fforest-authz`; OPEN-OBL-3 |
+| `registries/sod_policy.toml` | separation-of-duties rules between roles | §28 | `fforest-authd`; GATE-AUTH-01 |
+| `registries/truth_families.toml` | sealed truth families and their misspecification classes | §27 | gym admission; GATE-GYM-FAM-01 |
+| `registries/layers.toml` | each crate and boundary module's layer (S0, K, S1, …) | §31 | GATE-LAYER-01 |
+| `registries/attacks.toml` | the registered GATE-SEAL-01 attack battery (≥ 20 attacks plus M1 additions) | §27.7, §35.3 | GATE-SEAL-01 |
+| `registries/tax_rules.toml` | tax rule editions used by the after-tax score (§194, §611, §631) | §25 | GATE-ACCT-01 |
+| `registries/conversion_laws.toml` [verify with P2] | conversion laws behind `ConversionCard`s | §8 | `fforest-core::units` |
+| `registries/claim_ceiling.toml` (LD-07) | claim type × milestone × condition gate | §40.7 | G-CEIL-1 |
```

Also extend GATE-REG-01 so that every `registries/*.toml` path cited in a part or bead has an H.1 row, and every
H.1 row is cited.

### LD-19: §1.4: label the lead's derivations, fix one percentage and widen one range

**Analysis (FACT, probe P2 and C040, C041, C033).**
- **Not every figure is an audited claim.** §1.4 says "Every figure here is an audited claim." Two figures are the
  lead's own derivations:
  - The "$14.3/ac/yr, 24%, $1.4M/yr, $29–36M" is C041's $16.3 less the $2.0 of thinning fine-tuning, which §1.4
    moves to the uncalibrated class per C036. The auditor's own figures are $16.3, 27%, $1.63M and $33–41M.
  - The Rayonier-rate figure, "FS-1's central falls to about $30–45", is not in C033.
- **One percentage is off.** The market-model share is 5.7/60 = 9.5%, not 9.6%.
- **One range is too narrow.** Recomputed at 4 t/ac/yr × $17.4, with carry of $15–35 and reforestation of $300–450
  per 25–28-year rotation, net cash spans about $17–44 and the central is about $30. The upper half of that range is
  what "$30–45" states. Lever shares then rise about 1.3–2×, not "about 1.5×".

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -133,3 +133,4 @@
-Every figure here is an audited claim from the design investigation (Appendix C). The model behind the figures is a
-stylized one whose gap parameters are assumptions [A]. The table is therefore a prior for which levers to
-instrument first. It is not an estimate of headroom.
+Every input here is an audited claim from the design investigation (Appendix C); figures the plan derives from them
+are marked DERIVATION. The model behind the figures is a stylized one whose gap parameters are assumptions [A]. The
+table is therefore a prior for which levers to instrument first. It is not an estimate of headroom.
@@ -145,2 +146,3 @@
-    non-timber income, while harvesting only 3.9–4.05 t/ac/yr. At that harvest rate and with no non-timber income,
-    FS-1's central falls to about $30–45, and every lever's share below rises about 1.5×.
+    non-timber income, while harvesting only 3.9–4.05 t/ac/yr. At that harvest rate and with no non-timber income,
+    FS-1's net cash is about $30 at central carry and reforestation, and $17–44 across the stated ranges
+    (DERIVATION: 4 × $17.4 less carry and reforestation per year), so every lever's share below rises about 1.3–2×.
@@ -154,1 +156,1 @@
-  | Market-model (merchandising and destination, sale format) | $1.0 | $5.7 | $25.6 | 9.6% |
+  | Market-model (merchandising and destination, sale format) | $1.0 | $5.7 | $25.6 | 9.5% |
@@ -166,3 +168,4 @@
-  - **The size of the gain is a hypothesis, not a finding (C041).** Over a competent operator, the robust and
-    market-model centrals sum to about $14.3/ac/yr. That is 24% of $60, or about $1.4M/yr, or $29–36M capitalised at
-    4–5% real, against an asset value of roughly $180–300M [A/U].
+  - **The size of the gain is a hypothesis, not a finding (C041).** Over a competent operator, the robust and
+    market-model centrals sum to about $14.3/ac/yr. That is C041's $16.3 less the $2.0 of thinning fine-tuning
+    moved to the uncalibrated class (DERIVATION). It is 24% of $60, about $1.4M/yr, or $29–36M capitalised at
+    4–5% real, against an asset value of roughly $180–300M [A/U].
```

### LD-20: §41.2: the M0 critical path runs through WP-14's lifts

**Analysis (FACT, probe P1 on the assembled graph).**
- **Chain lengths.** The longest dependency chains run to:

  | Exit | Beads in the longest chain |
  |---|---|
  | M0 freeze (BD-330) | 39 |
  | M1 exit (BD-349) | 61 |
  | WP-12 exit (BD-419) | 69 |
  | WP-11 exit (BD-389) | 72 |
  | M3 exit (BD-499) | 79 |
  | M4 exit (BD-529) | 88 |

- **What sets M0's pace.** The M0 chain is: WP-00 (BD-001…029) → WP-14's lift beads (BD-441, 443, 446) → WP-01
  (BD-030…059) → WP-03 (BD-090…119) → WP-04 (BD-130…149) → BD-330.
  - WP-02 is not on that chain. The lead patches moved BD-098 and BD-107 off BD-089 and onto BD-061.
  - WP-14's lifts sit between WP-00 and WP-01, yet §41.2 says WP-14 "runs alongside from M0 to M2". If WP-14 starts
    late, M0 slips.
  - The chain is 39 beads in about 13 weeks, about 3 sequential beads a week.
- **Interface beads.** §41.2 names two interface beads (BD-080 and BD-446). The README and the patches use four,
  adding BD-061 and BD-066.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -264,9 +264,16 @@
-1. WP-00 → WP-01 → WP-02, in strict order: every later bead needs the checks, the core types, the ledger and the
-   sealer.
+1. WP-00 first, then WP-14's M0 lift beads (BD-441 the `det` lift, BD-443 the e-process lift, BD-446 the GATE-LIFT-01
   record), then WP-01. The lifts
+   are on the M0 critical path, so WP-14 starts in week 1.
 2. WP-03 and WP-04 start in week 1. They wait only on the WP-00 exit and the WP-01 types; the oracle-lane Landbase is
    due by month 2.
-3. WP-05 through WP-09 then run in parallel on the frozen core API. They meet only at named interface beads (BD-080
-   the sealer, BD-446 the lifts) and at exit beads.
+3. WP-02 (ledger, runtime admission, sealer) runs beside WP-03. WP-03 and WP-05 read the CAS and certificate formats
+   through interface beads, not the WP-02 exit. WP-05 through WP-09 run in parallel on the frozen core API. They
+   meet only at exit beads and at the named interface beads: BD-061 (the CAS format), BD-066 (digests and
+   determinism classes), BD-080 (the `fforest-sealer` binary) and BD-446 (the GATE-LIFT-01 record for the M0
   lifts).
 4. WP-10 integrates the wedge. Its exit bead BD-349 is the M1 exit.
-5. WP-14 runs alongside from M0 to M2, because FrankenSim's upstream review sets its own pace.
+5. The rest of WP-14 runs alongside from M0 to M2, because FrankenSim's upstream review sets its own pace.
+
+**Critical path (DERIVATION, the longest dependency chain in the bead graph).** The chain is 39 beads to the M0
+freeze (BD-330), 61 to the M1 exit, 72 to the WP-11 exit, 79 to the M3 exit and 88 to the M4 exit. M0's chain is
+about 3 sequential beads a week. `gen_beads.py` prints the chain for each exit bead, and this section cites that
+output.
```

### LD-21: Part 0 provenance

**Analysis (FACT).**
- **Evidence-row range.** §0.2 says `E001–E294`, but `MOR_CASE.md` has 322 rows, E001–E322; §0.3 itself says 322.
- **The [A] label is undefined.** §1.4 and §2 use "[A]", but §0.2 never defines it.
- **The appendix map is out of date.** §0.2 says "Families and formats are fixed in Appendix G … and Appendix I".
  Formats are in Appendix H.
- **Process history in the plan.** The "Disclosure" bullet in §0.3 (accounts, restarts) is process history, which §0.5
  and lesson L6 keep out of the plan; `planning/STATE.md` already records it.
- **Wrong WP for asupersync.** §6's L3 row says asupersync is "admitted in WP-00". It is admitted in WP-02 (BD-072,
  BD-077).

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -21,2 +21,2 @@
-  a deadline milestone and a fail-closed default), **[U]** (literature or source not verified locally: context,
-  not proof).
+  a deadline milestone and a fail-closed default), **[U]** (literature or source not verified locally: context,
+  not proof). In tables, **[A]** marks an ASSUMED input.
@@ -23,1 +23,1 @@
-- **Anchors.** `E###` is a row of the neutral evidence base `MOR_CASE.md` (E001–E294). `H-B<n>-<x>` is a hypothesis
+- **Anchors.** `E###` is a row of the neutral evidence base `MOR_CASE.md` (E001–E322). `H-B<n>-<x>` is a hypothesis
@@ -30,1 +30,2 @@
-- **IDs.** Families and formats are fixed in Appendix G (glossary) and Appendix I (refusal catalogue): ADR, INV, G-,
+- **IDs.** Families are fixed in Appendix G (glossary), registries and formats in Appendix H, and refusal codes in
+  Appendix I: ADR, INV, G-,
@@ -54,2 +55,0 @@
-- **Disclosure.** Mid-session, one model account reached its usage limit and three workers were restarted; two
-  pass files were re-run from scratch. No evidence was lost; the restart is recorded in `planning/STATE.md`.
@@ -321,1 +320,1 @@
-| L3 Consume for real | "Consume, never fork" became "consume nothing": asupersync absent from the build graph for most of the project (mining now pins 0.6.2, E005) | asupersync `=0.7.0` admitted in WP-00 behind a real protocol; runtime claims tested in M0 (§30) |
+| L3 Consume for real | "Consume, never fork" became "consume nothing": asupersync absent from the build graph for most of the project (mining now pins 0.6.2, E005) | asupersync `=0.7.0` admitted in WP-02 (BD-072, BD-077) behind a real protocol; runtime claims tested in M0 (§30) |
```

### LD-22: Stale counts and names in §35 and §40

**Analysis.**
- **KA counts.** §40.3 says "KA-1…KA-11 BitwisePortable" and §40.7 says "KA-1…11"; GATE-GYM-KA-01 now covers
  KA-1…KA-12 (P4 §27.12; KA-12 is the martingale timing control).
- **KA-1's value.** §40.3 gives "LEV $333.5/ac … −$366.5/ac" and says it is exact; see LD-11.
- **The GATE-SEAL-01 statement.** §35.3 says "Pass: 0 successes in ≥ 20 scripted attacks". It should state what
  0/20 does and does not bound, and name the M1 additions that BD-252 now carries.
- **Month notation.** "M9–M12" (§35.2) and "M24" (P3B's GATE-MKT-01 text) collide with the milestone IDs M0–M4. The
  plan elsewhere writes "months 9–12".
- **OPEN-GYM-14.** The carbon reference policy is due at M3, and GATE-CARB-02's integrity gap is read against it. M3
  does not mention it.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -104,3 +104,3 @@
-- The Faustmann rotation on the KA-1 yield table: T* = 28, LEV $333.5/ac without carry, −$366.5/ac with a $35/ac/yr carry
-  (B3; ADJ X1). The LEV is in exact rationals at the stated rate.
-- KA-1…KA-11 BitwisePortable.
+- The Faustmann rotation on the KA-1 yield table: T* = 28, LEV $333.53/ac without carry, −$366.47/ac with a $35/ac/yr
+  carry (P3A §15; ADJ X1). The LEV is in exact rationals at the stated rate.
+- KA-1…KA-12 BitwisePortable (KA-12 is the martingale timing control).
@@ -180,1 +180,2 @@
-**Deliverables.** WP-15: the FS-2 Landbase with no schema change (BET-GROW-6), the carbon renderer, and paired
+**Deliverables.** WP-15: the FS-2 Landbase with no schema change (BET-GROW-6), the carbon renderer, the registered
+carbon reference (business-as-usual) policy per task (OPEN-GYM-14; GATE-CARB-02 reads its integrity gap against it), and paired
@@ -233,1 +234,1 @@
-| Known answers exact (KA-1…11; regime, value, woodflow, mill KAs) | partial | yes | yes | yes | yes |
+| Known answers exact (KA-1…KA-12; regime, value, woodflow, mill KAs) | partial | yes | yes | yes | yes |
--- a/planning/plan_parts/P6_lead.md
+++ b/planning/plan_parts/P6_lead.md
@@ -52,3 +52,6 @@
-- GATE-SEAL-01 attacks it each milestone: an agent with shell access on the agent account attempts to read world
-  files, seeds, the sealer's memory or logs, and to infer truth from timing or error side channels. Pass: 0
-  successes in ≥ 20 scripted attacks plus one free-form red-team session.
+- GATE-SEAL-01 attacks it each milestone. An agent with shell access on the agent account tries to read world files,
+  seeds, the sealer's memory or logs, and to infer truth from timing or error side channels. From M1 the battery
+  also covers refusal metadata, screening refusals, receipt latency and host load, and tampering with the transcript
+  chain (`registries/attacks.toml`; §27.7). Pass: 0 successes in ≥ 20 registered attacks plus one free-form session.
+  0/20 bounds a per-attack success rate below 13.9% only as a 95% statement about that run (App. D.6), so the record
+  names its host and sealer build, and a change of either needs a re-run.
```

The "M24" spelling is P3B's register text, so I list it as an ask below rather than a lead diff.

---

## Checked and found sound

- **Appendix D arithmetic (FACT, probe P2).** D.1's discount factors (0.231377, 0.223130, ×3.225), KA-7's +$8.77,
  D.2's coefficient 6.18 and n = 155 at δ = 0.2, and all five rows of D.3's multiplier table reproduce. So do D.3's
  4.975% bound over 200 requests, D.4's 600 → 92, D.6's p_U(83) = 0.0496 and p_U(84) = 0.0501, the 13.9% bound,
  D.9's EVPI of $119.68 and D.11's stand formulas.
- **GATE-CAL-01 and -02 (FACT).**
  - The normal approximation reproduces 0.770 / 0.146 at R = 50 and 0.962 / 0.035 at R = 150 (ρ = 0.5).
  - The R rule's constant is 20.49.
  - GATE-CAL-02's P(pass) is 0.9983 / 0.9467 / 0.0423 at 3.0 / 3.5 / 5.0%.
- **P4's power register agrees with D.3.** The fixed-n count at α = 0.05 for SD 81.76 and Δ = 14.747 is 190.1, so
  i = 1 gives 190 × 1.27 = 242, as registered.
- **§1.4's other inputs** match C033, C036, C037, C038, C039, C040, C042, C043 and C048 as audited. The class rows
  sum correctly from C040's per-row values after the thinning reclassification. §0.3's ledger counts (104:
  55/46/2/1) match `MOR_CLAIMS.jsonl`.
- **§36's generated gate table has no unregistered gate ID.** Its "Arithmetic in" column resolves to a real section
  for every part-owned gate. The lead-owned gates GATE-REG-01, GATE-LIVE-01, GATE-WEDGE-01 and GATE-VALUE-01 point to
  §0.5 or §2, which hold no pass probabilities. LD-04 fixes GATE-VALUE-01. GATE-WEDGE-01 and GATE-REG-01 are
  deterministic and need only a statement that they spend no α (LD-06).

## Asks to other owners

- **P5B §33.10, KILL-DATA-01.** State the fallback per trigger branch (LD-09). As worded, a TX FIA shortfall leads
  first to an East-Texas-only wedge.
- **P2.** Allocate the claim-ceiling refusal in 490–499 (LD-07), and register the two codes (490, 491) that P2's
  preface announces, or drop them. Add a GATE-DET-01 bead (LD-01).
- **P3A.** KILL-GROW-COST fires on "COST-01a > 1 µs (M1)", while GATE-GROW-COST-01a's threshold is "c_rec ≤ 100 ns
  … M0". Confirm that the 10× gap and the different milestone are intended. Name the growth conservation invariant
  that §35.4 should cite (LD-15).
- **P3B.** Write GATE-DEC-01 as "months 9–12" and GATE-MKT-01 as "month 24", not "M9–M12" and "M24" (LD-22).
  Confirm that GATE-WOOD-01 covers the bucking DP (LD-15).
- **P5A.** Add a GATE-INT-FSQL-02 bead (LD-01). Confirm the wave order in LD-12.
- **P4 (mine).** No change needed for these items. P4 already states ADR-GYM-07, KA-12, the PX/foil set, GATE-REVIEW-01's
  M3 placement and the 22.4 core-h figure that LD-09, LD-13 and LD-22 align to.

## Verification log

Everything ran with `python3 -I` on scratch copies. No lead or writer file was edited.

- **P0, assembly.**
  - `python3 -I planning/tools/assemble_plan.py --out <scratch>/plan.md` gave `plan lines=10328`, `problems=0`.
  - `assemble_beads.py <scratch copy with lead_patches.tsv>` gave 475 beads.
- **P1, milestone closure and critical path.** The probe parses the §40.2–§40.6 bodies with
  `GATE-[A-Z0-9]+(?:-[A-Za-z0-9<>]+)*`. For each gate it lists the beads whose title or done_when names it, then
  tests whether any of them is an ancestor of the milestone exit bead (BD-330, BD-349, none for M2, BD-499, BD-529).
  It reports the longest chain to each exit by memoized DFS.
  - **Beads that do not reach their milestone's exit:**
    - M0: FCST-01 (BD-291), COST-01a (BD-157), RECOVER-01 (BD-168), SBC-01 (BD-162).
    - M1: GEO-01 to -03 and LB-04 (BD-139, BD-142–146), SCHED-CHECK-01 (BD-360).
    - M2: all 29 gates, because there is no exit bead.
    - M3: MKT-02 (BD-526).
  - **Gates with no bead:** INT-FSQL-02, DET-01, DATA-03 (run as "03a"), FSIM-01 and VALUE-01.
  - **Depths:** BD-330 is at 39, BD-162 at 40 and BD-349 at 61.
- **P2, arithmetic.** `statistics.NormalDist` and an exact binomial via `math.comb`; exact KA-1 and KA-1b in
  `fractions.Fraction`.
  - **KA values.** LEV is 333.5336 and −366.4664; KA-1b is +103.3187, giving 436.8523 and −263.1477.
  - **Clopper–Pearson.** p_U(83; 2000) = 0.0496 and p_U(84) = 0.05014.
  - **Re-run thresholds.** At α = 0.025 the bound gives k ≤ 80 (0.995 / 0.897 / 0.020); at α = 0.00833 it gives
    k ≤ 76 (0.982 / 0.788 / 0.006).
  - **GATE-VALUE-01.** The 30-year annuity at 5% is 15.3725. At 2.1 $/ac/yr: PV 32.28, SNR 0.395, n(80%, i = 1) = 50,
    power at R = 80 of 0.942, joint over four conditions 0.787, and joint-80% n = 81.5. At 0.7 $/ac/yr: SNR 0.132,
    n = 453, power 0.217.
- **P3, unregistered IDs.** Every GATE, KILL, OPEN, BET, ADR, RISK, PM, FMT, INV and FFOREST-REF id in the six lead
  files was compared with every PART-REGISTERS id, including `Retired:` lines.
  - **Unregistered:**
    - P01: KILL-ERGO, KILL-FF-DATA, KILL-GYM-PX.
    - P6: GATE-B6-CARB-01, GATE-B6-PHYS, GATE-BUCK-01, GATE-ORACLE-01, INV-B2-2, KILL-RATIFY.
    - P7: FFOREST-REF-491, FMT-GATE-1.
    - PH: FMT-GATE-1.
  - **Excluded as family prefixes or spine invariants:** GATE-AUTH, GATE-SEAL, GATE-REVIEW, GATE-SCHED, KILL-SUB,
    GATE-PROMOTE, INV-P1 and INV-P5.
- **P4, registry paths.** `registries/[a-z0-9_]+\.toml` and bare `*.toml` names across P2–P5B and the bead files were
  compared with H.1. The seven fforest registries in LD-18 are missing. `exit_codes.toml` and `rounding_laws.toml`
  are franken_accounting's (P3C, P5A and P2 cite them at FA paths).
- **P5, other greps.**
  - "overhead", "G&A" and "management cost" appear only in §1.4 and OPEN-THESIS-2.
  - FFOREST-REF-490 and -491 appear only in P2's preface line 2, and Appendix I has neither.
  - Gate-record locations in done_when fields: GateMeasurementRecord in 29, docs/delivery in 14, registries/gates.toml
    in 1, gates/*.toml in 1.
  - Appendix C is cited 4 times in the assembled plan and is not in it.
  - `MOR_CASE.md` has 322 E-rows, ending at E322.
