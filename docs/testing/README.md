# Forestry suite review, 15 December 2026

**Eight of twelve workflows have demonstrated regression protection, including six of nine critical workflows.** Three critical gaps remain.

- Mapped inputs (F1) need an independent source compiled with pinned GIS tools, reloaded and checked for areas and routes. The [oracle haul test](../../e2e/oracle_haul.py) runs real ingest and market processes on prepared synthetic CSVs. The recipe tests use a fixture tool probe.
- Company decisions (F11) need an admitted Franken Accounting bridge and a posting reconciled through the next close. Forestry settlement stops at custody and simulated cash.
- Sealed confirmation (F12) needs unseen calibrated worlds and an independent paired policy evaluation.

Prospective forecast resolution (F10) is also open. All 67 rehearsal steps passed using staged observations. The missing check needs an independent later publication.

## Check collection deadlines before building

Run `python3 -BI -m unittest discover -s tests -v` from the repository root.
The [F5 tests](../../tests/test_next_cut.py) compare dispatch windows against
daily cash and credit for 2,156 calendars. They also try the CLI with missing
or invalid deadlines and enumerate small payment and load combinations.
These checks run offline without Cargo or an accounting book.

For the native harvest comparison, run
`rch exec --job -- python3 -I e2e/mill_cash_fa.py --self-test`.
For journal entries and verification after book removal, run
`rch exec --job -- python3 -I e2e/fa_scratch.py --self-test`.
Both commands use simulated sales.

## Results

| Main and ingest default tiers | Baseline `df170ef` | Upgraded `be1dd41` |
| --- | ---: | ---: |
| Selected | 5,749 | 5,828 |
| Passed | 5,693 | 5,773 |
| Failed tests observed | 0 | 0 |
| Ignored | 55 | 55 |
| Unfinished | 1 | 0 |
| Summed test minutes excluding `planted_e2e` | 57.7 | 63.5 |
| Summed test minutes including `planted_e2e` | unknown | 185.6 |

RCH jobs ran disjoint groups. Both workspace attempts hit their deadlines in `planted_e2e`. We kept only completed suites. The dedicated rerun on `d478637`, with identical Rust inputs, passed all 61 active negatives and both clean controls. Five expected pending fixtures matched. The baseline rerun lacked worker capacity.

The 79 additions used 84.0 seconds in total. These include 74 existing tests enabled in 18 examples, four CLI decisions and one settlement case. The four CLI cases used 49.5 seconds. Times sum individual durations, including overlapping tests and their subprocesses. Builds outside tests are excluded. Different worker loads and compilation states prevent attributing the entire difference to the edits.

The most expensive test was `planted_e2e` at 7,325.7 seconds. It spent 6,513.5 seconds in `check-lifts`. Follow-up `ff-wp-00-a5b.15` covers reducing repeated builds while isolating fixture sources. The ledger sweep ran 1,000 seeds in one accumulating journal twice on the same host. Both summaries matched byte for byte with zero lost checkpoints, leaked scopes, partial outputs or replay mismatches. The runs took 706.8 and 811.0 seconds. Splitting the journal would lose accumulated recovery history.

## Planted fixture timing after the review

On the same two-slot RCH worker, the full locked `planted_e2e` command
fell from **107m 55s to 70m 45s**. The input was `3cb1790` with and
without the three-file change from `c9e04ea`. Both runs started with
empty build and lift-origin directories. These are single runs on a
shared worker. They still need a deadline longer than one hour.

| Measured on ts1 | Before | After |
| --- | ---: | ---: |
| Full command, seconds | 6,474.920 | 4,245.096 |
| All 76 check-lifts calls, seconds | 5,715.658 | 3,490.121 |
| Peak target/planted, KiB sampled every five seconds | 2,023,428 | 1,879,324 |

All 1,407 step exits matched, as did the owners, checks, expected
refusals, statuses and exits of all 68 fixtures. Both runs rejected
the tracker copy with BD-117 closed. The raw logs include different
scratch paths and Git object IDs.

Each fixture now gets a fresh workspace build. The first successful
unmodified lift build can supply **only crates.io dependencies** to
later fixtures in that run. The runner checks both locks, copies the
eligible packages into a private directory and leaves freshness checks
to Cargo. Clean controls therefore take longer individually. A
separate verifier run reused 163 registry artifacts and rebuilt all
seven workspace artifacts. Two fixture orders caught changes to the
ingest golden, verifier dependency and Cargo configuration.

## What failures the tests catch

The [purpose map](../../purpose-map.json) records each entry point, input, observable effect and limitation. A reviewed test must run by default, fail twice under each of two distinct reached faults and pass after restoration. **Zero of twelve** had this evidence recorded before the review. Existing projection and replay tests already detected their faults in the baseline CLI suite.

| Flow | Observed effect |
| --- | --- |
| F2 · Stand projection | The saved thinning explanation agrees with production and dated operations after restart. |
| F3 · Treatment | Crew settlements reverse the preferred treatment. Opening cash of 5,999 cents leaves a one-cent gap. Duplicate jobs are refused. |
| F4 · Property | Four capacity bands select the correct stands and discounted values. |
| F5 · Routing | Moving collection across dispatch time changes which mills take the load and whether to harvest. |
| F6 · Settlement | Two deliveries reconcile advances, retained cash, partial payments and release. Rebilling fails. |
| F7 · Evidence | The cut controls visibility. Missing and damaged bytes fail. Repaired evidence replays. |
| F8 · Survey | A one-cent reduction in budget rules out a conditional survey even when its expected fee fits. |
| F9 · Policy | Cash is bound to a policy and a complete trace. Rejection preserves state and retry bytes. |

All [16 faults](faults.json) ran in isolated source copies. Affected default targets caught every fault in a 98-test group. Both initial runs and the restored run passed. A separate 193-test CLI run caught all eight decision faults. The [workflow](workflows.json) and [decision](decisions.json) reports identify the detectors. Only the new reconciliation test in the 98-test group caught omitted retainage on release. These are targeted fault runs. The full workspace did not run under every fault.

The CLI tests use supplied Sim inputs, disposable stores and separate processes. Clock and storage markers for journal setup cannot certify a host, field accuracy or a bank transfer.

## Selection and exclusions

All 5,749 earlier names remain, including distinct runtime and ledger seed sweeps. No demotions, deletions or removal proposals. Static scans found 5,813 Rust tests before and 5,818 after. Generated cases and doctests make Cargo's count different. The one empty placeholder became an account isolation check. Flags for 86 possible mock users, 301 cases without obvious assertions and 55 with simple checks need interpretation. Refusal helpers often assert on the caller's behalf. The 29 matched tests classified as using substitutes took 4.5 seconds. That saving would not justify losing a detector.

- The [verification tier](../../suite-ledger.json) ran 151 tests via `bash e2e/testpit.sh --tests-only`. They run before the seven testpit scenarios, which also passed. Review by 15 March 2027.
- All 55 ignored IDs stayed the same. Separate runs passed 49 covering claims, time, units, market rules, growth recovery, roll-forward, simulated calibration and L-05. The six unverified cases require two recursive CI harnesses, owner-filed measurement scales, a second account with a dedicated sealer directory, promoted landbase data and pinned FVS source.
- Support checks passed for 90 Week 1 tests, 10 inventory tests and 9 pin cases. All 170 tracked E2E shell scripts passed syntax checks. Only the stated scenarios were exercised. This review does not establish hosted CI or release qualification.

## Reproduce the measurement

Use RCH and the pinned nightly with `CARGO_TERM_COLOR=never`. Run each Cargo command on the worker once with `-- --list` and once with `-- -Z unstable-options --format json --report-time`. Capture stdout and stderr together and retain each exit status. Use separate jobs for expensive targets if needed and provide all logs to the converter.

```sh
cargo test -j 2 --locked --no-fail-fast
cargo test -j 2 --locked --no-fail-fast --manifest-path ingest/Cargo.toml

python3 -I e2e/cargo_report.py selected.txt main-list.log ingest-list.log
python3 -I e2e/cargo_report.py --expect selected.txt default.xml main.log ingest.log
```

The converter rejects duplicates, unfinished suites and missing selections. It preserves skipped and failed results. A valid report alone does not establish success.
