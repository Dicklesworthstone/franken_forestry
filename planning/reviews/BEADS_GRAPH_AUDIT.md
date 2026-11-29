# Bead graph audit

Reviewer: cc_1, 2026-11-27. The audit was read-only except for my own files (`beads_WP-06.tsv`, `beads_WP-11m.tsv`).

**Inputs.**
- `planning/beads/beads.tsv` as assembled when the audit started: 475 beads, including the lead rows BD-389 and
  BD-437.
- `wps.tsv`, `README.md` and `lead_patches.tsv` (13 rows).
- `planning/plan_parts/P7_lead.md`: §40 (exit-gate tables) and §41.2–§41.3, with the crate unlocks of §40.4 and P5A §31.4.

**Method.** Every check is a `python3 -I` script over the TSVs; nothing is counted by hand.
- A gate's run-and-record bead is the bead that runs the gate and files its record. Beads that only mention a gate,
  consume its record or file a match record don't count.
- Milestone closers are BD-330 (M0 freeze), BD-349 (M1 exit), BD-499 (M3 exit) and BD-529 (M4 exit). M2 has none
  (A2).
- For the schedule (check 5), exit and freeze beads close in zero time, a chain runs strictly in series, and 6 months
  is 182 days.

**Every fix below was tested.** I applied all of them to a scratch copy of `planning/beads/`:
- 7 new rows, 3 row deletions and 40 patch rows.
- `assemble_beads.py` exits 0, so every patch's `old` text matches.
- `gen_beads.py` reports 482 beads, 1,406 edges, 0 cycles and 0 unknown dependencies.

The audit checks then return:
- every §40 exit gate has exactly one run-and-record bead under its milestone closer;
- 5 orphans, all post-exit by design;
- 0 milestone-order violations.

The scripts are in `$BUILD_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-forestry/2ea232e0-732c-49a6-bb8f-20ece687792a/scratchpad/audit/`:
- `sim.py` applies the fixes and re-runs the tools;
- `audit2.py` repeats the checks;
- `fixes.py` holds the fix rows.

## Results

| Check | As audited | After the fixes |
|---|---|---|
| (1) §40 milestone-gate pairs with exactly one run-and-record bead under the closer | 60 of 111 pass. 19 M2 pairs sit only under a WP exit, because M2 has no closer. 32 fail: 5 have no bead, 7 have two, 20 have one bead that no closer depends on | 111 of 111 (GATE-FSIM-01 leaves the M2 table, E1) |
| (2) Orphans (non-exit beads with no dependent) | 23, of which 19 need a dependent or deletion | 5, all post-exit by design |
| (3) Exit beads whose done_when names no file or command | 1 (BD-189) | 0 |
| (4) A bead needed at Mk that depends on later-only work | 1 root (BD-111, an M1 gate inside the M0 chain) behind 11 edges. GATE-MKT-02 can only be recorded after the M3 exit. GATE-REVIEW-01 is M2 in P7 but an M3 bead | 0 |
| (5) Longest chain from BD-001 to BD-349 | 61 beads (53 of them work beads); it fits month 6 only at ≤ 3.43 agent-days per bead | 55 beads (48 work); ≤ 3.79 |

## Apply in this order

1. In `beads_LEAD.tsv`, add the 7 new rows (A1, A2, A7) and delete the BD-437 row (A5). Ask the WP-09 writer to
   delete BD-322 and BD-323 (A5).
   - Each new row uses an id from its owner's range, as BD-389 and BD-437 do, so a writer can later move it into
     their own file unchanged.
2. Append the 40 patch rows to `lead_patches.tsv`.
   - Some patches name the new beads, so `gen_beads.py` reports unknown dependencies until step 1 is done.
   - A `depends` row swaps one id for another. Where the new id is already a dependency, the assembler dedupes and
     the old edge simply goes away; BD-119 and BD-526 use this.
3. Make the README and plan text edits (A12, A13).
4. Run `python3 -I planning/beads/assemble_beads.py planning/beads`, then
   `python3 -I planning/beads/gen_beads.py planning/beads`. Expect 482 beads, 0 cycles and 0 unknown dependencies.

## Findings, most severe first

### A1 (high). Five §40 exit gates have no run-and-record bead

| Gate | Milestone | Where it is defined | State |
|---|---|---|---|
| GATE-INT-FSQL-02 | M0 | P5A §30.11 | no bead names it |
| GATE-DET-01 | M1 | P2 §12.6 | no bead runs it, and no bead builds `xtask check-det` |
| GATE-SEAL-01 re-run | M2 | §40.4 | M0 has BD-087, M1 has BD-252 (BD-340 is its host match), M3 has BD-498 and M4 has BD-528; M2 has nothing |
| GATE-VALUE-01 | M2 | P01 §2 (BET-6) | no bead names it |
| GATE-FSIM-01 | M2 | §40.4, but P5A §30 calls it the simbridge admission, "M4 earliest" | no bead; the fix is plan text (E1) |

**Fix.**
- Four new rows:
  - BD-088 in the WP-02 range (§12 owner);
  - BD-113 in WP-03 (the §30.11 ingest gate);
  - BD-263 and BD-264 in WP-07 (FS-1 gym campaigns and sealer re-runs).
- They are wired in by these patches:
  - BD-349 depends on BD-088 (A4);
  - BD-119 depends on BD-113 (A7);
  - BD-348 depends on BD-263 and BD-264 (A2).

```tsv
BD-088	WP-02	§12.6 `xtask check-det` and GATE-DET-01 cross-ISA certificate digests: run and record (M1)	BD-066,BD-269	`xtask check-det` finds 0 banned transcendentals in BitwisePortable modules and fails on a planted `f64::sin` fixture; gate record GATE-DET-01: every BitwisePortable known-answer world gives identical certificate digests on x86_64-linux and aarch64-darwin, and 0 certificates record ThreadVariant (P2 §12.6).
BD-113	WP-03	§30.11 GATE-INT-FSQL-02: fsqlite reads of the mirrored FIADB and one GeoPackage, run and record (M0)	BD-091,BD-099,BD-101	Gate record GATE-INT-FSQL-02: `fsqlite::blocking` reads the mirrored FIADB SQLites for TX and LA and one mirrored GeoPackage; per table, row count and canonical row hash equal a pinned `sqlite3` export [U: sqlite3 version, as P5A §30.11]; on failure the KILL-SUB-FSQL decision entry moves those sources to an Oracle-posture CSV/NDJSON conversion, labelled Transferred.
BD-263	WP-07	§2, §27.20 GATE-VALUE-01 robust-class headroom over the strong slate at M2 power: run and record (M2)	BD-262,BD-269,BD-389	Gate record GATE-VALUE-01: in calibrated FS-1 worlds with the NearRandomWalk control, the robust-class headroom of the strong agent policy over the strong slate (never over never-thin, C042) has a lower confidence bound > 0 at the registered M2 power; otherwise the record states the bound and the BET-6 decision entry narrows the product claim to cost and assurance (P01 §2).
BD-264	WP-07	§27.20 GATE-SEAL-01 M2 re-run before any M2 (FS-1, Shadow) receipt counts	BD-089,BD-269,BD-389	Gate record for the GATE-SEAL-01 M2 re-run on the host issuing FS-1 receipts (BD-252's registered battery, at least 20 attacks, plus the M2 additions); 0 breaches; no M2 receipt is counted before it; on failure KILL-GYM-SEAL applies and FS-1 scores are `unsealed`.
```

### A2 (high). M2 has no exit bead

BD-330, BD-349, BD-499 and BD-529 close M0, M1, M3 and M4. M2 is closed only by four WP exits: BD-389, BD-419, BD-439
and BD-469. Any M2 gate run outside WP-11 to WP-14 therefore hangs from nothing:
- GATE-GROW-CONTRAST-01 (BD-187);
- GATE-DEC-01, GATE-DEC-02 and GATE-DEC-03 (BD-225, BD-223 and BD-224, in my WP-06);
- GATE-GYM-COST-01 and the GATE-GYM-PX-01 re-run (both in BD-262);
- GATE-REVIEW-01 (BD-416, see A9);
- the new BD-263 and BD-264.

The M2 kill checkpoints BD-146 (KILL-GEO-1, due by month 9) and BD-415 (KILL-AUTH-DEVIATE) also have no dependent.

**Fix.**
- Add a new lead row BD-348. It is the free id in WP-10, which already holds the M0 freeze and the M1 exit.
- BD-499 depends on BD-348 (patch in A8), mirroring BD-349's dependency on BD-330.
- My side is already applied: BD-226 collects GATE-DEC-01 to 03 and the M2 woodflow and value work (A10).

```tsv
BD-348	WP-10	M2 exit: FS-1 at scale, authority and the first campaign (month 12)	BD-349,BD-389,BD-419,BD-439,BD-469,BD-146,BD-187,BD-226,BD-262,BD-263,BD-264,BD-415,BD-416	Gate records for every §40.4 exit gate filed with verdicts or a recorded kill disposition: GROW-CONTRAST-01, SCHED-SOLVE-01, MILL-01..03, DEC-01..03, GYM-COST-01, the GYM-PX-01 and SEAL-01 re-runs, AUTH-01/02, EFFECT-01 (FIELD-04 is its alias), LEAK-01, SCORE-01, REVIEW-01, CARD-01b, WORKER-01, DATA-04, VALUE-01, RISK-TAIL-01, RISK-BACKBONE-01, RISK-ABS-01 and OBL-01..03; the seven §40.4 kill entries and the KILL-GEO-1 month-9 checkpoint logged; the M3 unlock ADR recorded; `xtask check-close-reasons` passes over every bead it depends on.
```

### A3 (high). The M0 freeze misses six M0 exit gates

BD-330's own done_when admits it: "some of whose beads sit outside this edge set". None of these six is a dependency
of BD-330, so M0 can close without them:

| Gate | Bead | Only closer above it |
|---|---|---|
| GATE-GROW-ORACLE-01 | BD-156 | BD-189 (M1) |
| GATE-GROW-COST-01a | BD-157 | BD-189 (M1) |
| GATE-GROW-SBC-01 | BD-162 | BD-189 (M1) |
| GATE-GROW-RECOVER-01 | BD-168 | BD-189 (M1) |
| GATE-FCST-01 | BD-291 | BD-299 (M1) |
| GATE-CARD-01a | BD-453 | BD-469 (M2) |

Adding the six edges pulls no M1 exit into the freeze. I checked: BD-189, BD-229, BD-269, BD-299, BD-329 and BD-349
are not ancestors of BD-330 afterwards. GATE-LIFT-01 (BD-446) is already reached through BD-030 → BD-059.

```tsv
BD-330	depends+	-	BD-156,BD-157,BD-162,BD-168,BD-291,BD-453	audit A3: M0 exit gates GROW-ORACLE-01, GROW-COST-01a, GROW-SBC-01, GROW-RECOVER-01, FCST-01 and CARD-01a become edges of the M0 freeze
BD-330	done_when	, some of whose beads sit outside this edge set		audit A3: those gate beads are now edges
```

### A4 (high). The M1 exit misses six M1 exit gates and two M1 verb beads

- **GATE-GEO-01, 02 and 03 and GATE-LB-04 (BD-142 to BD-145).** These are WP-04 beads that come after the WP-04 exit.
  The only bead that depends on any of them is BD-146, and BD-146 is itself an orphan.
- **GATE-REG-KA-01 (BD-185).** An orphan. It needs the value module (BD-184 depends on BD-229), so it can't sit under
  BD-189, and no other closer lists it.
- **GATE-SCHED-CHECK-01 (BD-360).** It is in WP-11 and sits only under BD-389 (M2).
  - Its inputs, BD-350 to BD-354, depend outside WP-11 only on BD-089, BD-149, BD-189 and BD-229. They can be done at M1 inside
    `fforest-market::regime`.
  - Six title patches mark them as M1 work.
  - Alternative: move the gate to the M2 table and drop BD-360 from the depends+ row.
- **GATE-DET-01.** New in A1.
- **Verb beads BD-141 and BD-186.** These M1 verbs (landbase; inventory, growth and regime) are orphans.

**Fix.** One depends+ row on BD-349, following the lead's existing pattern for BD-056 to BD-296, plus the six titles.

```tsv
BD-349	depends+	-	BD-088,BD-111,BD-141,BD-142,BD-143,BD-144,BD-145,BD-185,BD-186,BD-360	audit A4: M1 gates DET-01, DATA-03, GEO-01/02/03, LB-04, REG-KA-01, SCHED-CHECK-01 and the M1 landbase/growth verbs
BD-350	title	in `fforest-market::regime::{slate, rows}`	in `fforest-market::regime::{slate, rows}` (M1)	audit A4: GATE-SCHED-CHECK-01 is an M1 gate, so its inputs are M1 work in fforest-market before the schedule unlock
BD-351	title	`RowCheckReceipt`	`RowCheckReceipt` (M1)	audit A4: as BD-350
BD-352	title	with hard legal rows	with hard legal rows (M1)	audit A4: as BD-350
BD-353	title	`ExactEnumeration` bounds	`ExactEnumeration` bounds (M1)	audit A4: as BD-350
BD-354	title	separability certificate (G-SEP-1)	separability certificate (G-SEP-1) (M1)	audit A4: as BD-350
BD-360	title	known answers: run and record	known answers: run and record (M1)	audit A4: as BD-350
```

### A5 (high). Seven gates are recorded twice at the same milestone

§40.1 forbids a second run without a registered reason. For each double, one bead keeps the record. The other
becomes one of three things:
- a match record that cites the first record's digest and re-runs only with a registered reason, which is the
  pattern BD-340 already uses for GATE-SEAL-01;
- a self-check that files no record;
- a deleted row.

| Gate | Milestone | Beads | Record stays in | The other bead |
|---|---|---|---|---|
| GATE-GYM-KA-01 | M1 | BD-250 (WP-07), BD-343 (WP-10) | BD-250 (BD-269 claims it) | BD-343 becomes a build-match record |
| GATE-GYM-PX-01 | M1 | BD-253, BD-344 | BD-253 | BD-344 freezes the wedge applicability list and files a match record |
| GATE-GYM-BASE-01 | M1 | BD-258, BD-338 | BD-338: the wedge slate is frozen there, and BD-349 cites "GATE-GYM-BASE-01 (wedge)" | BD-258 becomes a harness self-check; BD-269 stops claiming BASE-01 |
| GATE-AGENT-01, CLI arm | M1 | BD-322 (WP-09, after its own exit), BD-346 (WP-10) | BD-346: it is under BD-349, and BD-329's title says WP-09 only defines the battery | BD-322 is deleted; its KILL-SURF-ERGO entry moves into BD-346 |
| GATE-FCST-03 | M3 | BD-437 (beads_LEAD.tsv, orphan), BD-495 (WP-15) | BD-495, which BD-499 already depends on; it takes over BD-437's detail | BD-437 is deleted |
| GATE-AGENT-01 and GATE-PARITY-01, MCP arms | M3 | BD-323 (WP-09, orphan), BD-496 and BD-497 (WP-15) | BD-496 and BD-497 | BD-323 is deleted; BD-497 already checks the MCP list against the registry, and BD-323's two-family target moves into BD-496 |

GATE-SEAL-01 at M1 is not a double: BD-340 cites BD-252's record and re-runs only if the host differs.

- `beads_LEAD.tsv`: delete the row `BD-437` (duplicate GATE-FCST-03 record; its detail moves into BD-495, which BD-499 already depends on).
- `beads_WP-09.tsv`: delete the row `BD-322` (duplicate M1 GATE-AGENT-01 CLI-arm record (BD-346 records it; KILL-SURF-ERGO moves there)).
- `beads_WP-09.tsv`: delete the row `BD-323` (duplicate M3 AGENT-01/PARITY-01 MCP-arm records (BD-496 and BD-497 record them)).

```tsv
BD-343	title	*	§27.20 GATE-GYM-KA-01 build match on the M1 wedge release build (the record is BD-250)	audit A5: one record per gate per milestone; BD-340's host-match pattern
BD-343	done_when	*	A build-match record cites BD-250's GATE-GYM-KA-01 record digest and shows the same KA-1…KA-12 fixture digests and BitwisePortable class on x86_64-linux and aarch64-darwin from the wedge release build; if the build changes any KA digest, a re-run with a registered reason (§40.1) is filed instead; the record cites the GATE-REG-KA-01 record (BD-185).	audit A5: as above
BD-344	title	*	§27.20 GATE-GYM-PX-01 applicability on the wedge slate, matched to BD-253's record (M1)	audit A5: one record per gate per milestone
BD-344	done_when	*	Applicability list frozen with the slate (PX-10 and PX-19 excluded by milestone); a match record cites BD-253's GATE-GYM-PX-01 record digest and shows every applicable PX in its fixture set on the same sealer host; a PX applicable to the wedge but absent from that set runs as a re-run with a registered reason (§40.1); BET-GYM-2 (PX-07 refused in ≥ 90%) outcome and the KILL-GYM-PX checkpoint logged from the record.	audit A5: as above
BD-258	title	*	§27.20 GATE-GYM-BASE-01 harness and slate self-check (the record is BD-338, on the frozen wedge slate)	audit A5: BD-349 cites the wedge BASE-01 record
BD-258	done_when	*	The baseline harness runs BL-0…BL-7 and NC-2 on 2 planted fixture worlds with known orderings and reproduces them; slate and harness digests handed to WP-10; no gate record and no counted campaign (GATE-GYM-BASE-01 is recorded once, by BD-338).	audit A5: as above
BD-269	done_when	PAIR-01, BASE-01, RESTORE-01	PAIR-01, RESTORE-01	audit A5: BASE-01 is recorded by BD-338
BD-329	done_when	(the live CLI arm is BD-322)	(the M1 CLI arm is recorded by BD-346; the M3 arms by BD-496 and BD-497)	audit A5: BD-322 and BD-323 retire
BD-346	done_when	every completion replays from its receipts.	every completion replays from its receipts; KILL-SURF-ERGO state recorded in a decision entry from the bare-surface and raw-tables lifts with intervals.	audit A5: absorbs BD-322's kill check (KILL-SURF-ERGO is an M1 kill)
BD-496	done_when	with bare-surface and raw-table controls reported.	with bare-surface and raw-table controls reported; at least 2 model families pass (TARGET) or the shortfall is recorded.	audit A5: absorbs BD-323's family target
BD-495	done_when	*	gates/GATE-FCST-03.toml record: the auction lane (WA DNR trust sales, BCTS tenders) holds at least the anytime-valid, Kish-adjusted n_req resolutions with cluster ids for δ = 0.2, with n_eff, the e-value and the registered threshold digest; `fforest resolver report --lane auction --json` attached; on failure KILL-FCST-2 is a decision entry naming its fallback (appraisal-conditional lane, or the lane closes).	audit A5: absorbs BD-437 (deleted from beads_LEAD.tsv); BD-495 is already under BD-499
```

### A6 (high). GATE-DATA-03 is an M1 gate inside the M0 chain, and half of it has no bead

- BD-111 runs "GATE-DATA-03a": corpus quarantine, EVALID and vintage. P5B §33.10 defines a single gate, GATE-DATA-03,
  and it also requires two more clauses:
  - the oracle-lane Landbase (WP-04);
  - the FVS-SN-Surrogate check against FVS-SN (WP-05).

  No bead runs those two clauses.
- BD-119 (the WP-03 exit) depends on BD-111. So the WP-03 exit, the oracle lane (BD-130), GATE-WEDGE-01 (BD-331) and
  the M0 freeze all wait on a gate that P7 places at M1.
- This is the graph's only milestone-order root, with 11 edges downstream.

**Fix.**
- Use the one gate id.
- Take BD-111 out of the WP-03 exit and put it under the M1 exit, after BD-149 and BD-189.
- Add the two missing clauses.

```tsv
BD-119	depends	BD-111	BD-110	audit A6: removes BD-111 (BD-110 is already a dep): an M1 gate no longer holds the WP-03 exit
BD-119	done_when	GATE-DATA-02, GATE-DATA-03a, and	GATE-DATA-02 and	audit A6: DATA-03 moves to the M1 exit
BD-111	title	GATE-DATA-03a (MVC-0 quarantine, EVALID, and vintage audit)	GATE-DATA-03 (M1: MVC-0 quarantine, EVALID, vintage audit, oracle-lane Landbase, FVS-SN-Surrogate check)	audit A6: one gate id, as in P5B §33.10 and P7 §40.3
BD-111	depends+	-	BD-149,BD-189	audit A6: the full gate needs the oracle-lane Landbase and the surrogate
BD-111	done_when	OutcomeVintageRule bound on all streams;	OutcomeVintageRule bound on all streams; the record cites the oracle-lane MVC-0 Landbase digest (BD-149) and `FVS-SN-Surrogate@digest` agreeing with the offline FVS-SN subprocess within the pre-registered MAE/bias band on the held-out action grid (P5B §33.10, ADJ X4 #8);	audit A6: the two P5B clauses BD-111 lacked
```

### A7 (high). The critical path fits month 6 only at ≤ 3.8 agent-days per bead, and the dated M0 items need smaller beads still

| Chain end | Date | Before: beads, work beads | Before: most agent-days per bead | After all fixes | After: most agent-days per bead | Day reached at 3 agent-days per bead (before → after) |
|---|---|---|---|---|---|---|
| Week-1 mirror (BD-099 before; BD-115 raw capture after) | day 7 | 28, 26 | 0.27 | 2, 2 | 3.50 | 78 → 6 |
| Mirror in CAS (BD-114) | — | — | — | 23, 22 | — | → 66 |
| GATE-WEDGE-01 (BD-331) | day 21 (week 3) | 35, 32 | 0.66 | 24, 23 | 0.91 | 96 → 69 |
| Oracle-lane Landbase (BD-131) | day 61 (month 2) | 36, 33 | 1.85 | 28, 26 | 2.35 | 99 → 78 |
| GATE-GROW-ORACLE-01 (BD-156) | day 61 | 28, 26 | 2.35 | 27, 25 | 2.44 | 78 → 75 |
| GATE-GROW-RECOVER-01 (BD-168) | day 61 | 29, 27 | 2.26 | 28, 26 | 2.35 | 81 → 78 |
| GATE-GROW-SBC-01 (BD-162) | day 91 | 40, 36 | 2.53 | 32, 29 | 3.14 | 108 → 87 |
| M0 freeze (BD-330) | day 91 | 39, 34 | 2.68 | 36, 32 | 2.84 | 102 → 96 |
| M1 exit (BD-349) | day 182 | 61, 53 | 3.43 | 55, 48 | 3.79 | 159 → 144 |
| M2 exit (BD-348, new) | day 365 | — | — | 69, 59 | 6.19 | → 177 |

The README sizes a bead at 1 to 5 agent-days.
- At the 3-day midpoint, seven dated items miss before the fixes. After them, five still miss: GATE-WEDGE-01's
  week 3 (fix 4), the three month-2 items (fix 5) and the M0 freeze, by five days.
- At 5 agent-days per bead the M1 chain lands on day 265 before the fixes and day 240 after, two months late either
  way.

The M1 chain goes through these packages (bead count in brackets):
- before: WP-00 (8) → WP-14 lifts (3) → WP-01 (11) → WP-03 (12) → WP-04 (4) → WP-05 (4) → WP-06 (3) → WP-07 (8) →
  WP-10 (8);
- after: WP-00 (8) → WP-14 lifts (3) → WP-01 (11) → WP-02 (7) → WP-08 (7) → WP-06 (3) → WP-07 (8) → WP-10 (8).

**Causes and fixes.**
1. **WP-03 waits for the whole WP-01 freeze.** BD-090 and BD-091 depend on BD-059, and so does BD-061 (FMT-CAS-1,
   which the mirror engine needs). §41.2 says WP-03 waits only on "the WP-01 types".
   - Name BD-030 (`fforest-core::ids`) an interface bead.
   - On those three beads, swap BD-059 for BD-030.
   - The WP-03 writer should confirm that BD-090 needs nothing beyond ids.
2. **Two beads wait for the whole WP-03 exit.** The oracle lane (BD-130) and GATE-WEDGE-01 (BD-331) wait on BD-119,
   including GATE-DATA-03 and the kill drills, but they need only the snapshots.
   - Add sub-exit BD-114: the snapshots in CAS behind GATE-DATA-01. Name it an interface bead.
   - On both beads, swap BD-119 for BD-114.
   - Dropping GATE-DATA-01 from BD-114 would not shorten the Landbase chain, so the firewall stays in front.
3. **"Week-1" can't mean CAS ingestion.** Even after fixes 1 and 2 the mirror is 22 work beads deep. The part that
   can't wait is downloading the at-risk federal series.
   - Add BD-115: a raw capture with a SHA-256 manifest in week 1, outside every Cargo graph, like the oracle-lane
     recipe.
   - BD-099, BD-102 and BD-103 then ingest those bytes by hash.
   - Change the wording in P7 §40.2 and §41.2 (E3, E4).
4. **GATE-WEDGE-01 "week 3" stays out of reach.** The date is in BD-331's title and in P01's BET-5, and the chain is
   still 23 work beads. Retitle it "within two weeks of BD-114": about day 69 at 3 agent-days per bead, inside month
   3.
5. **The month-2 items.** These are the oracle-lane Landbase, GATE-GROW-ORACLE-01 and GATE-GROW-RECOVER-01. Even
   after the cuts they need ≤ 2.35 to 2.44 agent-days per bead, and edges alone can't fix that. It is an owner
   decision (E5): either keep month 2 and hold those chains' beads to 2 agent-days each, or restate them as month 3.

After these fixes the M0 freeze binds hardest: day 96 at 3 agent-days per bead, against day 91. The next lever is
WP-01's serial chain of 11 beads, BD-030 → … → BD-059. Every dependency there that isn't real costs both milestones a
bead's duration, so the WP-01 writer should confirm each one.

```tsv
BD-114	WP-03	§33.8 Week-1 mirror sub-exit: FIADB, TTPT/LDAF and federal snapshots in CAS behind GATE-DATA-01 (named interface bead)	BD-099,BD-101,BD-102,BD-103,BD-104,BD-109	The BD-098 verifier re-hashes every Week-1 snapshot against its CAS digest with 0 mismatches, and the GATE-DATA-01 record (BD-109) is cited; the snapshot digest list is committed for BD-130 (oracle lane) and BD-331 (GATE-WEDGE-01).
BD-115	WP-03	§33.8 Week-1 raw capture of at-risk federal downloads with a SHA-256 manifest, no parsing (outside every Cargo graph)	BD-001	An owner-run script outside every Cargo graph (as the oracle-lane recipe, ADR-LB-03) downloads the Week-1 source list and writes a manifest of URL, retrieval time, byte length and SHA-256 per file in week 1; nothing is parsed or read by a kernel; BD-099, BD-102 and BD-103 ingest these bytes by hash.
```

```tsv
BD-061	depends	BD-059	BD-030	audit A7: FMT-CAS-1 needs Digest32, not the whole WP-01 freeze
BD-090	depends	BD-059	BD-030	audit A7: §41.2: WP-03 waits on the WP-01 types, not the WP-01 exit (writer to confirm)
BD-091	depends	BD-059	BD-030	audit A7: as BD-090
BD-130	depends	BD-119	BD-114	audit A7: the oracle lane needs the Week-1 snapshots, not GATE-DATA-03 or the kill drills
BD-331	depends	BD-119	BD-114	audit A7: GATE-WEDGE-01 counts FIADB clusters and TTPT issues
BD-331	title	(M0, week 3)	(M0, within two weeks of BD-114)	audit A7: week 3 is 23 work beads deep even after these cuts (needs ≤ 0.91 agent-days per bead)
BD-119	depends+	-	BD-113,BD-114	audit A7: WP-03 exit covers the new gate and sub-exit beads
BD-099	depends+	-	BD-115	audit A7: the CAS mirror ingests the week-1 raw capture by hash
BD-102	depends+	-	BD-115	audit A7: as BD-099 (at-risk federal series)
BD-103	depends+	-	BD-115	audit A7: as BD-099 (TTPT, LDAF)
```

### A8 (medium). GATE-MKT-02 (M3) can only be recorded after the M3 exit

BD-526 (WP-16) is titled "(M4)" and depends on BD-499, so the M3 exit cannot include it. P7 §40.5 and P3B §19.13 both
put the gate at M3. It needs only the campaign (BD-439) and the registered n_req.

**Fix.**
- Swap BD-499 for BD-439. BD-439 is already a dependency, so this removes the edge to the M3 exit.
- Retitle the bead M3.
- Make BD-499 depend on BD-526.

BD-529 can keep listing GATE-MKT-02, since its list is cumulative.

```tsv
BD-526	depends	BD-499	BD-439	audit A8: removes BD-499: the count needs the campaign and the registered n_req, not the M3 exit
BD-526	title	(M4)	(M3)	audit A8: P7 §40.5 and P3B §19.13
BD-499	depends+	-	BD-348,BD-526	audit A8: M3 closes after M2 (as BD-349 waits on BD-330) and records GATE-MKT-02
```

### A9 (medium). GATE-REVIEW-01 is M2 in P7 but an M3 bead

BD-416 is titled "(M3, Sim)" and nothing depends on it. P7 §40.4 lists both GATE-REVIEW-01 and KILL-AUTH-RATIFY,
which BD-416 evaluates, at M2.

**Fix.** Retitle BD-416 M2; BD-348 depends on it (A2). If M3 is right instead, move the gate and the kill to §40.5
and make BD-499 depend on BD-416.

```tsv
BD-416	title	(M3, Sim)	(M2, Sim)	audit A9: P7 §40.4 lists GATE-REVIEW-01 and KILL-AUTH-RATIFY at M2
```

### A10 (medium). My own files: applied

`beads_WP-06.tsv` went from 34 to 37 rows. `beads_WP-11m.tsv` is unchanged.

**New beads.**
- **BD-226, the WP-06 M2 sub-exit.** It depends on BD-210 to BD-215 and BD-220 to BD-225: GATE-DEC-01 to 03,
  KILL-WOOD-2, the M2 crate moves, the contract forms, roads and comps, and the decision-card types. BD-348 depends on
  it. The D-12 chain BD-216 to BD-219 and BD-227 are post-exit by design.
- **BD-207, a growth adapter.** It maps WP-05 tree lists to the stem inputs of the bucking DP and sits under BD-229.

**Changed beads.**
- **BD-214 is split.**
  - BD-214 keeps KILL-WOOD-2 (M2) and now depends on BD-195 and BD-210. It drops BD-269 and BD-389, which only
    KILL-WOOD-1 needed, so the M2 kill no longer waits on M3 work.
  - KILL-WOOD-1 (M3) moves to the new BD-227.
- **BD-192 no longer depends on the WP-05 exit.** BD-207 now carries that dependency, which removes a WP-05 → WP-06
  hand-off; §41.2 has WP-05 to WP-09 running in parallel.
- **BD-202 and BD-205: known answers fixed.**
  - KA-1a's LEV is the exact rational (2,150 − 300·1.05²⁸)/(1.05²⁸ − 1) = +$333.53/ac, or −$366.47/ac with the carry.
  - −$263.15/ac is KA-1b thinned with the carry (P3A §15.1), not a separate FS-1 LEV.
  - The old text asked an exact-rational test to equal the rounded 333.5, which would fail.
- **BD-229's done_when** now names BD-207 and the post-exit set.

**Check.** On the real files, after my edits and before the lead's fixes, `assemble_beads.py` then `gen_beads.py`
report 478 beads, 0 cycles and 0 unknown dependencies. BD-226 will have no dependent until BD-348 exists.

### A11 (low). One exit bead names no file or command evidence

I checked all 17 WP exits and BD-330. BD-189 says only "Gate records … filed".

```tsv
BD-189	done_when	all WP-05 unit tests green.	all WP-05 unit tests green; `xtask check-close-reasons` passes over every WP-05 bead close.	audit A11: the only exit bead naming no file or command evidence
```

### A12 (low). README rules the graph already relies on

- **R1, interface table.** Add these rows:

```text
| BD-030 | `fforest-core::ids`: `Digest32`, `ClaimId`, editions | FMT-CAS-1 (BD-061) and the ingest closure (BD-090, BD-091) need ids, not the whole WP-01 freeze |
| BD-114 | Week-1 mirror sub-exit: snapshots in CAS behind GATE-DATA-01 | the oracle lane (BD-130) and GATE-WEDGE-01 (BD-331) need the snapshots, not GATE-DATA-03 or the kill drills |
```

- **R2, exit table.** In the WP-10 row, change `BD-349 "M1 exit: Analog-SabinePine-01 closed loop"` to
  `BD-349 "M1 exit: Analog-SabinePine-01 closed loop"; also BD-330 (M0 freeze) and BD-348 (M2 exit)`.
- **R3, row rules.** Lead patches already make milestone closers depend on other WPs' internal beads (BD-349 on BD-056
  to BD-296; BD-330 on BD-500), and this audit adds more. Yet the README and §41.2 still say a bead "never depends on
  an internal bead". Add:
  "Milestone closers (BD-330, BD-349, BD-348, BD-499, BD-529) may also depend on any WP's post-exit gate beads and
  sub-exits; no other bead depends on another WP's internal bead." Make the same exception in P7 §41.2's parallelism
  rules.
- **R4, row rules.** Add: "One gate record per gate per milestone. A bead that needs the gate on another host or build
  files a match record citing that record's digest, or a re-run with a registered reason (§40.1)."
- **R5, record location (lead to choose).** P7 §40.1 puts records in `registries/gates.toml`, but 14 beads say
  `docs/delivery/` and 4 say `gates/…toml`. Proposed rule: "A gate record is an FMT-GATE-1 file indexed in
  `registries/gates.toml`; `docs/delivery/` holds narrative only."

### A13 (low). Plan text to align (P7 and P3B)

- **E1, P7 §40.4.**
  - Old: `| Cards and worker | GATE-CARD-01b, GATE-WORKER-01, GATE-FSIM-01 |`
  - New: `| Cards and worker | GATE-CARD-01b, GATE-WORKER-01. GATE-FSIM-01 (simbridge admission) is M4 earliest (P5A §30) and is not an exit gate |`
- **E2, P7 §40.3.**
  - Old: `T* = 28, LEV $333.5/ac without carry, −$366.5/ac with a $35/ac/yr carry`
  - New: `T* = 28, LEV $333.53/ac without carry, −$366.47/ac with a $35/ac/yr carry (to the cent; gates compare exact rationals, P3A §15.1)`
  - P4, P6 and Appendix D also print 333.5 / −366.5. That is fine as a rounded display, as long as every gate
    compares the exact rational.
- **E3, P7 §40.2 deliverables.**
  - Old: `- The Week-1 federal mirrors behind the licence and confidentiality firewall (WP-03).`
  - New: `- The Week-1 raw capture of at-risk federal downloads (BD-115, week 1), then the mirrors in CAS behind the licence and confidentiality firewall (BD-114, WP-03).`
- **E4, P7 §41.2 item 2.**
  - Old: `WP-03 and WP-04 start in week 1. They wait only on the WP-00 exit and the WP-01 types;`
  - New: `WP-03 and WP-04 start once the WP-00 exit and BD-030 (fforest-core::ids) close, about day 33 at 3 agent-days per bead; only the raw capture (BD-115) runs in week 1. They wait only on the WP-00 exit and BD-030;`
- **E5, P7 §40.2 (owner decision).**
  - Old: `oracle-lane Landbase built by external preprocessing by month 2 (WP-04)`
  - New: `oracle-lane Landbase built by external preprocessing by month 3 (WP-04)`
  - The same date appears in GATE-DATA-03 (P5B §33.10, ADJ X4 #7). GATE-GROW-ORACLE-01 and GATE-GROW-RECOVER-01 are
    titled "(M0, month 2)" in BD-156 and BD-168. Keep month 2 only if the beads on those chains stay at or under
    2.35 agent-days each.
- **E6, P7 kill tables.** P3B's kills are missing from §40.
  - §40.3 (M1): `| KILL-MKT-1 | every Layer-2 family is contradicted by GATE-MKT-03 | exogenous price shocks with stress bounds |`
  - §40.4 (M2): `| KILL-WOOD-2 | an elicited wider logging-cost prior, labelled ASSUMED |`
  - §40.4 (M2): `| KILL-MILL-1 | the empirical kiln envelope stays the only kiln model |` (it goes with GATE-MILL-02's milestone, E7)
  - §40.5: `KILL-WOOD-1: the fixed sort table, with DP as oracle. KILL-MILL-2: synthetic analog mills, no named-mill statement.`
  - Once these are in §40.5, BD-499 should also depend on BD-227 and BD-378.
- **E7, GATE-MILL-02 (owner decision).**
  - The conflict: P7 puts the gate at M2. P3B §18.13 says "M3+, after OPEN-MILL-1", and KILL-MILL-1 fires only if no
    held-out charges exist "by M3". BD-377 follows P7, so if no charges exist at month 12, KILL-MILL-1 fires one
    milestone early.
  - If the answer is M3:
    - In my file, swap BD-379's dependency BD-377 for BD-376.
    - Make BD-499 depend on BD-377 (milestone-closer exception, R3).
    - In BD-389's done_when, change `GATE-MILL-01..03` to `GATE-MILL-01 and GATE-MILL-03`.
- **P3B (my file, not edited).** I held these edits because this round opened only the two TSVs:
  - lines 770, 789–790 and 920–921 use 333.5 / −366.5;
  - line 764 calls −263.15 "FS-1 LEV", when it is KA-1b thinned with the carry.

  Say the word and I'll apply them.

## Orphans left after the fixes (post-exit by design)

| Bead | What it is | Why it is post-exit |
|---|---|---|
| BD-219 | GATE-WOOD-03 | Runs only after GATE-WOOD-05 passes (D-12); it is not a §40 exit gate |
| BD-227 | KILL-WOOD-1 (M3) | No §40 kill table lists it yet (E6) |
| BD-378 | KILL-MILL-2 (M3) | No §40 kill table lists it yet (E6) |
| BD-417 | KILL-AUTH-DECOMP and BET-AUTH-3 (M3) | Not in §40 |
| BD-468 | P5b wood char card (M3, UA-FSIM-7) | Upstream-paced, like the rest of WP-14 |

## Checked and clean

- **Crate unlocks (§31.4, §40.4).** No bead needed at M0 or M1 creates or uses a crate unlocked at M2 or later. The
  only mentions are planted negative fixtures (BD-004, BD-020, BD-023) and a module-boundary rule for the later
  splits (BD-150).
- **Later exits.** No bead needed at M1 depends on BD-389, BD-419, BD-439 or BD-469.
- **Aliases.** Each holds one record:
  - GATE-GYM-RESTORE-01 and GATE-GYM-NULL-01 resolve to GATE-CAL-01 and 02 (BD-293, BD-294);
  - GATE-FIELD-04 resolves to GATE-EFFECT-01 (BD-412; BD-493 files none of its own);
  - GATE-DEC-04 resolves to GATE-ACCT-02 (BD-517; BD-518 is the lint).
