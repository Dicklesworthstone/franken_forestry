#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
log_path="${E2E_LOG:-target/e2e/wp01_stamps.ndjson}"
mkdir -p "$(dirname "$log_path")"
: > "$log_path"
for step in as_of_no_leak_fixture lookahead_refuses_108 as_published_one_vintage \
  absent_cell_excluded for_period_boundaries snapshot_id_golden \
  snapshot_witness_invariant docref_golden_stored docref_golden_reference_only; do
  printf '{"step":"%s"}' "$step" | cargo run --offline -q -p fforest-core --example stamps_probe | tee -a "$log_path"
done
