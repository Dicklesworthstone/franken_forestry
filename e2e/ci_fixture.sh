#!/usr/bin/env bash
# Shared driver for the two ignored tests that run xtask ci. Each invocation
# owns its console files. A lost connection can leave a live remote job, so
# retain its identity and never start another copy on an unexpected exit.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 5
fixture=${1:-}
case "$fixture" in
  xtask_ci) target=ci_e2e ;;
  wp00_exit) target=wp00_exit_e2e ;;
  *) echo "unknown CI fixture: $fixture" >&2; exit 2 ;;
esac
shift

# Cargo's test runner executes in a clean RCH export. The bundle supplies
# history for gate verification. Never replace a local tracker or bundle.
if [[ ${1:-} == --worker ]]; then
  [[ $# -ge 5 && ! -e .git && -f .beads/issues.jsonl ]]
  bundle=$2
  [[ "$(git bundle list-heads "$bundle" HEAD)" == "$3 HEAD" ]]
  [[ "$(git hash-object .beads/issues.jsonl)" == "$4" ]]
  shift 4
  mkdir -p e2e/logs/tracker
  ln "$bundle" e2e/logs/tracker/history.bundle
  export CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2
  exec "$@"
fi

if [[ $# -gt 1 || ( $# == 1 && $1 != --rch ) ]]; then
  echo "usage: bash e2e/$fixture.sh [--rch]" >&2
  exit 2
fi
logs="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$logs"
run=$(mktemp -d "$logs/$fixture.XXXXXXXX")
echo "$fixture e2e logs: $run"
base=
tree=
cmd=(cargo test -q -j 2 -p xtask --locked --test "$target")
if [[ ${1:-} == --rch || ${RCH_REQUIRE_REMOTE:-} == 1 ]]; then
  base=$(git rev-parse --verify 'HEAD^{commit}')
  tree=$(git rev-parse "$base^{tree}")
  tracker=$(git rev-parse "$base:.beads/issues.jsonl")
  mkdir -p .scratch
  stage=$(mktemp -d ".scratch/$fixture.XXXXXXXX")
  bundle="$stage/history.bundle"
  # Both fixtures need the same history. Publish a complete bundle once per
  # commit so a retry doesn't spend its admission window repacking it.
  cached=".scratch/ci-history-$base.bundle"
  if [[ -f "$cached" ]]; then
    ln "$cached" "$bundle"
  else
    git bundle create "$bundle" HEAD
    [[ "$(git bundle list-heads "$bundle" HEAD)" == "$base HEAD" ]]
    ln "$bundle" "$cached" 2>/dev/null || [[ -f "$cached" ]]
  fi
  [[ "$(git bundle list-heads "$bundle" HEAD)" == "$base HEAD" ]]
  runner="bash e2e/$fixture.sh --worker $bundle $base $tracker"
  cmd+=(--target x86_64-unknown-linux-gnu --config profile.test.debug=0
        --config profile.test.incremental=false --config "target.x86_64-unknown-linux-gnu.runner=\"$runner\"")
  echo "$fixture e2e committed source: $base"
else
  # Working-tree mode for existing callers, including runners that omit .beads and .git.
  mkdir -p e2e/logs/tracker
  cp .beads/issues.jsonl e2e/logs/tracker/issues.jsonl
  if [[ -d .git ]]; then
    git bundle create e2e/logs/tracker/history.bundle HEAD
  fi
  export CARGO_TARGET_DIR="$PWD/target/e2e-build/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1
fi

cmd+=(-- --ignored --exact "${fixture}_e2e" --nocapture)
rc=0
if [[ -n $base ]]; then
  rch --json exec --require-remote --base "$base" --clean-overlay --overlay-path "$bundle" -- "${cmd[@]}" \
    >"$run/$fixture.stdout" 2>"$run/$fixture.stderr" || rc=$?
else
  "${cmd[@]}" >"$run/$fixture.stdout" 2>"$run/$fixture.stderr" || rc=$?
fi
python3 -BI e2e/xtask_ci_report.py "$rc" "$run" "$base" "$fixture" "$tree" "${cmd[@]}"
