#!/usr/bin/env bash
# BD-021 e2e: the real `xtask ci` (§31.10, ADR-SCOPE-05), driven by crates/xtask/tests/ci_e2e.rs (an ignored test: the
# ci run's own `cargo test --locked` step would otherwise run it again), which runs the real xtask binary wherever
# cargo runs it (under rch, a remote worker) on a fresh repository holding the working tree, fixture hosts.toml
# (a local and a build row for the running os/arch) and the tracker export: a local-host run (exit 0, receipt note
# binding the canonical xtask it built), the canonical xtask rebuilt from a second copy at another path (same
# SHA-256) and, planted, a plain debug build of both copies (different), a build-host run (second receipt),
# `xtask ci compare` (agree except host and timings), an unregistered host and a dirty tree (240), `verify-receipt`
# on a passing chain (0, the digest re-derived from a rebuild), over forged xtask digests (240) and over a commit
# without a note (240), one planted fixture per check family in one commit (each owning step's code, the run's exit
# its first failing step's), and `verify-receipt` over that failing receipt (240). Three full ci runs: expect tens of
# minutes. Run from the repository root:
# bash e2e/xtask_ci.sh
# bash e2e/xtask_ci.sh --rch   # strict remote run of committed HEAD on Linux x86-64
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/xtask_ci.ndjson.
# Each invocation keeps its own stdout and stderr. An interrupted runner may still own a
# job, so inspect that job before starting another attempt.
# Exit 0 when all 20 steps pass, 8 (spine §S10 verification failure) otherwise.
exec bash "$(dirname "${BASH_SOURCE[0]}")/ci_fixture.sh" xtask_ci "$@"
