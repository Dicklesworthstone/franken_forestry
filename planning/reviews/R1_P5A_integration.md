# R1 integration report: P5A (§30–§32, §34)

Inputs:
- `R1_rulings.md`, the table for the Claude review of P5A and P5B;
- `R1_cc_P5A_P5B.md`;
- `INTEGRATION_NOTES.md` items 24 and 26a–e;
- `MOR_CLAIMS.jsonl`;
- P3C §25 as integrated (`R1_P3C_integration.md`);
- the coordinator's notes on P5B (269 and 553) and on the byte cap.

All sibling facts were re-read with `git show` or read-only commands. No cargo build was run.

**Result.** `plan_parts/P5A.md` went from 950 lines and 82,070 bytes to 931 lines and 82,051 bytes, so it is net-neutral in bytes. The FA-bridge text in §34 fell from about 8.0 KB to about 2.7 KB.

**Checks.**
- `gen_registers.py`: problems=0, with 1,159 ids.
- `assemble_plan.py --check`: problems=0.
- The plan-wide size warning, about 1.17 MB, predates this edit and comes from other parts.
- No prose line is wider than 118 columns.

## Agreed wholeheartedly

- **CC-01. Crossing table (§30.5).**
  - INV-SUB-1 is now a six-row table: Landbase FMT-LB-1, corpus bundle FMT-CORPUS-1 with FMT-DATASRC-1, resolver snapshots FMT-SNAP-1, surfaces FMT-SURF-1, FA JSON FMT-FAINTENT-1 and FMT-ENV-1.
  - File crossings are FMT-CAS-1 objects under `exchange/`, written under P5B's INV-DATA-9 non-agent account, and their digest is re-derived on open (P2 218).
  - GATE-SUB-01 gains `check-crossings`. KILL-SUB-CLOSURES is now keyed on "a crossing the table lacks".
  - Reason: the old wording counted two frozen formats and missed the corpus bundle and the snapshots, so the kill would have fired by construction.
- **CC-03 (P5A side). §34 cut down.**
  - §34 now keeps only three things: the FA pin and release cadence (ADR-FA-05, with FF-FA-00 holding the rev, the binary digest and the exit-table digest), GATE-FA-01 and KILL-FA-BRIDGE, and the ask register.
  - Types, verbs, codes and exits are cited from §25.
  - The duplicate protocol, types, invariants and verbs are gone.
  - P3C already carries everything CC-03 lists: evidence import, cwd confinement, the idempotency key, `binary_digest` and the commit verb. Nothing is missing there.
- **CC-12. Codes.**
  - The sub-range sentence is in §30.9.
  - 523 is now build-time only; runtime is P4 322.
  - 521 is retired to P5B 269, as the coordinator asked. No 269 line was added to P5A's register.
  - 553 is shown as P5B's only live code in 550–559, matching the spine.
- **CC-13. FrankenSim lock.**
  - The committed lock has one asupersync, path-recorded 0.6.2 (`Cargo.lock:117–118`), both at `f2cc89fb85` and at HEAD.
  - The two-id lock is uncommitted (C001).
  - GATE-FSIM-01 and UA-FSIM-12 now test version equality with main through `cargo metadata`.
- **CC-16. Lifts.**
  - L-06 is now `qmc.rs:30–31` plus `:47–217`. It leaves out the imports (`:24–28`), the CBC envelope (`:33–45`) and the lattice (`:219–`).
  - A Gate column was added: L-05 is M1, every other row M0. GATE-LIFT-01 now runs per row.
- **CC-17. Atlas.**
  - The sealer bin row is added, with C015 confirming the sealer is required.
  - `fforest-belief` is added to the M2 row, and growth gains `inventory → fforest-belief` and `fit`.
  - The fforest-core modules `lift`, `sha256`, `canonical`, `registry` and `data_contract` are added.
  - `MilestoneAllowlist.bins` is added, and INV-SCOPE-1 now covers bins.
  - OPEN-GEO-TIFF is now only cited as P3A's.
  - Counts re-derived: 11 crates plus 1 bin; M2 unlocks 13 main crates; ⌈13/8⌉ = 2 waves.
- **CC-18. Verb tables.** The §30.10 and §32.12 verb tables have milestone and kind columns, and §31.9 has inline tags. All verbs run as the agent and none is an effect. The registries that P4 §29.4 lacks are named.
- **CC-21. GATE-INT-FSQL-02 budget.** Each state file gets ≤ 30 min and ≤ 8 GiB peak RSS (ASSUMED). A breach on two runs triggers KILL-SUB-FSQL.
- **CC-22. CardPin.** CardPin carries BLAKE3, and GATE-CARD-01a checks it offline. Blob ids are re-derived only at sync and in drift records (P-6). REF-530 is reworded to match.
- **Item 24.** `KernelCtl.determinism: DeterminismClass` now matches P2 §12.4. INV-CX-2 refuses with P2 220.
- **Items 26a–e.**
  - The FrankenSim wording is fixed.
  - The `[patch]` limit is stated: it applies only within `^0.6.2`, and `=0.6.1` fails to resolve (C004). Collapse needs crates.io fsqlite on ^0.7, or a git rev at or after `2fd94f0f7` (C090).
  - Dependency counts are stated with their method (C091).
  - The repo LICENSE check covers crates published without a LICENSE file (C094).
  - FVS is pinned by release tag `2027.1.1` (C009).

## Agreed somewhat

- **CC-02. Allowlist per closure.**
  - Accepted, with each M0 need given a std-only home or an Oracle tool.
  - The module is `fforest-core::sha256`, not `hash::sha256`, because `fforest-core::lift::hash` is already the BLAKE3 lift (L-01, INV-SCOPE-3). It answers P2 OPEN-LEDGER-1.
  - The planted 404 cites P5B's FFOREST-REF-268 ResolverEndpointUnavailable (exit 5), as the review proposed.
  - Archives use `bsdtar` only.
- **CC-06. sha2 split.**
  - Admission now records transitive effects (P-7), canonical bytes (P-8) and thread pools (P-9). I agree with all three.
  - The review's source for the sha2 split is wrong. With asupersync 0.7.0 alone, the lock walk gives sha2 0.10.9 next to 0.11.1. It also gives eight further duplicate pairs: block-buffer, const-oid, cpufeatures, crypto-common, digest, getrandom, rand_core and syn.
  - All nine pairs are exactly mining's nine skips (`deny.toml:227–243`). Eight come through nkeys 0.4 → ed25519-dalek 2.
  - fsci-sparse and fnx-runtime only add users of sha2 0.10.9; they create no new pair.
  - ed25519-dalek 2.2.0 is therefore already in main, which is noted under OPEN-SUB-ED25519.
- **CC-07. Dependency counts.**
  - Accepted, with `slim-runtime-profile` pinned. The profile narrows every consumer in the graph (`Cargo.toml:196–198`).
  - "≈ 40 required third-party crates in a static walk" is really the direct count, not a walk:
    - 31 non-optional on every target, plus 7 non-wasm, 1 unix and 1 windows, makes 40;
    - on unix that is 39, of which 3 are franken-*.
  - My lock-based upper-bound walk reaches 175 third-party packages across targets. That is about 150 on unix and 144 on Linux.
  - The plan states both figures and how each was counted.
- **CC-10. Rider.**
  - Accepted: the rider decision does not gate M0 exit (R-08), and `doctor` reports it.
  - The empty distribution allowlist is stricter than D-14's "no Restricted Parties". I kept it because the ruling and P5B 269 already encode it.
  - The rider range is `LICENSE:12–62`. C094's `:12–46` cuts off termination, remedies and "Affiliate" (`:46–62`).
  - Nine sibling LICENSE files are byte-identical: sha256 `32a82e0a5754…`, 73 lines each.
    - The review says seven, and C094 lists six.
    - Seven of the nine repositories are consumed; frankentui and franken_mining are not.
- **CC-03 exits.**
  - P5A's old 560 FaPinMismatch was exit 6, as a stale pin. P3C 505 is exit 8.
  - I accept 505 at exit 8, because one code now covers pin, binary and reply drift.
  - That leaves an asymmetry with P5A's stale-pin codes 530 and 534, which stay at exit 6. I note it and did not change it.
- **CC-12, the MCP range.** P5A allocates 570–579 and issues 570 and 571. P4 cannot own them, because `gen_registers.py` gives 500–599 only to P3C, P5A and P5B.

## Not agreed

- **The review's FrankenSim HEAD.** `17e9a9d6f8` is stale; HEAD is now `40fe38f418`, 4 commits past `f2cc89fb85`.
- **The review's "seven" siblings, and C094's `:12–46`.** See CC-10 above.
- **C104's `BUDGET-AMEND-017:35–36`.** The quote is at `:33` at both mining revisions, so `:33` stays.
- **CC-12's "570–579 | P4 allocates" and "553 | §33".** The first is impossible under the block table. For the second, the spine now gives 550–559 to P5B with only 553 live.
- **The worktree idea from my own plan.** `git worktree add` writes into a sibling's `.git`, which INV-UA-1 forbids. The worker uses `git archive` exports instead.

## My additions beyond the review

- **The worker build was unpinned.**
  - FrankenSim names asupersync and frankensqlite by relative path: `Cargo.toml:201`, `crates/fs-matdb-store/Cargo.toml:17` and `fs-ledger/Cargo.toml:19`.
  - FF-SIM-00 now records three revs, and the worker builds `--locked` from `git archive` exports of each (P-1; `Pin::Export`).
  - [U] A triple that builds is found at worker admission. REF-536 covers the failure.
- **New refusal codes.**
  - FFOREST-REF-526 OracleToolUnpinned (exit 6). FF-ORA rows now carry a version and a binary digest, and cover curl, bsdtar and pdftotext.
  - FFOREST-REF-570 McpCliMismatch (exit 6).
  - FFOREST-REF-571 McpEnvelopeLost (exit 5, or 9 after an `execute` verb).
- **Process allowlist.** INV-CX-1 has per-closure exemptions and an explicit list of where `std::process::Command` may appear.
- **New format.** FMT-DISTTGT-1 for `registries/distribution_targets.toml`.
- **Upstream ask.** UA-FSCI-3 now also asks for a LICENSE file in each published crate.
- **Anchor fix.** UA-FSCI-2's anchor is fixed to v0.5.1, `fsci-interpolate/src/lib.rs:6227`; `:6503` was HEAD.

## Register changes

- **Aliases.** ADR-FA-01, -02 and -04 now point to ADR-ACCT-01, -04 and -10. INV-FA-1 and -3 point to INV-ACCT-1 and -3. OPEN-FA-2 points to OPEN-ACCT-2.
- **Retired.**
  - ADR-FA-03: see ADR-FA-05 and ADR-ACCT-01.
  - INV-FA-2: see ADR-ACCT-04.
  - 521: see P5B 269 (exit 7).
  - 560: see P3C 505 (exit 8).
  - 561: see 505 (exit 8) or 506 (exit 9).
  - 562: see 506 (exit 9).
- **New.** ADR-FA-05, 526, 570, 571 and FMT-DISTTGT-1.
- **FMT-FAKEY-1.** Dropped to a comment so that P3C can register it without creating a duplicate id.
- **Section references.** UA-*, FMT-ASK-1 and ADR-UA-01 now point to §34.4.
- **Re-worded.** Texts that changed meaning were re-worded: INV-CX-1, -2 and -4, INV-SUB-1, G-RIDER, 563, the gates, the kills, OPEN-SUB-RIDER, FMT-CARDPIN-1 and UA-FSIM-12.

## Lead items

1. **P3C.**
   - Turn the comment at `P3C.md:1213` into the FMT-FAKEY-1 register line. P5A has dropped its line, so the id is unregistered until then.
   - Change "P5A §34.7" to "P5A §34.3" at `P3C.md:1007` (twice), `:1024` and `:1027`, and in `INTEGRATION_NOTES.md:68`.
   - Narrow OPEN-ACCT-4 to lookup by `idempotency_key`. Pin and cadence are now OPEN-FA-1's and ADR-FA-05's.
2. **P2.** OPEN-LEDGER-1 can close on `fforest-core::sha256`: std-only, checked with FIPS 180-4 vectors and against an Oracle `shasum`. KernelCtl already matches.
3. **P4.**
   - §29.9 should cite P5B 269 instead of 521, and P5A 570 and 571 for transport refusals.
   - §29.4 should add `distribution_targets.toml` (FMT-DISTTGT-1) and the root `franken-stack.lock`.
   - The register line at `P4.md:1685` has "Retired:" in its ID column.
   - The frankentui console has no stack-lock row; it needs one if it is built.
4. **P6.** PM-11, RISK-04 and the OPEN-SUB-RIDER row (`P6_lead.md:111,128,158`) still give the old default ("nothing to Restricted Parties"). They should say: only allowlisted targets, the list starts empty, and the decision is not an M0 exit gate.
5. **P7.**
   - `P7_lead.md:64–65` has the same stale rider default.
   - GATE-LIFT-01 in the M0 discipline list (line 47) should say that its L-05 row is M1.
   - Lines 162–163 cite GATE-FSIM-01 as "(§30)"; it is §32.13.
6. **Spine.**
   - §S9: add the fforest-core modules, growth `fit` and `inventory → fforest-belief`, and `fforest-belief` in the M2 row.
   - §S10: P5A's 5xx wording should also name build discipline (substrate, scope, layers, contracts).
7. **Stale beads (not edited).**
   - WP-00:
     - BD-004: bins and the planted authd bin.
     - BD-010: the FF-FA-00 exit-table digest and the FF-ORA tool digests.
     - BD-012: path dependencies only into exports.
     - BD-013: per-closure caps and the process list.
     - BD-014: the nine skip pairs.
     - BD-015: 269, `:12–62`, the repo LICENSE for crates that ship none, and the empty target allowlist.
     - BD-016: `check-crossings` and 563.
   - WP-01: BD-041, the `KernelCtl.determinism` field.
   - WP-02:
     - BD-072: `slim-runtime-profile`.
     - BD-076: franken_kernel is present transitively and is "never named".
     - BD-077: crossings, skips and the P-7 probes.
   - WP-03: BD-106 says "8 repos"; it should be nine, and the decision is not M0-gating. No bead names GATE-INT-FSQL-02 or its budget.
   - WP-12: BD-405, the 570/571 transport codes and 269.
   - WP-14:
     - BD-445: the L-06 lines.
     - BD-446: per-row milestones.
     - BD-448: BLAKE3 in CardPin.
     - BD-453: the offline BLAKE3 check.
     - BD-454: §34.9 should be §34.4.
     - BD-463: the worker builds from `git archive` exports of three revs.
   - WP-16:
     - BD-508, BD-527 and BD-529: §34.7 should be §34.3, and "pending exposure" should be an `Unknown` slot.
     - BD-502: `fa pin show` should show the binary digest (P3C's bead).
