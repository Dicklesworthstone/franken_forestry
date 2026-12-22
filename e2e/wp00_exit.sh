#!/usr/bin/env bash
# BD-029 e2e: WP-00 exit — every xtask check wired from commit 1 (GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01,
# GATE-REG-01, GATE-SUB-02), fixture bare repository pre-receive hook running `xtask ci verify-receipt <old> <new>`,
# `xtask schedule` runnable, `xtask check-close-reasons` clean over WP-00, and no `.github/workflows`.
# Driven by crates/xtask/tests/wp00_exit_e2e.rs (an ignored test: step 3 runs `xtask ci`, whose `cargo test --locked`
# step would otherwise run this test again).
# Run from the repository root:
#   bash e2e/wp00_exit.sh
#   bash e2e/wp00_exit.sh --rch   # strict remote run of committed HEAD on Linux x86-64
# Inspect the per-run logs and remote job before retrying an interruption.
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/wp00_exit.ndjson.
# Exit 0 when all 14 steps pass, 8 (spine §S10 verification failure) otherwise.
exec bash "$(dirname "${BASH_SOURCE[0]}")/ci_fixture.sh" wp00_exit "$@"
