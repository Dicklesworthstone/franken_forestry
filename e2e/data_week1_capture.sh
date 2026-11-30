#!/usr/bin/env bash
# BD-115 e2e: Week-1 raw capture tool, NDJSON log at e2e/logs/data_week1_capture.jsonl.
# Run from anywhere: bash e2e/data_week1_capture.sh
#
# Fixture mode (default) serves e2e/fixtures/week1/ from a local 127.0.0.1 HTTP server and runs twelve steps (plus a
# stall step). It is an integration test of the tool, NOT the live capture; no publisher is contacted.
# Live mode: bash e2e/data_week1_capture.sh --live registries/m0_week1_mirror.toml  (the owner, as fforest-mirror).
# Each step prints one JSON line (ts, bead, step, input_sha256, expected, observed, verdict, exit_code).
# Exit 0 iff every step passes, else 8.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
exec python3 -I "$ROOT/e2e/data_week1_capture.py" "$@"
