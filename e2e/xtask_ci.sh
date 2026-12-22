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
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5

# Cargo's test runner in the clean RCH export. Never replace a local tracker or
# bundle. The test reads the committed .beads export directly and needs the
# matching history for the nested name and close-reason checks.
if [[ ${1:-} == --worker ]]; then
  bundle=$2
  [[ ! -e .git && "$(git bundle list-heads "$bundle" HEAD)" == "$3 HEAD" ]]
  [[ "$(git hash-object .beads/issues.jsonl)" == "$4" ]]
  shift 4
  mkdir -p e2e/logs/tracker
  ln "$bundle" e2e/logs/tracker/history.bundle
  export CARGO_BUILD_JOBS=2
  exec "$@"
fi

if [[ $# -gt 1 || ( $# == 1 && $1 != --rch ) ]]; then
  echo "usage: bash e2e/xtask_ci.sh [--rch]" >&2
  exit 2
fi
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
run=$(mktemp -d "$LOG_DIR/xtask_ci.XXXXXXXX")
echo "xtask ci e2e logs: $run"
base=
cmd=(cargo test -q -j 2 -p xtask --locked --test ci_e2e)
if [[ ${1:-} == --rch ]]; then
  base=$(git rev-parse --verify 'HEAD^{commit}')
  tracker=$(git rev-parse "$base:.beads/issues.jsonl")
  mkdir -p .scratch
  stage=$(mktemp -d .scratch/xtask-ci.XXXXXXXX)
  bundle="$stage/history.bundle"
  git bundle create "$bundle" HEAD
  [[ "$(git bundle list-heads "$bundle" HEAD)" == "$base HEAD" ]]
  runner="bash e2e/xtask_ci.sh --worker $bundle $base $tracker"
  cmd=(rch --json exec --require-remote --base "$base" --clean-overlay --overlay-path "$bundle" --
       "${cmd[@]}" --target x86_64-unknown-linux-gnu --config profile.test.debug=0
       --config profile.test.incremental=false --config "target.x86_64-unknown-linux-gnu.runner=\"$runner\"")
  echo "xtask ci e2e committed source: $base"
else
  # Working-tree mode for existing callers, including runners that omit .beads and .git.
  mkdir -p e2e/logs/tracker
  cp .beads/issues.jsonl e2e/logs/tracker/issues.jsonl
  if [ -d .git ]; then
    git bundle create e2e/logs/tracker/history.bundle HEAD
  fi
  export CARGO_TARGET_DIR="$ROOT/target/e2e-build/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1
fi

rc=0
"${cmd[@]}" -- --ignored --exact xtask_ci_e2e --nocapture \
  >"$run/xtask_ci.stdout" 2>"$run/xtask_ci.stderr" || rc=$?
python3 -BI e2e/xtask_ci_report.py "$rc" "$run" "$base"
