# Working TODO (lead, from 2026-11-29)

The operator asked for this list so that no task is lost. It is a working list, not a status report. A task is
done only with evidence: a commit, test output or bead close. When the list is empty, this file is retired.

## Delivery review 2026-12-11

**The smallest useful demonstration is a cash reconciliation. The smallest promised decision is still missing.**
On main `948d04d4203f420a5b06f06d667c6dbf53fc5e12`, a developer can reproduce one synthetic
thinning, follow the wood into a sale and trace the money. A fresh researcher cannot yet submit a thinning
policy on Analog-SabinePine-01 and get a sealed, defensible comparison to the strongest baseline.
A steward cannot start that run from an approved corpus in this checkout. None of the four §3 journeys
has end-to-end acceptance evidence here. The next demonstration should join those pieces on one frozen
stand set, including a refusal when evidence is missing.

Scope is the committed tree above. The live checkout also contained concurrent changes to the CLI, core,
generator and registries. Counts and remote runs here exclude those changes. No installed `fforest` on PATH,
local release tag or local `refs/notes/fforest-ci` established a shipped or qualified revision. External
installations and hosted releases were not audited. The [plan](../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md)
§0.4 requires landed code, a contract, tests and known answers, a gate record, reachable verbs, provenance
and agent use from robot-docs. The engineering log below records work at earlier revisions.

### What an operator can reproduce

- **Working synthetic example.** `cargo run -j 2 --locked -p fforest-gym --example episode_cash`
  completed on ovh-a via RCH, job `30149093326061596`. Removing 80 trees/acre on 20 acres produced a
  1,600-tonne sale for $160,000 paid on day 61. At zero discount, $7,000 of action costs and $700 of
  carry leave $152,300 versus −$700 for holding. The $153,000 difference excludes 376.2 trees/acre
  and an unsold lot. The result is `PartialValue` and `Inconclusive` on one cluster. Keeping those
  qualifications is a success. Ranking policies from this difference would be an error.
  [Example](../crates/fforest-gym/examples/episode_cash.rs) report digest
  `73f34dcfb3c07fab78330e10854ad84d43bb662f7fbd25038431dbaa096a23b3`.
- **Working offline capture checks.** `python3 -I -m unittest discover -s tools/week1` passed 80/80.
  `bash e2e/data_week1_capture.sh` passed 13/13 and `bash e2e/data_bootchain.sh` passed 11/11 in a
  private source export. These exercise custody, changed terms, redirects, chain gaps and tampering.
  No publisher fetch, real daily witness or independent signature was established.
- **CLI smoke.** `cargo run -j 2 --locked -p fforest-cli --bin fforest -- --help` exited 0 remotely.
  Registry, placement and generated handler names agree on 48 dispatched out of 50 M0 names.
  Claim 6, data 12, forecast 4, ledger 10, substrate 9 and units 7. Two substrate names remain locked.
  Root help calls the surface read-only despite 2 prepare, 5 admin and 3 commit leaves. The other
  38 are 37 read and 1 explain. This is a static dispatch count and one invocation.
- **Ingest.** RCH job `30149093326061629` on ovh-a passed 440, failed 0, ignored 1 across the
  two-crate ingest workspace with `--lib --tests`. The held-out data access test requires a second OS user.
- **Main Rust workspace, excluding xtask.** RCH job `30149093326061601` on trj returned 101.
  Across 124 test summaries, 3,640 passed, 98 failed and 51 were ignored. The five failing targets
  were Claim library (1), CLI m0_verbs (1), ledger library (86), ledger labruntime_protocol (9)
  and runtime sealer (1). Of those failures, 96 reported storage admission errors. The sealer
  test failed binding a Unix socket. It never exercised the blocking-stream assertion.
  The remaining Claim test expected a configuration error for code 130 even though core now admits it. Compare
  [the expectation](../crates/fforest-claim/src/claim/conservation/tests.rs#L290) with
  [owner validation](../crates/fforest-core/src/refusal/conservation.rs#L209) and the builder catalogue.
  Exercise balanced and over-tolerance inputs under the intended owner before changing that expectation.
- **Cross-host check.** `forecast_m0_adapters_call_verbs` stopped in setup with 245 `LedgerUnwritable`
  on trj. On ovh-a, job `30149093326061638` passed CLI m0_verbs 7/7, CLI library 50/50 and ledger
  library 337/337. The parity test uses the same constant and empty input maps on both sides of its
  comparison. Passing it still leaves the forecast risks below.
- **Crash recovery.** On ovh-a, job `30149093326061644` passed ledger labruntime_protocol 10/10
  including seeds 0–999, and runtime labruntime_protocol 5/5. Thus all 96 storage failures passed
  on the second worker. The same socket bind still failed (sealer 6/7). The listener maps any bind
  error to 245, so the message alone cannot diagnose a filesystem admission failure. The
  [test](../crates/fforest-runtime/tests/sealer.rs#L272) skips the short-path helper used at line 158.

RCH reported differences under `target/` after these three main-workspace runs. Same-ID recovery
confirmed exits 101, 0 and 101 respectively, terminal acknowledgments and release of all three source
trees. The narrower retries do not replace the failed workspace run.

**Socket control.** Back on trj, job `30149093326061673` ran `-p fforest-runtime --test sealer` with
`--config 'target.x86_64-unknown-linux-gnu.runner=["env","TMPDIR=/tmp"]'`. All 7/7 passed on the
unchanged revision. This implicates the temporary path. The underlying OS error was discarded.
For BD-072 use the existing short private directory helper and test with a long TMPDIR. In total,
97 of the original 98 failures passed in focused reruns under different conditions. The Claim
assertion remains unresolved.

For the main run, RCH executed the following on the pinned clean base. For ingest use
`--manifest-path ingest/Cargo.toml` in place of `--exclude xtask`. Test debug info and incremental
compilation were disabled after a worker disk limit. No tests or gate thresholds were changed.

```sh
cargo test -j 2 --locked --config profile.test.debug=0 --config profile.test.incremental=false \
  --workspace --exclude xtask --lib --tests --no-fail-fast
```

### Vision checklist and missing proofs

| # | Plan goal or journey | Current evidence | What would change the assessment |
|---|---|---|---|
| 1 | G1 traceable value chain, §§7–13 | Partial. Exact core units, money, temporal cuts, Claim support and conservation, CAS and journal recovery exist. | WP-01/02. Clear conservation and ledger failures, replay an anchored claim from stored inputs, reject a late witness, verify claims, units, time, ledger and anchor records. |
| 2 | G1 biological state, §§14–16, BET-5 | Partial. [Growth fitting](../crates/fforest-growth/src/fit) and inventory roll-forward and SBC provide estimators and synthetic recovery. No admitted stand set with held-out Gulf South performance. | WP-04/05. Freeze a landbase, reproduce the oracle or record the specified kill decision, run recovery, SBC, time-split holdout, skill vs null and reconciliation. BD-156/162/168/173–177. |
| 3 | G1 harvest to owner cash, §§15–25 | Partial. [Market](../crates/fforest-market/src) has regime compilation, search, bucking, custody, haul, clearing and valuation. Supplied prices, demand and terminal assumptions still determine what the cash comparison means. | WP-06/10. Join three products and three contract forms to 3–5 competing mills. Reconcile quantities and payments, require comparable terminal rights, and plant infeasible haul and legal cases before BD-347. |
| 4 | G2 adversarial confirmation, journey B, BET-1/2 | Partial. [Arena admission](../crates/fforest-gym/src/arena/protocol.rs#L937) spends alpha and executes a toy world. [BL-6](../crates/fforest-gym/src/baselines/mod.rs) optimizes supplied micro-baskets. Neither proves a forest campaign. | WP-02/07/10. Separate sealer identity, real forest runner, BL-0…7, paired receipts, restart and leakage tests. Require §27 known answers, all reachable exploits refused 20/20, positive control promoted ≥13/20, and the prespecified family test. BD-087/245/338/347/349. |
| 5 | G3 fresh-agent use, §29, BET-3 | Partial. Generated CLI and inspection work. A researcher lacks the full gym workflow and independent robot-docs trial. | WP-09. Fix help at its generator, test actual stdout, enforce role and world boundaries, then run envelope, parity and fresh-agent tasks on the wedge. BD-301/313/314/321/329/346. |
| 6 | G4 authority, journeys A/C | Partial types. [Core authorization](../crates/fforest-core/src/authz) and command checks do not establish isolated human ratification, plan ceilings or crash-safe effects. | WP-12. Show OS denial to the agent, signed principal ratification, refusal 310 on a changed plan, single-effect recovery and prevention of Real use of simulated receipts. BD-410/411/731/419. No Real mandate through M4. |
| 7 | G5 public data, journey D, BET-5 | Partial. Capture tools, ingest workspace, [manifest loading](../crates/fforest-landbase/src/manifest/loader.rs) and CLI exist. No active source, resolver or Week-1 mirror rows or reviewed selection in the snapshot. | WP-03/04/19. Authorize inputs, verify custody and licence, demonstrate unprivileged promotion refusal 330, authorized exchange and LDAF calibration refusal 181. Test wedge sufficiency before expanding geography. BD-114/115/331/620/623. |
| 8 | Honest forecasts, §§10, 35, BET-4 | Partial. [Scoring and monitors](../crates/fforest-verify/src) and [forecast storage](../crates/fforest-ledger/src/forecast_registry) exist. The CLI evidence gaps below prevent trusting a prospective comparison. | WP-08/13. Witness before publication, reproduce exact baseline and eligibility after restart, count voids and missing outcomes, demonstrate the named lane's sample size and crossing. BD-116/289/291/345/436/437. |
| 9 | G6 upstream wood properties, BET-7 | Partial. WP-14 has six closed seed tasks. No M0 card run or demonstrated end-to-end consumption of the upstream wood pack. | BD-448–453. Check oracle data and conversion through products, track upstream acceptance, exercise KILL-SUB-CARDS if its clock expires. |
| 10 | Owner decision and flagship value, §§5, 40, BET-6/8 | Unproven. No accepted public-stand owner card or operating cost comparison. FS-1 at scale, western/BC biology, spatial carbon and company accounting are beyond the demonstrated path. | WP-18/19 then WP-11–13/15–17. For BD-600–605 independently recompute owner net on ≥3 public FIA stands and record acceptance or rejection with reasons under UnqualifiedResearch. Require eight positive bounds at BD-263 and matched Shadow costs at BD-418. Keep WP-20 programs labelled and separate. |

### Why the current graph cannot establish delivery

At the reviewed revision there were 652 issues. Of 631 tasks, 624 have plan IDs, three extend the plan
and four were ad hoc. 39 were closed (29 in WP-00, six in WP-14 and four ad hoc), 610 issues were open
including 21 epics, and three tasks were in progress. 119 unfinished tasks had comments. The 33 output
closures and six gate closures account for all 39. All 56 retained artifact names matched their BLAKE3
bytes. This is a check of retention, independent of whether an experiment met its intended purpose.

The 2,275 blocking edges were acyclic. `br ready` returned no unclaimed tasks. The 24 items counted
as actionable in `bv --robot-triage` included 21 epics and the same three active tasks. Among 592 unfinished
tasks, BD-021 was a strict ancestor of 588, BD-115 of 475 and BD-444 of 244. These sets overlap.
Dates in §40 are targets. An edge count or a low-confidence throughput forecast cannot date a live
publisher observation, an owner decision or an independent trial.

| Exit | Unfinished / all strict task ancestors before review | §40 gate entries | Decisive missing result |
|---|---:|---:|---|
| M0 BD-330 | 156 / 191 | 24 | Foundation records on admitted inputs and hosts, including wedge feasibility |
| M1 BD-349 | 315 / 350 | 39 | One reproducible sealed policy comparison and the separate owner slice |
| M2 BD-348 | 470 / 505 | 38 | FS-1 scale, value, authority and prospective campaign |
| M3 BD-499 | 537 / 572 | 18 | Western spatial and carbon evidence plus measured operating cost |
| M4 BD-529 | 591 / 626 | 12 | Company tier, FA reconciliation and live forecast disposition |

Counts exclude the exit itself. Gate names can recur across milestones. The 131 mapped entries are
distinct from the 107 definitions and 14 registered run slots across the tree. For a fresh read, run
`python3 -I planning/tools/m0_inventory.py` from the root. Check [the roster](beads/gate_beads.tsv) before
interpreting [closure](../crates/xtask/src/gates.rs#L2323), which enumerates registered non-alias
slots and can return zero exit status with open work. [The allowlist](../registries/allowlist.toml)
has M0 active with an empty implemented list.

| M0 inventory at the reviewed revision | Count | Gates, omitting the GATE- prefix |
|---|---:|---|
| Historical Pass exports on five revisions | 6 | REG-01, SCOPE-01, LAYER-01, CONTRACT-01, LIFT-01, SUB-02 |
| M0 run registered, no export | 6 | CLAIM-01, UNIT-01, TIME-01, FA-02, GROW-RECOVER-01, GROW-SBC-01 |
| Defined without M0 run | 11 | SUB-01, LEDGER-01, ANCHOR-01, SEAL-01, FCST-01, GROW-ORACLE-01, GROW-COST-01a, DATA-01, DATA-02, INT-FSQL-02, CARD-01a |
| Definition pending under §0.5 | 1 | WEDGE-01 (BD-331) |

No export names the reviewed commit. Verify each record against its scope, inputs and source, apply
the plan's reuse or rerun rules and review all 24 dispositions before BD-330. No gate was promoted here.

### Missing acceptance work and the path to a decision

All six §4 goals have plan work. The [README reference catalogue](../README.md#public-data) explicitly
leaves extensions such as PAD-US, gridMET and the BC Harvest Billing System outside the M0–M4 queue.
Keep them out of the wedge unless its scope changes. **Closing the original queue alone would leave
the outcome undetermined.** A valid kill decision can close an experiment. Several implementation details
also lacked an explicit end-to-end test in the queue. The review added ten tasks in four groups.

1. **Forecast comparators and evidence, `ff-wp-08-w8c.1–4` before BD-289.**
   [Registration](../crates/fforest-cli/src/handlers/forecast.rs#L232) supplies a quantity of 1 in unit 1
   to both persistence and seasonal baselines. [The reference branch](../crates/fforest-ledger/src/forecast_registry/verbs.rs#L169)
   constructs Normal(1,1). A same-transaction pair can therefore compare to the wrong forecast.
   Carry two different observed values through a restart and verify both baseline bytes and scores.
   Bind dates and evidence from the retained cut. Due and ledger pass empty snapshot maps, while
   [eligibility](../crates/fforest-ledger/src/forecast_registry/eligibility.rs#L339) iterates only mapped inputs.
   Test missing, late and outcome-contaminated inputs and the auction date separately. This is a code-path
   risk, with no demonstrated live false verdict. Preserve the direct auction restriction and bootstrap route.
   [Baseline construction](../crates/fforest-ledger/src/forecast_registry/verbs.rs#L410) can write CAS before
   the dry-run branch and the adapter drops a question-cache save error. Compare store bytes before and
   after preview, simulate interruption, and require a recoverable committed identity.
2. **CLI help, `ff-wp-09-zki.1–2` before BD-301.** Fix the generator and regenerate. Run the binary
   at root, group and leaf level. Compare write-capable names against registry kinds and exclude locked
   commands. Keep the README examples limited to inspection.
3. **Pin evidence, `ff-wp-00-a5b.1–2`.** In a private source export with sibling repositories available,
   `planning/tools/verify_all.py` exited 8. Assembly, registers, type checks and the generated 624-task
   graph passed. The sole failing check, R6 P5, reproduced three differences in the checkout.
   Tracking branches now contain FF-SIM-00 and FF-FA-00, and the accounting checkout measured
   0.059 GiB against a dated 0.08 ±25% observation. Commit and tree IDs matched. Preserve that history,
   test repacking and moved refs, and still fail on actual object drift. A separate B3 export check
   raised two ancestry candidates (021→023, 025→003) and three citations (440→007, 446→009/270)
   on both the original and updated plan rows. Review the references before adding any dependency.
4. **Operator visibility, `ff-wp-10-o5t.1–2`, complete.** The [inventory](tools/m0_inventory.py)
   joins the roster, definitions, slots, exports and command placement without writing state.
   `python3 -I planning/tools/test_m0_inventory.py -v` passed 8/8, including the §40.2 and generated
   handler comparison, absent slots, superseded passes and duplicate records. See the retained
   [snapshot](../docs/delivery/artifacts/ab4ff882e15a1b370052c0678e67a42d6f0bd9e225c43ec95bd1351452127844)
   and [test output](../docs/delivery/artifacts/b695ddb293bedb7dd6f4685b58e14b109aa167e99f2f14b7511a627d279d70ef).

After the review the tracker held 662 issues, 618 open, three in progress and 41 closed. The normal
B3 check passed with all 624 plan IDs, zero active cycles and byte-identical plan rows in the extended
export. `br ready` returned four tasks. Start `ff-wp-08-w8c.1` and `.2` together. The help and pin
repairs can proceed independently. No original blocker was removed or milestone closed.

RCH ran the unchanged xtask on the reviewed base with the updated tracker and both retained outputs.
`check-artifacts` passed on 662 issues (55 declared, 607 undeclared open) in job `30149093326061648`.
Without Git history, `check-close-reasons` verified the 35 output closures but could not resolve the
six gate commits. Supplying the pinned HEAD history bundle on the worker verified all 41/41 in
job `30149093326061655`. All 58 artifact names matched their content. These checks validate the
recorded evidence at its own revisions. They do not rerun the underlying experiments.

### Execution order and stopping conditions

1. **Start the two M0 clocks together.** BD-021 needs dsr on a second registered comparable host and
   matching clean receipts on a candidate. The 3 December dependency exception is conditional on its
   named e2e. Keep the graph intact until the evidence exists. In parallel, for BD-115 record selection,
   mirror identity and contacts, pin terms, URLs and redirects, then capture and preserve the originals.
   Start BD-116 daily witnessing before the next eligible publication. Missed issues stay missed. Start
   the partner terms and measurement clock in parallel. BD-444 addresses M1 ingest parity independently.
2. **Try to disprove the wedge early.** At BD-114 → BD-331 test the pinned EVALID for ≥20 Texas counties
   and ≥200 eligible pairs, then the last two expected TTPT issues for ≤50% suppression. If it fails,
   record KILL-DATA-01 and the permitted geography change before fitting. Keep LDAF validation-only.
   In parallel finish the three open review groups above and the outstanding M0 records.
3. **Measure before scaling.** For BD-157 on the reference host retain record-year ≤100 ns, bucked stem
   ≤2 µs, table ≤4.68 s, record ≤32 B with separate slack and second-buffer peak, and 800 arms ≤120 s on
   36 cores. Record any overrun. Re-time production bucking at BD-886. No such performance evidence
   was established here. Do not extrapolate from the cash example or test runner timings.
4. **Require one replayable handoff.** Join the frozen oracle landbase, growth, market, custody, terminal
   value, witnessed forecasts and paired sealer on the same identities. Run the positive and negative
   controls above, reproduce a decision from robot-docs alone, and deliver the independent owner card.
   BD-345/346/347 and BD-605 feed M1. A refusal or inconclusive result must survive replay unchanged.
5. **Scale only after reviewing that outcome.** At M2 measure 475 clusters against 27.23 core-hours
   (BD-262) and all eight lower bounds against zero (BD-263). At M3 measure the matched annual Shadow
   cost ratio against 0.5 and apply the registered futility rule (BD-418). Keep M4 accounting and live
   skill conditional on their own evidence. The fallback for an unpowered lane is no skill claim.

## Now: implementation, in bead order (br ready → critical path)

- [x] BD-001 workspace skeletons: commit 1795ae3, e2e 12/12, bead closed with the log sha256
- [x] BD-028 std-only TOML registry subset (FFOREST-REF-527): commit 6ed8294, bead closed
- [x] BD-006 refusal registry + xtask check-refusals/import-refusals: commit bdc6567, bead closed
  (gap for the owner: App. I has no part sub-block for 300-399/400-489/600-699/700-799, 103 rows unchecked)
- [~] BD-115 week-1 capture tooling: commit 78a9ebb; bead stays open on owner gates (see the bead comment):
  mirror account, User-Agent contacts, selection review, terms_sha256 pin rule, URLs, live run
- [x] BD-010 stack lock FMT-STACK-1 + xtask check-stack: commit 614ec0c, e2e stack_lock 17/17, bead closed
- [x] BD-007 gate registry FMT-GATE-1, hosts.toml, FMT-GATEREC-1 recorder: commits 9a9bb37 + 9789ec3, lib 228,
  e2e gate_record 11/11, bead closed (solo re-run, disclosed). Post-close: measurement-path race fixed with BD-004
  (two recorders in one process could share a path; found when the BD-004 tests changed parallel timing)
- [x] BD-004 milestone allowlists FMT-ALLOW-1, FMT-VERBPLACE-1, xtask check-allowlist: lib 274, e2e
  check_allowlist 17/17, committed-tree check ok (11 main, cap 12, 2 ingest); bead closed (solo re-run, disclosed)
- [x] BD-022 card conventions FMT-CARDCONV-1 (`fforest_core::card_conventions`, FFOREST-REF-531): lib 67, e2e
  card_conventions 3/3, BD-028 byte-identity tests 51/51; bead closed (solo re-run, disclosed)
- [x] BD-003 CONTRACT.md template, 20 stubs and xtask check-contracts (FFOREST-REF-525): lib 289, e2e
  check_contracts 6/6, committed tree ok (20 inventory contracts); bead closed (solo re-run, disclosed)
- [x] BD-002 ADR-NAME-01 and xtask check-names (FFOREST-REF-523): lib 304, e2e check_names 9/9; bead closed
  (solo re-run, disclosed; the real-tree run needs `git ls-files`, so the e2e's git-indexed clean copy stands in)
- [x] BD-008 xtask check-registries GATE-REG-01 (FFOREST-REF-528): lib 329 (+25), e2e check_registries 8/8,
  committed tree ok (53 H.1 rows, 1348 register lines, 103 gate rows, 20 §36 gates pending); bead closed (solo
  re-run, disclosed). Fixed 3 plan defects the check found (P4 §28.5 → action_classes.toml, P2 §8.6 →
  dimensionless_params.toml, H.1 hosts owner → §31.10); App. I fixture header re-pointed to the new plan sha
- [x] BD-005 registries/layers.toml (FMT-LAYER-1, 57 modules, 37 edges) + xtask check-layers GATE-LAYER-01
  (FFOREST-REF-524) + `--graph` FMT-LAYERGRAPH-1: lib 360 (+31, incl. the exhaustive 11×11 property), e2e
  check_layers 9/9, committed tree ok (13 packages, 0 inter-row edges today); bead closed (solo re-run, disclosed;
  check-names not re-run on the real tree: rch has no .git)
- [x] BD-626 xtask check-artifacts + `xtask::ci::CHECKS` table + br labels on all 31 WP-00 beads: lib 382 (+22,
  incl. the DAG metamorphic property), e2e check_artifacts 4/4, real tracker ok (31 declared, 59 implementation
  edges); bead closed (solo re-run, disclosed). rch excludes `.beads/`: tests read the copy staged at
  e2e/logs/tracker/ (BD-021's ci must stage it too)
- [x] BD-014 deny.toml + xtask check-deny (FFOREST-REF-518) + std-only gzip/tar reader `xtask::inflate`: lib 413
  (+31, incl. zlib conformance vectors and the required-skips property), e2e check_deny 8/8, real tree ok (0 external
  packages, 0 skips); real-archive run: asupersync-0.7.0 and fsqlite-0.1.19 found to be rider crates by bytes,
  serde and itoa not. Bead closed (solo re-run, disclosed)
- [x] BD-012 xtask check-pins (P-1 FFOREST-REF-518, P-10 FFOREST-REF-529) + check-features (P-5 FFOREST-REF-517) +
  std-only `xtask::sha1` for SHA-1 git tree ids: lib 454 (+41; real git fixture repos incl. a SHA-256 object-format
  repo, tree ids checked against `git rev-parse`, a seeded retrievability property), e2e check_pins 20/20, real tree ok
  (2 workspaces, 0 git pins; 13 forestry packages, 0 gates). stack.rs: a tag-only or missing commit/tree is now 529
  (was a generic decode error). Bead closed (solo re-run, disclosed)
- [x] BD-017 xtask check-lifts (FMT-LIFT-1 registries/lifts.toml; replay with zero fuzz and zero offset; drift
  FFOREST-REF-519, an uncited lift or analogue FFOREST-REF-525) + lift/analogue citations in check-contracts: lib 495
  (+41), e2e check_lifts 12/12 (real nested `cargo test` goldens pass and fail), L-08 (xtask::blake3) seeded with its
  patch and golden `blake3_b3sum::golden_l08`, A-01..A-05 seeded, M0 citations written. L-08 reports `candidate` on the
  real tree until FF-SIM-00 has a FMT-STACK-1 row. Bead closed (solo re-run, disclosed)
- [x] BD-018 FMT-VERBS-1 schema (`xtask::verbs`), registries/verbs.toml with the seven staged substrate rows,
  `xtask check-verbs --static` (malformed row 218; probes 519/523/525 run in-process), FMT-DRIFT-1 record/probe
  verification (`xtask::drift`, digest checked against b3sum) and the verb arm of check-contracts: lib 541 (+46), e2e
  verbs_static 14/14, real tree ok. Bead closed (solo re-run, disclosed)
- [x] BD-019 `xtask substrate-probe` (`xtask::drift::probe`): P-6 drift probe over git stack rows (release-tag
  candidate; NewTag, RetargetedTag, RuntimeIdChanged, ToolchainChanged, LicenceChanged, LiftBlob, CardBlob,
  WorkerEdgeChanged, PinUnreachable), FMT-DRIFT-1 store `docs/delivery/drift/<k>/<probe>.json` (append-only, exact
  re-run returns the prior record), per-move NoOp/RePin with verified GATE-SUB-01/LIFT-01/CARD-01a records, STACK-AMEND
  draft on RePin: lib 572 (+32 probe tests), e2e substrate_probe 11/11. Bead closed (solo re-run, disclosed)
  Post-close fix 0172de7: only an earlier quarter's record feeds RetargetedTag history (same-quarter re-runs re-derive)
- [x] BD-023 GATE-SCOPE-01: check-allowlist measurement mode + shared gate-controls runner (c281f48); record
  4e1fbb61… run 1 Pass on mac-arm64-01 at 0fa28ea (5 planted controls observe 523); e2e 9/9. Outside dsr (owner ruling)
- [x] BD-024 GATE-LAYER-01: check-layers measurement mode, M0-M4 full-graph fixture + generator (67ea528); owner §31.5
  amendment market::basket after woodflow (548afca); record fa18aa2e… run 1 Pass at 548afca (7 controls observe 524)
- [~] BD-025/026 (contracts, registries; both green on main) and BD-446 GATE-LIFT-01 (owner dropped the BD-270 edge)
- [x] check-close-reasons: a gate= close needs a verdict that closes its run (0fa28ea; §36.1)
- [~] BD-027 GATE-SUB-02 code done: `drift::gate_measure` (quarter, at, probe re-derived, moves, undecided_moves,
  repin_without_three_gates), `substrate-probe --record` writes it under `xtask gate record`, recorder clean-checkout
  admits new docs/delivery/drift/ files: lib 577 (+3 measure, +1 gates), e2e gate_sub_02 11/11 (step 10
  close_reason_accepted added after BD-009). OPEN: the real quarter-1 record needs the owner's hosts.toml row
- [x] BD-009 `xtask check-close-reasons` (§0.4/L5): gate= (verified export, own bead, registered run; 240) or
  output=<hex> command=<JSON argv> (one BLAKE3-named file under docs/delivery/artifacts/); duplicates after
  normalisation; 24 unit tests, e2e 9/9. The real tracker failed 17/17 closed rows (prose reasons): each bead's e2e
  was re-run (16 at 2e9eda4, BD-007 at ffdbf8e), its ndjson retained under docs/delivery/artifacts/, and the bead
  re-closed with an output= reason; the real tracker now passes 17/17
- [x] BD-011 `xtask check-runtime-ids` (P-2, §30.5/§30.6): per participating workspace (main, ingest; mcp,
  worker-fsim, experimental once they have a Cargo.toml) the asupersync ids from Cargo.lock + cargo metadata, with
  shortest dependency paths; 515 (>1 id; a non-Main row's crate carrying a runtime into main; zero ids once FF-AS-00
  is admitted), 518 (origin/version vs the row pin; FF-AS-00 resolved features = row features; carried runtimes
  answer to the carrier's pin), 563 (fa / fa-* after normalising, or FF-FA-00's repository as a git source); --json
  P-8 report; 20 unit tests (incl. property), e2e 9/9; real tree exit 0 (main and ingest: 0 ids)
- [x] BD-013 `xtask check-caps` (§30.8, INV-CX-1): resolves every path in every target of both workspaces (use
  trees, aliases, re-exports, globs, `super`/`self`/`crate`, test targets and `#[cfg(test)]` scope) to a canonical path
  and refuses 516 for runtime-only (asupersync, open_child_region, threads, RNG), entropy providers, clock, process,
  S0/K fs/net/env (B3D-WP-00-33 fixture predicate), S0/K build scripts, the three fforest-claim capability paths and
  every stack row's `confined_to`; --json P-8 report; ci row. The real tree had 12 findings, all fixed: fforest-core
  tests embed their fixtures (include_bytes!; the registry corpus check moved to xtask/tests/registry_corpus.rs), and
  xtask spawns no threads (gates stdin written inline, lifts golden output via a temp log, the measure-dir race test
  reworked). Unit tests incl. property; e2e 20/20
- [x] BD-016 FMT-CROSS-1 `registries/crossings.toml` (16 rows: 14 INV-SUB-1 table rows, FA and CLI envelope two-way),
  `xtask check-crossings` (522: main->ingest/worker-fsim/mcp Cargo edges at any target, banned crates in main's lock
  outside FF-AS-00's set, off-list path deps from sealed closures, INV-CX-4 never-named paths, registry defects; 563: FA
  packages in any forestry lock) and `xtask check-formats` (520: sibling types reachable from FMT-doc'd types). 47 unit
  tests incl. determinism/removal property and real `cargo metadata` temp workspaces; e2e 12/12
- [x] BD-015 `xtask check-licences` (§30.7 G-RIDER) and FMT-DISTTGT-1 `registries/distribution_targets.toml` (M0:
  `version = 1`, no rows). Internal mode: every external lock package from the Cargo registry cache by checksum, rider
  crates (root LICENSE*/license-file member, not the manifest field) need an [[archive_licence]] row, rows' archive
  and member bytes and the lines 12–62 rider slice (518/8; a missing .crate exits 5). Release mode `--artifact
  --target`: held rows, unlisted/unapproved/restricted targets, artifact bytes, tar/tar.gz/zip only, root LICENSE
  rule, rider slice (269/7). zip reader added (std); 50 unit tests incl. slice-only property; e2e 15/15
- [x] e2e collectors (15 scripts) find the step marker anywhere in a line: cargo -q's progress dot could prefix a step
  line under rch and drop a passed step (seen once: gate_record.sh 10/11, exit 8)
- [x] BD-020 tests/planted/ (30 fixtures: the 27 listed §30.11/§31.10 negatives, 22 active and 5 pending on BD-750 x2,
  BD-117, BD-077 x2; a second names fixture; controls clean-tree and xtask-tooling-bin) and `xtask planted`: each
  active fixture is applied to a scratch copy of the tree (git ls-files less archives, a fresh git repo), then `xtask
  ci` steps 1-2 run in B3D-WP-00-22 order (`ci::order`), plus the owner's extra run and step 3 when declared. Pass
  means owner code + exit + needle and a nonzero run; a pending fixture fails once its owner closes; results in
  target/planted/results.ndjson. Fixtures reuse the BD-004 .plant/.edit grammar, offline path stand-ins,
  built origin repos (unreachable pin, L-08 replay) and fixture CARGO_HOMEs. Runs sequentially (xtask spawns no
  threads). 19 unit tests; e2e 36/36
- [x] BD-627 `xtask schedule` (§41.2 schedule model, not a ci step) and owner-set `registries/schedule.toml` (the
  fence: runs, default_p50 and owner set; seed, rework_q, default_p90, agent and specialist caps commented out, so the
  real report exits 8 naming them until the owner fills them). Lognormal durations from br `p50:`/`p90:` labels,
  `res:` classes and caps, rework on technical edges, SplitMix64; P10/P50/P90 per milestone closer, critical-path
  bottleneck shares, §40.8 agreement nodes (late ones drawn conditional on elapsed days, with dependents' P90 shift),
  refit per class at >= 10 closed beads. Day 0 = root commit date; now = the export's latest timestamp. Minimal
  `xtask::capabilities` reader (id, beads). 37 unit tests incl. the constant-duration critical-path property; e2e 8/8
- [~] BD-021 `xtask ci` (open: the xtask digest is not re-derived). One command for dsr: refuses a dirty or partial
  checkout and an unregistered host (240); the §31.10 step order (gate checks, registered checks by bead,
  `cargo test --locked` per workspace, `xtask planted`); every step runs, exit = first failing step's (1, signals and
  spawn failures map to 8); outputs kept under target/ci/<commit>/run-<n>-<host>/; FMT-CIRECEIPT-1 receipt appended to
  the commit's `refs/notes/fforest-ci` note (union-merge safe); `ci compare` and `ci verify-receipt [--notes]` (hosts
  read at <old>). docs/delivery/ci_dsr.md has the dsr entry and procedure. Also fixed in `xtask planted` (BD-020): a
  fixture's cargo test now builds into its own target dir (shared artifacts poisoned the clean tree's next test run).
  OPEN: rebuilding xtask from a checkout gives a different digest (debug builds embed the path), so the "xtask digest
  re-derivable" clause needs a reproducible build recipe and a same-os/arch build host
- [x] BD-440 / BD-442 L-01 BLAKE3 and L-03 Philox4x32-10 lifts (a319f86): replayable patches, provenance headers,
  FMT-LIFT-1 rows; goldens generated by the origin crates at FF-SIM-00 (L-01: 10^4 inputs + official test vectors;
  L-03: keyed streams by per-key BLAKE3 + first block, plus Random123 KATs), embedded with include_str!;
  `xtask/golden_gen` regenerates them and check-lifts reports the generator rows met. 969e681: L-01 and L-08 also
  exclude the origin's #[ignore]d timing A/B test (642–761), so check-caps reports 0 findings. e2e 14/14 and 13/13 at
  d8e0da7 (artifacts a7e68ae2…, e8329af3…). Closed b8908cf on re-runs with check-lifts `verified` (FF-SIM-00 row):
  L-01 14/14 (f2d3ac69…), L-03 13/13 (24c3be17…). GATE-LIFT-01 is BD-446's
- [x] BD-441 L-02 deterministic math lift (205b2e4): fs-math det, det/extended, eft, dd, payne →
  fforest-core::lift (9 patches: headers + 19 crate-path rewrites); golden 10^4 Dd sums + sin/cos/tan of 10^4 args
  (5,000 > 2^20) vs origin.json from `golden_gen/run.sh L-02`; L-01/L-03 regenerate byte-identical. e2e 22/22
  (artifact 5cd29b05…). Closed b8908cf on a re-run with check-lifts `verified`: 22/22 (b967c158…)
- [x] BD-443 L-04 fs-eproc lift (6be7971): lib/bernoulli/hardening → fforest-verify::monitors::eproc (7 patches;
  lib.rs 506–842 excluded); golden 10^3 seeded monitor paths (per-path BLAKE3 traces + combinators) vs origin.json
  from `golden_gen/run.sh L-04`; L-01..L-03 regenerate byte-identical. e2e 19/19 (artifact 6c11d6d5…). Closed on a
  re-run with check-lifts `verified`: 19/19 (19ad6333…), after graph_no_fs_crates was narrowed to package names
  (asupersync's `fs_*` test targets had tripped its name scan)
- [x] BD-445 L-06 Sobol/Owen lift (ea7ed47): fs-rand qmc.rs 30–31, 47–217 → fforest-core::lift::qmc (2 patches: header and
  exclusions; Owen re-key onto lift::philox in the origin's word layout); golden Sobol d=1–10 × 10^4 and 16 Owen seeds
  × 1,088 points vs origin.json; e2e 15/15 with check-lifts `verified` (artifact 3cdcaf28…). Code by a forked agent
- [x] FF-SIM-00 (Lift, Main) and (Lift, Ingest) stack rows: Export `frankensim` @ f2cc89fb, tree a74928e5, RemoteRef
  refs/heads/main (owner-approved 2026-12-01). Data/Worker rows stay withheld (constellation revs [U]); FF-FA-00 still
  unpushed (M4). Real-tree check-lifts/check-pins now need the network (offline: `unchecked`, exit 5)
- [x] Layout: every crate under its workspace's `crates/` (680726a); xtask resolves crate dirs through
  `ClosureId::crate_dir`; lift patches re-pinned for the new target paths; open beads' paths rewritten (a880f08;
  closed beads keep the old layout; 26 beads carry a layout note instead where br's size bound or plan fidelity
  requires the old text)
- [x] Repaired on main (d8e0da7): check_contracts_e2e counts the inventory; three planted negatives add their
  dependency under the existing [dependencies]
- [ ] Still failing on main, not from the lead's beads: `cargo clippy -p fforest-core --all-targets -- -D warnings`
  (69 lints in units/, money/, time/, snapshot.rs); e2e/workspace_skeleton.sh `placeholders` step (expects BD-001's
  dependency-free skeleton; real crates now have [dependencies] and fforest-cli a [[bin]])
- [ ] Owner: register two `registries/hosts.toml` rows for `xtask ci` (local and build host, same os/arch so the
  xtask digests can agree) and add the franken_forestry entry from docs/delivery/ci_dsr.md to ~/.config/dsr/repos.yaml
- [ ] Owner: fill `registries/schedule.toml` (seed, rework_q, default_p90, caps.agent, caps.specialist) before the
  first schedule report (B3D-WP-00-27)
- [ ] Owner: add a `registries/hosts.toml` row: `xtask substrate-probe --host <id>` (and BD-027's first quarterly
  drift record) refuses every host until one exists; the real lock has no git rows yet, so the probe observes 0 moves
- [ ] Owner: FF-SIM-00/FF-FA-00 need real commit+tree ids with a pushed ref or a bundle under docs/delivery/bundles/
  before check-pins can verify them (today they carry no git pin); FF-NIX-00/FF-ED25519-00 rows must exist before any
  nix or ed25519* dependency lands (check-pins refuses one with no row)
- [ ] Then follow `br ready` in priority order, and use `bv --robot-plan` to choose among parallel tracks. Mark each
  bead in_progress when started and close it only with evidence (§0.4 close-reason form)

## Bead graph (B5)

- [x] B5 R1 agent: verified (br_check problems=0) and committed in 0e05b62
- [ ] FROZEN after R1: no further polish rounds and no probe; the cross-model agy round is deferred as recorded
  debt. Fix a bead only when implementation exposes a real defect in it. Reason: deliverable count 0 vs 645
  planned beads (anti-ceremony)

## Repo hygiene

- [ ] Push to origin after each bead or small group of beads (Landing the Plane)
- [ ] Update CHANGELOG.md when M0 capabilities land, not on every commit
- [ ] README status banner: change "no code exists" once real crates have content

## Owner items (the user's to decide)

- BD-626 optional downstream reads, left undeclared because declaring them exits 8 by design: BD-004 reads
  FMT-VERBS-1 (BD-018, a descendant) only when the file exists; BD-627 reads reg:capabilities (BD-645) and
  reg:partners (BD-620), both WP-20. Options: keep them undeclared, add an optional-read label form, or reorder
- BD-008 owner-citation reading: a row passes when at least ONE named owner section cites its path (lenient);
  the strict reading (every named section) would flag 4 rows (refusals App. I, protocols §23, dialects §24,
  kernels §27.14). Confirm lenient, or say strict and I will fix those 4 owner cells

- [ ] FF-SIM-00 is on frankensim origin/main: confirm it was intended, then update the plan and the r6_P5 check
- [ ] Six owner rulings in planning/beads/B3_OWNER_QUEUE.md (03-43, 03-71, 07b-13, 07b-16, 15a-07, 20-59)
- [ ] Stray scratch dir "$BUILD_SSD/tmp/brconv/b3/WP-16 /" (trailing space): delete only on the user's exact command
- [ ] The empty nested repo planning/brenner/.git: removing it needs the user's say-so
- [ ] BD-115 owner gates (listed in the bead comment) and the terms_sha256 pin rule the bead lacks
- [ ] FF-SIM-00 / FF-FA-00 tree ids (B3D-WP-00-31(2)): both commits exist in the local clones; the owner supplies them
  (until then L-08 stays `candidate`: check-lifts can replay it only from a FF-SIM-00 pin or `--origin <clone>`)
- [ ] FF-NIX-00 / FF-ED25519-00 pins; FF-ORA versions and licence lines (FF-ORA-CURL row withheld until then)
- [ ] registries/hosts.toml [[host]] rows for each recording machine before the first real `xtask gate record`
- [ ] BD-004: milestone-close ADRs (approval_path/sha256) for M1-M4 rows; OPEN-SCOPE-1 slot-12 ratification if used;
  review the M2-M4 boundaries reading (only fforest-gym::arena kept: "->split" names no crate)
- [ ] .beads/issues.jsonl carries br's `created_by` = the local OS username on every bead and comment (645 rows,
  public since the first beads commit). Options: set a generic br actor for future writes, and/or rewrite the field
  (history keeps the old value unless rewritten); the user's call
- [ ] BD-022: confirm the registered axis `moisture_content` (read from manifest.tsv line 10 at the frankensim pin
  in the local clone) and the module placement `fforest_core::card_conventions` (kept out of `registry` so the
  BD-028 byte-identity test still holds)

## Known infrastructure facts

- rch: a remote Linux build returns foreign artifacts (RCH-E327, exit 102). The darwin worker was refused on
  disk_headroom. e2e builds use a private CARGO_TARGET_DIR with RCH_ALLOW_FOREIGN_ARTIFACTS=1, and cargo test runs
  remotely. `cargo run` also runs remotely: the program's stdout arrives on local stderr followed by an `[RCH]`
  trailer, target/ is not synced (planted e2e inputs go under .scratch/), and the exit code is propagated.
