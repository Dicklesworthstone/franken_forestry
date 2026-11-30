# Working TODO (lead, from 2026-11-29)

The operator asked for this list so that no task is lost. It is a working list, not a status report. A task is
done only with evidence: a commit, test output or bead close. When the list is empty, this file is retired.

## Now: implementation, in bead order (br ready → critical path)

- [x] BD-001 workspace skeletons: commit 1795ae3, e2e 12/12, bead closed with the log sha256
- [ ] BD-028 std-only TOML registry subset in fforest-core (FFOREST-REF-527): unblocks the registry readers
  (BD-002…BD-010)
- [ ] BD-115 week-1 raw capture of at-risk federal downloads: it is real data and the clock started in month 0, so
  check its scope and disk budget first
- [ ] Then follow `br ready` in priority order, and use `bv --robot-plan` to choose among parallel tracks. Mark each
  bead in_progress when started and close it only with evidence (§0.4 close-reason form)

## Bead graph (B5)

- [ ] B5 R1 agent (export-consistency fix): when it reports, re-run its br_check command, check its patch file,
  and commit its planning changes separately from code
- [ ] FROZEN after R1: no further polish rounds and no probe; the cross-model agy round is deferred as recorded
  debt. Fix a bead only when implementation exposes a real defect in it. Reason: deliverable count 0 vs 645
  planned beads (anti-ceremony)

## Repo hygiene

- [ ] Push to origin after each bead or small group of beads (Landing the Plane)
- [ ] Update CHANGELOG.md when M0 capabilities land, not on every commit
- [ ] README status banner: change "no code exists" once real crates have content

## Owner items (the user's to decide)

- [ ] FF-SIM-00 is on frankensim origin/main: confirm it was intended, then update the plan and the r6_P5 check
- [ ] Six owner rulings in planning/beads/B3_OWNER_QUEUE.md (03-43, 03-71, 07b-13, 07b-16, 15a-07, 20-59)
- [ ] Stray scratch dir "$BUILD_SSD/tmp/brconv/b3/WP-16 /" (trailing space): delete only on the user's exact command
- [ ] The empty nested repo planning/brenner/.git: removing it needs the user's say-so

## Known infrastructure facts

- rch: a remote Linux build returns foreign artifacts (RCH-E327, exit 102). The darwin worker was refused on
  disk_headroom. e2e builds use a private CARGO_TARGET_DIR with RCH_ALLOW_FOREIGN_ARTIFACTS=1, and cargo test runs
  remotely.
