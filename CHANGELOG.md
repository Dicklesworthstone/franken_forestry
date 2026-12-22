# Changelog

All notable changes to FrankenForestry are recorded here. Early entries cover the planning stage (R0–R9 and B0–B3);
subsequent entries track implementation commits on `main` (there are no versioned releases yet).

## Scope and method

- **Scope window:** from the first deep-research prompt (2026-11-25) to the first public commit (2026-11-29).
- **Versions:** there are no git tags and no GitHub Releases. The plan calls itself `version 1.0-draft` (§0.1). The
  timeline below is organised by planning phase: R0 drafting, review rounds R1–R9, then bead phases B0–B3.
- **Evidence:** the work was done before the repository was put under git, so there are no commits to link for it.
  Each entry links to the files that record it instead:
  - the operator log, [`planning/STATE.md`](planning/STATE.md);
  - the per-round rules, integrations, validation probes and steady-state reports in
    [`planning/reviews/`](planning/reviews);
  - the frozen plan after each round, in [`planning/snapshots/`](planning/snapshots);
  - the bead-conversion records in [`planning/beads/`](planning/beads).
- **From the first commit on,** history is git history. Later entries link to commits.

## Version Timeline

| Phase | Date (2026) | Plan state | Evidence |
|---|---|---|---|
| Unreleased | 2026-11-29 → | B3 decisions folded into beads; B4–B6 polish pending | [`B3_DECISIONS.md`](planning/beads/B3_DECISIONS.md) |
| First public commit | 2026-11-29 | 15,953-line plan; 645 br issues | [`e06c440`](https://github.com/Dicklesworthstone/franken_forestry/commit/e06c44026feb9a7237bc3c55cb7b259ef6a82ebe) |
| B3 lane elaboration and decisions | 11-29 | 1,414 decision requests ruled on, folded into plan and beads | [`planning/beads/br_lanes/`](planning/beads/br_lanes) |
| B2 br import | 11-29 | 639 issues, 1,983 blocking edges, exact fidelity | [`BR_CONVERSION_PLAN.md`](planning/beads/BR_CONVERSION_PLAN.md) |
| B0 freeze | 11-29 | plan_final = plan after R9 (14,575 lines) | [`plan_final.md`](planning/snapshots/plan_final.md) |
| R9 cross-part seams | 11-28 → 11-29 | 23 seams closed (rules D0–D14) | [`R9_RULES.md`](planning/reviews/R9_RULES.md) |
| R8 semantic seams | 11-28 | word churn 0.015 (steady) | [`VALIDATION_PROBE_R8.md`](planning/reviews/VALIDATION_PROBE_R8.md), [`plan_after_R8.md`](planning/snapshots/plan_after_R8.md) |
| R7 deterministic sweep | 11-28 | 602 beads, 1,900 edges; trial br import exact | [`VALIDATION_PROBE_R7.md`](planning/reviews/VALIDATION_PROBE_R7.md), [`plan_after_R7.md`](planning/snapshots/plan_after_R7.md) |
| R6 external deep review | 11-28 | 101 review items applied or ruled on | [`AGREEMENT_FINAL.md`](planning/reviews/AGREEMENT_FINAL.md) |
| R5 narrow fix lanes | 11-28 | structural defect classes fixed | [`R5_RULES.md`](planning/reviews/R5_RULES.md), [`plan_after_R5.md`](planning/snapshots/plan_after_R5.md) |
| R4 dedupe and full review | 11-28 | line churn 0.378 (structural) | [`STEADY_STATE_R4.md`](planning/reviews/STEADY_STATE_R4.md), [`plan_after_R4.md`](planning/snapshots/plan_after_R4.md) |
| R3 coverage round | 11-28 | line churn 0.266 | [`STEADY_STATE_R3.md`](planning/reviews/STEADY_STATE_R3.md), [`plan_after_R3.md`](planning/snapshots/plan_after_R3.md) |
| R2 integration | 11-28 | verb map applied (261 rewrites) | [`R2_RULES.md`](planning/reviews/R2_RULES.md), [`plan_after_R2.md`](planning/snapshots/plan_after_R2.md) |
| R1 first review | 11-27 | all parts integrated | [`R1_lead_integration.md`](planning/reviews/R1_lead_integration.md) |
| R0 evidence and drafting | 11-25 → 11-27 | evidence base, investigations, spine, parts | [`MOR_CASE.md`](MOR_CASE.md), [`PLAN_SPINE.md`](planning/PLAN_SPINE.md) |

## Unreleased

### Retry a forecast resolution without duplicating it (2026-12-13)

Backfilled releases now preserve the original scored record. A newly
discovered revision gets its own number even if it was published before
another recorded revision. Reimporting identical publisher bytes under
a different snapshot ID leaves the outcome unchanged.

Resolution previews now check the same outcome rows as commits. A row
from outside the mirror role or measuring another quantity, method or
basis returns 256 before either journal changes. Retrying
a withdrawn or unobservable outcome keeps the original record. A scored
revision clears the due list entry. When several revisions arrive together,
each outcome claim now records its own journal position. Missing resolution
data returns 218 so a damaged store cannot silently reopen a settled question.

### Retry a forecast by question ID (2026-12-13)

`forecast register` no longer rewrites the legacy question catalogue
after committing. This prevents a cache write error from making a
successful registration look like a failure. The library can recover
the question by ID without a caller-supplied catalogue. Previews and
commits reject conflicting question bytes. Bootstrap import checks
question bindings before its first batch.

An omitted question map no longer skips the publication cutoff for
known questions. If an earlier release cannot be checked, registration
refuses with 218. A duplicate import also checks the stored publisher
file before returning or requesting a witness.

Bootstrap import and forecast eligibility now check the files behind
the input list. Two releases with identical bytes before registration
make that input ambiguous. A later copy leaves the original choice intact.

### Use one timber price at harvest and at the horizon (2026-12-13)

`forest_stand --value` and `--compare-ownership` now accept
`--shared-price-range` to vary both quotes for one product together.
The stand pricing API also checks the original settlement before a
trial price can hide an overflow.

### Find the price that changes a property comparison (2026-12-13)

`forest_stand --compare-ownership` can now vary one harvest or
closing stock quote across every stand. It reports price intervals,
ties and the difference in total property cents at each endpoint.
The market API rejects a repeated projection column across stands
and accepts equivalent prices and marks listed in different orders.
The example prints help and rejects unknown flags before creating files.

### Compare two regimes across a Sim ownership (2026-12-13)

The `forest_stand` example can now create two stocked stands and
compare thinning with holding across both. `--compare-ownership`
reports each stand's dated payments, closing stock and validity,
plus the area-weighted present value of each option in total cents.
`forest growth project` exposes unpriced activities and `forest inventory
show` includes each stand's opening identity.

### Standing timber by product in Sim (2026-12-13)

`forest inventory show --quantity vol` reports the same opening product
mix as the compiler. The [standing timber example](docs/guide/stands-and-property.md#what-is-the-standing-timber-worth-at-my-prices)
uses your quotes to calculate cents per acre for a stand or total cents
for a fully covered ownership.

### Ownership inventory in Sim (2026-12-13)

`forest inventory show --ownership` now reports [area coverage and inventory
totals](docs/guide/stands-and-property.md#how-much-timber-is-on-the-mapped-stands). A missing opening
withholds the combined result. An empty measured stand contributes its area
to the per-acre average. The command rejects overlapping stands.

### Reuse a measured cruise in Sim (2026-12-12)

Submit [cruise points](docs/guide/cruise-and-timing.md#open-a-sim-stand-from-a-measured-cruise)
once with `forest inventory assimilate`. A stand can now use the returned
record and its cohort year to show inventory, project growth and compile a
regime. The CLI still accepts digest-only submissions and existing stands
that include their own points.

### Stored pine at pickup (2026-12-12)

Add `--pine-degrade` to a [return trip](docs/guide/policies-and-episodes.md#what-if-stored-pine-loses-value)
to see how time at the landing changes the price and the harvest decision.
Only the return deliveries use the adjusted price. Downgraded wood without
a salvage market and expired wood stay in inventory.

### A second pickup for stranded timber (2026-12-12)

The [fleet example](docs/guide/policies-and-episodes.md#what-if-the-trucks-come-back) can now
collect unsold wood with `--return`. A later shift starts with the previous
balance. New deliveries have their own invoices and payment dates, so the
comparison can show what waiting costs at the supplied discount rate.

### Truck capacity and harvest receipts (2026-12-12)

The [episode example](docs/guide/policies-and-episodes.md#can-the-trucks-deliver-the-whole-cut)
now accepts `--fleet`. A single shift limits how much of the two lots reaches
the mill. Only accepted loads earn an invoice. Unshipped wood keeps its
original cut date, and the comparison withholds a winner while that wood
has no assigned value. The example keeps freight costs fixed.

### Comparing saved Sim stands (2026-12-12)

The [stand example](docs/guide/cruise-and-timing.md#what-is-the-remaining-stand-worth) can value the
timber each prescription leaves standing. Supply separate closing quotes and
a non-timber residual, or keep using fixed values keyed by column. Closing
inventory affects terminal value once. It generates no harvest payment.
`--stock-price-range` varies the closing quote and `--price-range` varies
the harvest quote. Both report ties and changes of preference in whole cents.

On replay, `forest regime explain` checks the saved volume balances against
each other and the production summary before the example uses them. Prices
and growth assumptions in the example are synthetic.

### WP-00 gate records and the asupersync admission rows (2026-12-02 → 2026-12-03)

**The five WP-00 gate runs are recorded and closed.** Under the owner's "record now, dsr later" ruling, each M0 run
was recorded on the registered host `mac-arm64-01` by an xtask built locally (the owner-approved exception to rch),
verified with `xtask gate verify`, and closed by `gate=`:
- GATE-SCOPE-01 (BD-023, [`e9fae31`](https://github.com/Dicklesworthstone/franken_forestry/commit/e9fae31));
- GATE-LAYER-01 (BD-024, [`9975b0a`](https://github.com/Dicklesworthstone/franken_forestry/commit/9975b0a));
- GATE-CONTRACT-01 (BD-025) and GATE-REG-01 (BD-026), both in
  [`0a02edc`](https://github.com/Dicklesworthstone/franken_forestry/commit/0a02edc);
- GATE-SUB-02 (BD-027).

`xtask gate closure --milestone M0` reports all five closed by `Pass`. Two owner rulings went with BD-026:
- the latest record of a (gate, milestone, scope) decides, as BD-007's closure code already did; the test
  `later_record_decides` covers it;
- a Fail with a fired kill stays open until BD-733 can verify a fallback.

When a check writes no measurement document, the recorder's refusal now quotes the tail of the check's stderr
([`56401e2`](https://github.com/Dicklesworthstone/franken_forestry/commit/56401e2)). The first GATE-CONTRACT-01
attempt had failed with no explanation.

**§31.5 amendment.** `fforest-market::market::basket` is ordered after `woodflow` (owner amendment, 2026-12-02;
[`548afca`](https://github.com/Dicklesworthstone/franken_forestry/commit/548afca)). The order is now `market <
contracts < woodflow < market::basket`, so check-layers is clean on main.

**asupersync 0.7.0 admission rows (BD-077).** asupersync reached main through `fforest-runtime` without its
admission rows. [`041804d`](https://github.com/Dicklesworthstone/franken_forestry/commit/041804d) adds:
- nine `[[bans.skip]]` rows in `deny.toml`, each with the shortest metadata path and a retire rule;
- the rider admitted by name;
- FF-AS-00's resolved features;
- an `[[archive_licence]]` row binding the `.crate` checksum and the LICENSE member to the upstream tag.

check-deny, check-licences and check-runtime-ids pass again. Still open on BD-077: the GATE-SUB-01 record and
FF-AS-00 moving to `admitted`. Tests that pinned the old zero-dependency tree were updated
([`78e241e`](https://github.com/Dicklesworthstone/franken_forestry/commit/78e241e)).

**`xtask ci verify-receipt` re-derives the xtask digest (BD-021).** xtask is built by a canonical recipe, and
verify-receipt rebuilds it at each commit to check the receipt's SHA-256
([`75026cb`](https://github.com/Dicklesworthstone/franken_forestry/commit/75026cb)). That commit's message has a
literal `VALIDATION_PLACEHOLDER` line; the BD-021 bead records what was validated (the xtask unit tests) and what
was not (its `xtask_ci.sh` e2e, which rch has not admitted). BD-021 stays open for the owner items:
a second Apple Silicon host and the dsr entry. By owner ruling, BD-029, BD-030 and BD-120 no longer wait on it once
its code is green, and BD-330 (the M0 freeze) does.

**check-lifts and the build runner.** An rch refusal on the workstation was reported as FFOREST-REF-519 LiftDrift.
Under `xtask gate record` that would have recorded an infrastructure failure as a Fail. Now any cargo exit other than
0 or 101, or a signal, is unchecked (exit 5). A lib-test executable that the runner built on a worker falls back to
`cargo test` (code in [`589241f`](https://github.com/Dicklesworthstone/franken_forestry/commit/589241f), tests in
[`e7c2820`](https://github.com/Dicklesworthstone/franken_forestry/commit/e7c2820)). Four clippy `-D warnings`
errors on main were fixed without behaviour change
([`6f477ba`](https://github.com/Dicklesworthstone/franken_forestry/commit/6f477ba)).

**GATE-LIFT-01 M0 (BD-446).** The M0 lifts are recorded as equal to their FrankenSim origin: run 1 `Pass` on
`mac-arm64-01` at `6f477ba`, record `a51c7940…`. Six lifts are verified: L-08, L-01, L-02, L-03, L-04 and L-06.
- 55 of 55 results are met.
- All ten planted controls observed 519: a one-byte drift per target, an altered origin blob, a surviving excluded
  line, a header edit and a failing golden.
- 318,462 golden cases ran, at the §31.7 denominators.

Under an owner ruling the goldens were built and run on that host rather than on rch's Linux workers.
`check-lifts`' measurement mode and planted controls are in
[`0a4d459`](https://github.com/Dicklesworthstone/franken_forestry/commit/0a4d459). Deviations are listed in the
bead's close reason; one of them is that the Owen "two thread counts" check runs at libtest thread counts and in
partitioned lanes, not as concurrent generation.

**The test suite on the registered macOS host.** The first full `cargo test --no-fail-fast` on `mac-arm64-01`
and follow-up runs (owner-approved local runs, because rch admitted nothing for about 14 hours) found six problems
that kept `xtask ci` red. Each is fixed:
- **verify-receipt test.** The test assumed a linux/x86_64 runner; it now uses the running platform
  ([`c2b3991`](https://github.com/Dicklesworthstone/franken_forestry/commit/c2b3991)).
- **`git archive | tar -x` SIGPIPE.** macOS bsdtar can stop before git's padding, so a complete extraction failed
  with SIGPIPE. That affected verify-receipt's rebuild export and two test helpers. tar now reads to EOF with
  `--ignore-zeros`, shown deterministically with 1 MiB of trailing padding
  ([`5aaec32`](https://github.com/Dicklesworthstone/franken_forestry/commit/5aaec32)).
- **Stale planted fixture.** `changed-lift-byte` had been refusing for the wrong reason since the FF-SIM-00 stack
  rows landed. It now checks the real pin; the owner approved removing three obsolete plants
  ([`2618189`](https://github.com/Dicklesworthstone/franken_forestry/commit/2618189)).
- **lift_e2e fixture embeds.** The fixture crate missed BD-700's out-of-crate golden embeds. It now copies every
  file fforest-core embeds from outside the crate
  ([`686f8ac`](https://github.com/Dicklesworthstone/franken_forestry/commit/686f8ac)).
- **Origin mirror race.** check-lifts runs that overlap on one checkout raced `git init` in the shared origin
  mirror. It is now initialised by atomic rename
  ([`54dc6ec`](https://github.com/Dicklesworthstone/franken_forestry/commit/54dc6ec)).
- **Runtime idle drain.** The drain returned on a single true observation of quiescence, which a cancelled batch
  could falsify for under 30 µs. 2 of 640 cancelled batches were caught non-quiescent at return; with a 1 ms
  settle window it is 0 of 6,400 batches
  ([`f986b34`](https://github.com/Dicklesworthstone/franken_forestry/commit/f986b34), BD-073).

### Implementation begins: M0 workspace, xtask checks and S0 core (2026-11-29 → 2026-12-01)

The first beads on the critical path are implemented. Each closed bead carries real code and tests, an e2e script
whose NDJSON log is retained under [`docs/delivery/artifacts/`](docs/delivery/artifacts) by its BLAKE3, and a close
reason that `xtask check-close-reasons` verifies (`output=<blake3> command=[argv]`). Closes are solo re-runs and say
so; none is independently verified.

**WP-00 substrate and CI checks (24 beads closed).**
- Workspace skeleton and the std-only TOML registry subset: BD-001, BD-028
  ([`6ed8294`](https://github.com/Dicklesworthstone/franken_forestry/commit/6ed8294)).
- Registries with both-direction checks: refusals (BD-006), stack lock FMT-STACK-1 (BD-010), gates and the gate
  recorder (BD-007), milestone allowlists (BD-004), card conventions (BD-022, the first `fforest-core` module),
  CONTRACT.md stubs (BD-003), names (BD-002), registries and plan cross-check (BD-008), layer graph (BD-005).
- Dependency and capability rules: runtime ids (BD-011), exact and retrievable pins (BD-012), capability bans
  (BD-013), `deny.toml` (BD-014), licences and distribution targets (BD-015), crossings and formats (BD-016).
- Lifts, verbs and drift: `xtask check-lifts` replays lifted FrankenSim bytes from their patches (BD-017,
  [`1856fe3`](https://github.com/Dicklesworthstone/franken_forestry/commit/1856fe3)); FMT-VERBS-1 (BD-018); the P-6
  drift probe (BD-019).
- Evidence discipline: own-evidence close reasons (BD-009); the planted-negative suite, 36 families
  (BD-020, [`c75c6d0`](https://github.com/Dicklesworthstone/franken_forestry/commit/c75c6d0)); artifact declarations
  (BD-626); the §41.2 schedule model (BD-627).
- `xtask ci` writes FMT-CIRECEIPT-1 receipts as git notes (BD-021,
  [`6299c47`](https://github.com/Dicklesworthstone/franken_forestry/commit/6299c47)). The bead stays open:
  `verify-receipt` does not yet rebuild xtask to re-derive the binary digest, and the second host and dsr entry are
  owner items.

**S0 core in `fforest-core` and `fforest-ledger`** (commits without bead numbers, 2026-11-30):
- exact forestry time and year fractions ([`6f1f04a`](https://github.com/Dicklesworthstone/franken_forestry/commit/6f1f04a));
- typed identifiers, replay anchors and streaming provenance hashes, with the L-01 BLAKE3 lift
  ([`353f20c`](https://github.com/Dicklesworthstone/franken_forestry/commit/353f20c));
- strict canonical JSON with exact ES2015 number formatting
  ([`0a13831`](https://github.com/Dicklesworthstone/franken_forestry/commit/0a13831));
- admitted quantities, exact rounding and day counts, and their canonical codecs
  ([`341e413`](https://github.com/Dicklesworthstone/franken_forestry/commit/341e413),
  [`c1239e6`](https://github.com/Dicklesworthstone/franken_forestry/commit/c1239e6));
- versioned ledger records, CRC frames and committed heads
  ([`763be64`](https://github.com/Dicklesworthstone/franken_forestry/commit/763be64));
- catalogue-backed refusal envelopes and checked repair commands
  ([`7767e9a`](https://github.com/Dicklesworthstone/franken_forestry/commit/7767e9a));
- content-addressed storage with verified Merkle framing
  ([`ee35209`](https://github.com/Dicklesworthstone/franken_forestry/commit/ee35209)).

**Lifted FrankenSim primitives (BD-440, BD-442).** The L-01 BLAKE3 and L-03 Philox4x32-10 lifts get goldens generated
by the origin crates at the FF-SIM-00 pin (L-01: 10^4 inputs plus the official test vectors; L-03: keyed streams plus
the Random123 known answers), and `xtask/golden_gen` regenerates them
([`a319f86`](https://github.com/Dicklesworthstone/franken_forestry/commit/a319f86)). L-01 and L-08 also drop the
origin's `#[ignore]`d timing test, whose `Instant::now` check-caps refuses in S0
([`969e681`](https://github.com/Dicklesworthstone/franken_forestry/commit/969e681)). With the FF-SIM-00 stack row
([`7166b38`](https://github.com/Dicklesworthstone/franken_forestry/commit/7166b38)), check-lifts verifies both rows
against the fetched origin, and both beads are closed on retained e2e runs
([`b8908cf`](https://github.com/Dicklesworthstone/franken_forestry/commit/b8908cf)).

**Deterministic math lift (BD-441).** L-02 lifts FrankenSim's fs-math `det` (with `det/extended`), `eft`, `dd` and
`payne` into `fforest-core::lift`: nine registered patches, the header plus 19 `crate::` path-prefix rewrites. Its
golden compares 10^4 left-to-right `Dd` sums and `sin`/`cos`/`tan` of 10^4 arguments (5,000 above 2^20, on the
Payne–Hanek path) bitwise with origin outputs generated at the pin
([`205b2e4`](https://github.com/Dicklesworthstone/franken_forestry/commit/205b2e4)). `e2e/wp14_lift_l02.sh` runs 22
steps, including 11 planted copies that refuse FFOREST-REF-519. Verified and closed like L-01 and L-03.

**E-process monitors lift (BD-443).** L-04 lifts FrankenSim's fs-eproc (`lib.rs`, `bernoulli.rs`, `hardening.rs`)
into `fforest-verify::monitors::eproc`. It uses seven registered patches: headers, `fs_math::det` → `lift::det`,
`crate::` → `super::`, and removal of lib.rs's inline test module (lines 506–842). It keeps the
`conformal-hardening` gate on by default. Its golden compares 10^3 seeded monitor paths (betting e-processes,
pairwise races, Gaussian and Bernoulli mixture confidence sequences, drift monitors and coverage claims; 154,176
observations) and the e-value combinators bitwise with origin outputs generated at the pin
([`6be7971`](https://github.com/Dicklesworthstone/franken_forestry/commit/6be7971)). `e2e/wp14_lift_l04.sh` runs 19
steps, nine of them planted copies that refuse FFOREST-REF-519. Verified and closed
([`290f5db`](https://github.com/Dicklesworthstone/franken_forestry/commit/290f5db)), after its graph step was narrowed
to package names (asupersync's `fs_*` test targets had tripped a name scan).

**Sobol and Owen lift (BD-445).** L-06 lifts the Sobol and Owen-scramble part of FrankenSim's fs-rand `qmc.rs` (lines
30–31 and 47–217) into `fforest-core::lift::qmc`, with two registered patches: the header with the excluded lines
removed, and the Owen re-key (B3D-WP-14-05) that replaces the origin's `StreamKey` draw with a direct `lift::philox`
call in the origin's word layout, so scrambled points equal the origin's bitwise at every seed. Its golden compares
`Sobol::new(d)` for d = 1–10 (10^4 points each) and 16 Owen seeds of 1,088 points each bitwise with origin outputs
generated at the pin ([`ea7ed47`](https://github.com/Dicklesworthstone/franken_forestry/commit/ea7ed47)).
`e2e/wp14_lift_l06.sh` runs 15 steps.

**FF-SIM-00 stack rows.** The FrankenSim pin `f2cc89fb` is now on FrankenSim's `main` on GitHub, so
`franken-stack.lock` gains FF-SIM-00's (Lift, Main) and (Lift, Ingest) rows. Each has an Export pin `frankensim` with
the owner's tree id `a74928e5`, retrieved as RemoteRef `refs/heads/main` (owner-approved 2026-12-01; B3D-WP-00-31,
B3D-WP-02a-28). With network, check-lifts fetches the origin and reports the M0 lifts `verified` instead of
`candidate`. check-pins verifies the pin with a fresh clone. The Data and Worker rows stay withheld until the
constellation revs are known. FF-FA-00's pin is still on no remote.

**Repository layout.** Every crate now sits under its workspace's `crates/` directory: `crates/fforest-*` and
`crates/xtask` in the main workspace, `ingest/crates/fforest-*` in the ingest workspace
([`680726a`](https://github.com/Dicklesworthstone/franken_forestry/commit/680726a)). xtask resolves crate directories
through one helper (`ClosureId::crate_dir`), and the lift patches were re-pinned for their new target paths. Open
beads name the new paths; closed beads keep the layout their work was done in
([`a880f08`](https://github.com/Dicklesworthstone/franken_forestry/commit/a880f08)).

**Repairs.** The contracts e2e counted every CONTRACT.md instead of the inventory, and three planted negatives
appended a second `[dependencies]` table once their crates had one; both were failing on main and are fixed
([`d8e0da7`](https://github.com/Dicklesworthstone/franken_forestry/commit/d8e0da7)). Still failing on main:
`cargo clippy -p fforest-core -- -D warnings` (69 lints in `units/`, `money/`, `time/`, `snapshot.rs`) and the
`placeholders` step of `e2e/workspace_skeleton.sh`, which still expects BD-001's dependency-free skeleton.

**Plan and beads.**
- 34 beads revised and BD-908…BD-910 added from the Gemini deep research; every Gemini figure enters as [U]
  ([`a80b9ea`](https://github.com/Dicklesworthstone/franken_forestry/commit/a80b9ea);
  [`REVISIONS_TO_COMPREHENSIVE_PLAN_FROM_GEMINI_DEEP_RESEARCH.md`](REVISIONS_TO_COMPREHENSIVE_PLAN_FROM_GEMINI_DEEP_RESEARCH.md)).

### Bead polish (B3 close-out, then B4–B6)

The final B3 sweep is folding the last routed decisions into individual beads. The leftovers it finds are collected
in one queue, [`FINAL_PASS_QUEUE.md`](planning/beads/br_lanes/FINAL_PASS_QUEUE.md), rather than handed to new agents.
B4 runs graph checks (`br_check`, then `bv --robot-insights/--robot-alerts/--robot-suggest`), B5 runs targeted polish
rounds and one cross-model round, and B6 writes the ready-for-implementation handoff.

**Known open items:**
- Five decision requests and one partner-data choice are waiting on owner rulings in
  [`B3_OWNER_QUEUE.md`](planning/beads/B3_OWNER_QUEUE.md).
- The MCP tool profiles hold about 207 tools against 190 slots, so §29.9 needs a change.
- The repro check for the frankensim pin now finds the FF-SIM-00 commit on `origin/main`. The plan still describes
  it as on no remote branch, so the plan or the check has to be updated.

## 2026-11-29: first public commit

- Added `README.md`, this changelog, a `.gitignore` and the MIT licence with the OpenAI/Anthropic rider, the same
  licence as the sibling franken repositories.
- Refreshed the root plan from [`planning/plan_parts/`](planning/plan_parts) so that it carries every B3 plan edit.
- Replaced machine-specific paths with `$BUILD_SSD` and `~`.
  - The two plan tools that write backups (`apply_b3_batch.py` and `sync_patches_to_br.py`) now read `BUILD_SSD`
    from the environment and fall back to `.scratch/` when it is unset.
  - The Brenner `RESUME.md` hashes were recomputed for the redacted files.

**Representative commits:**
- [`e06c440`](https://github.com/Dicklesworthstone/franken_forestry/commit/e06c44026feb9a7237bc3c55cb7b259ef6a82ebe) Initial public import of the FrankenForestry plan and beads

## Bead conversion (B0–B3), 2026-11-29

The plan became a br graph without losing structure: one bead per plan bead row, one epic per work package, and every
dependency edge kept. [`BR_CONVERSION_PLAN.md`](planning/beads/BR_CONVERSION_PLAN.md) holds the procedure.

**Delivered capability:**
- **B0 freeze:**
  - [`plan_final.md`](planning/snapshots/plan_final.md), the plan after R9.
  - [`beads_final.tsv`](planning/snapshots/beads_final.tsv), the bead table as frozen.
- **B1–B2 import into br:** 639 issues (618 beads plus 21 work-package epics) and 1,983 blocking edges.
  - The import was exact on its first trial, br_check reported 0 problems, and there were 0 cycles.
  - Milestone labels `m0`–`m4` and priorities came from the plan.
- **B3 lane elaboration:** 27 lanes in 5 waves, scheduled in
  [`B3_SCHEDULE.tsv`](planning/beads/br_lanes/B3_SCHEDULE.tsv).
  - Each lane rewrote its beads into self-contained descriptions with nine headings, refusal tests and acceptance
    criteria.
  - Every gap became a decision request, never an invented answer.
- **The decision register,** [`B3_DECISIONS.md`](planning/beads/B3_DECISIONS.md), records 1,414 rulings.
  - Each ruling lists the plan edit, the bead patches and the beads it changed.
  - Rulings were applied in checked batches by `planning/tools/apply_b3_batch.py`, with a full `verify_all.py` run
    after each.
  - New refusal codes, interface beads, gate rows and lead-created beads, such as BD-297 and BD-847, were recorded
    in the plan registers and the bead tables.
**Closed workstreams:** 27 B3 lanes (WP-00 … WP-20), the lead batches (LEAD-xx) and the FINAL batch. Each lane's
report is `planning/beads/br_lanes/B3_*.md`.

- **Owner-scope questions** (money, legal terms, partner data, owner values) were routed to
  [`B3_OWNER_QUEUE.md`](planning/beads/B3_OWNER_QUEUE.md) with recommendations, never decided by the lead.

**Fixed along the way:**
- **Cross-reference gaps:** citations that check_xrefs did not count, such as a bare "refuse 719", were rewritten as
  `FFOREST-REF-nnn`.
- **Layer false positives:** these were raised by crate names in prose and are now recorded in
  `planning/beads/ancestry_allow.tsv`.
- **Milestone drift:** six beads had milestone labels and priorities that no longer matched; they were corrected
  in br.

## Review rounds R1–R9, 2026-11-27 to 2026-11-29

Nine rounds turned the drafted parts into a plan a fresh agent could implement from. Each round had its own rules
file, per-part integration lanes, a validation probe by an agent that had not edited the plan, and a steady-state
diff against the previous snapshot.

**Delivered capability:**
- **R1–R2: first reviews.** Integration happened part by part, and the cross-reference report went from 18
  unresolved references to 0. A verb map (`R2_VERB_MAP.tsv`) gave the CLI one consistent vocabulary.
  - [`VALIDATION_PROBE_R1.md`](planning/reviews/VALIDATION_PROBE_R1.md)
  - [`XREF_REPORT_R2_final.md`](planning/reviews/XREF_REPORT_R2_final.md)
- **R3: the coverage rule.** Sweeps had to cover each whole section. The R2 size cap was withdrawn after the probe
  found it had cut the justifications: 5 of the 8 sampled ADRs had shrunk their *Why* to 6–8 words.
  - [`R3_RULES.md`](planning/reviews/R3_RULES.md)
- **R4: deduplication and drift rulings.** Steady state measured STRUCTURAL, so the rounds continued.
  - [`DEDUP_R4.md`](planning/reviews/DEDUP_R4.md)
  - [`STEADY_STATE_R4.md`](planning/reviews/STEADY_STATE_R4.md)
- **R5: narrow fix lanes.** The R4 probe showed that the remaining defects were classes the checkers could not
  see, not single lines, so R5 fixed them by class.
  - [`VALIDATION_PROBE_R5.md`](planning/reviews/VALIDATION_PROBE_R5.md)
- **R6: the external deep review.** All 101 items of an external review of the 11,812-line plan were integrated,
  together with the owner's summary. Every item has a recorded disposition.
  - [`external/`](planning/reviews/external)
  - [`AGREEMENT_FINAL.md`](planning/reviews/AGREEMENT_FINAL.md)
- **R7: a deterministic structural sweep.** It ended with 0 checker candidates and 602 beads with 1,900 edges. A
  trial br import of 623 issues had exact fidelity. The fresh probe passed 9 of 20 beads (R5: 3 of 20).
  - [`R7_RULES.md`](planning/reviews/R7_RULES.md)
- **R8: closing the semantic seams the R7 probe found.** Word churn fell to 0.015, which counts as steady.
  - [`R8_RULES.md`](planning/reviews/R8_RULES.md)
- **R9: closing the 23 cross-part seams the R8 probe routed.** Rule D0 is the producer-side rule; D1–D14 are the
  cross-part decisions.
  - [`R9_RULES.md`](planning/reviews/R9_RULES.md)

**Tooling added for the rounds** (in [`planning/tools/`](planning/tools)):
- assembly: `assemble_plan.py`;
- the check suite: `check_xrefs`, `check_types`, `check_edges`, `check_ancestry`, `check_ownership` and
  `check_idrefs`;
- churn measurement: `steady_state.py` and `word_churn.py`;
- `verify_all.py`, which runs all of these and the [`planning/repro/`](planning/repro) scripts.

## Evidence base and design investigation (R0), 2026-11-25 to 2026-11-27

The plan was written only after the evidence was collected.

**Delivered capability:**
- **Starting research:** the deep-research prompt and its result:
  - [`deep_research_prompt.md`](deep_research_prompt.md)
  - [`deep-research-result-chatgpt.md`](deep-research-result-chatgpt.md)
- **Six model-project studies:**
  - the franken_mining architecture, and its subsystems mapped to forestry analogues;
  - frankensim and matdb;
  - franken_accounting;
  - asupersync and the franken suite;
  - free US and Canadian forest data.
  - All six are in [`planning/research/`](planning/research).
- **[`MOR_CASE.md`](MOR_CASE.md):** a neutral evidence base. It began at 294 rows and now has 322.
- **A modes-of-reasoning run** in [`.mor/`](.mor), with 104 claims audited independently: 55 verified, 46 partly
  supported, 2 hypotheses and 1 rejected.
  - Claims: [`MOR_CLAIMS.jsonl`](MOR_CLAIMS.jsonl)
  - Report: [`MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`](MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md)
- **A Brenner-style design investigation** in [`planning/brenner/`](planning/brenner):
  - seven passes (B1–B7), cross-examinations X1–X7 and the lead's adjudication;
  - distillations by three model families, with a disagreement register;
  - the closeout: 44 hypotheses closed and the question of record answered;
  - a methodology drift check.
- **The idea wizard:** 30 ideas cut to 5, then extended to 15, in
  [`IDEA_WIZARD_30_5_15.md`](planning/idea_wizard/IDEA_WIZARD_30_5_15.md).
- **The plan spine:** [`PLAN_SPINE.md`](planning/PLAN_SPINE.md) fixed the outline, part ownership and ID families.
  The parts were then drafted in [`planning/plan_parts/`](planning/plan_parts).

## Notes for agents

- **Start points:**
  - [`README.md`](README.md) for orientation;
  - `br ready --json` for actionable beads;
  - [`planning/beads/README.md`](planning/beads/README.md) for the bead conventions and the interface beads.
- **The plan's source** is `planning/plan_parts/`. The root plan is generated from it, so never edit the root plan
  by hand.
- **To see why something is the way it is,** search
  [`planning/beads/B3_DECISIONS.md`](planning/beads/B3_DECISIONS.md) for the request id (`B3D-…`). Then read that
  round's rules file in `planning/reviews/`.
- **[`planning/STATE.md`](planning/STATE.md)** is the time-ordered log. Use it to place an artifact in sequence.
