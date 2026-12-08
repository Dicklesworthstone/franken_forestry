#!/usr/bin/env bash
# BD-099 E2E harness (M0 Week-1 FIADB SQLites + POP_EVAL CSVs & OPEN-DATA-1 logged query).
# Emits honest "blocked" exit-8 JSONL verdicts until full binary CLI fixture/live wiring
# and owner-verified per-state publisher URLs + Week-1 captures exist (B3D-WP-03-36, -82).
set -euo pipefail

MODE="fixture"
if [[ "${1:-}" == "--live" ]]; then
  MODE="live"
fi

LOG_DIR="e2e/logs"
LOG_FILE="${LOG_DIR}/data_week1_fiadb.jsonl"
mkdir -p "${LOG_DIR}"
: > "${LOG_FILE}"

TS="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
ZERO_SHA="0000000000000000000000000000000000000000000000000000000000000000"

emit() {
  local step="$1" expected="$2" observed="$3" verdict="$4" code="$5"
  local line
  printf -v line '{"ts":"%s","bead":"BD-099","mode":"%s","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s}' \
    "${TS}" "${MODE}" "${step}" "${ZERO_SHA}" "${expected}" "${observed}" "${verdict}" "${code}"
  printf '%s\n' "${line}" | tee -a "${LOG_FILE}"
}

if [[ "${MODE}" == "live" ]]; then
  REASON="blocked: live Week-1 FIADB/POP_EVAL verified publisher URLs and BD-115 captures pending (B3D-WP-03-36, -82)"
else
  REASON="blocked: fixture CLI invocation requires built fforest-ingest & pinned sqlite3/fsqlite; run offline unit tests via rch: cargo test --manifest-path ingest/Cargo.toml -p fforest-ingest --lib sources::fiadb::tests"
fi

for step in admit_fixture pending_268 popeval_digest custody_only member_digest tamper_218 evalid_mix_257 query_log idempotent; do
  emit "${step}" "pass" "${REASON}" "blocked" 8
done

exit 8
