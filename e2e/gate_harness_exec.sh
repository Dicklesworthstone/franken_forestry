#!/usr/bin/env bash
# Wrapper for `xtask gate record <GATE> ... -- e2e/gate_harness_exec.sh <cmd...>`.
# Keeps S0/K0 gate test binaries free of filesystem writes (INV-CX-1 / check-caps):
# forwards stdout/stderr, extracts the canonical P-8 `GATE_MEASURE_JSON:...` line to
# `$FFOREST_GATE_MEASURE` when set, and preserves the wrapped command's exit code.
set -euo pipefail

if [ "$#" -lt 1 ]; then
  echo "usage: e2e/gate_harness_exec.sh <command> [args...]" >&2
  exit 2
fi

TMP_OUT="$(mktemp "${TMPDIR:-/tmp}/fforest-gate-stdout.XXXXXX")"
trap 'rm -f "$TMP_OUT"' EXIT

set +e
"$@" >"$TMP_OUT"
RC=$?
set -e

cat "$TMP_OUT"

if [ -n "${FFOREST_GATE_MEASURE:-}" ]; then
  MATCH_COUNT="$(grep -c '^GATE_MEASURE_JSON:' "$TMP_OUT" || true)"
  if [ "$MATCH_COUNT" -eq 1 ]; then
    grep '^GATE_MEASURE_JSON:' "$TMP_OUT" | sed 's/^GATE_MEASURE_JSON://' | tr -d '\r\n' >"$FFOREST_GATE_MEASURE"
  elif [ "$MATCH_COUNT" -gt 1 ]; then
    echo "gate_harness_exec.sh: expected 1 GATE_MEASURE_JSON line, got $MATCH_COUNT" >&2
    exit 8
  elif [ "$RC" -eq 0 ]; then
    echo "gate_harness_exec.sh: command exited 0 but emitted no GATE_MEASURE_JSON line" >&2
    exit 8
  fi
fi

exit "$RC"
