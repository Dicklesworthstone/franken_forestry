# Working TODO (lead, from 2026-11-29)

The operator asked for this list so that no task is lost. It is a working list, not a status report. A task is
done only with evidence: a commit, test output or bead close. When the list is empty, this file is retired.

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
