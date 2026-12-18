#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$(mktemp -d)"
echo "Week-1 forecast diagnostics in $root" >&2
export CARGO_TARGET_DIR="$root/linux" RCH_ALLOW_FOREIGN_ARTIFACTS=1 RCH_REQUIRE_REMOTE=1
mkdir -p "$CARGO_TARGET_DIR"
rch exec --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked -p fforest-ledger --lib week1_release_cut -- --nocapture >"$root/ledger.log" 2>&1
exec python3 -B e2e/week1_forecast_inputs.py "$root/ledger.log"
