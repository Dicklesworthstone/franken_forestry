#!/usr/bin/env bash
# BD-032 e2e: Qty/Basis/Moisture law, Ratio canonical text codec, FMT-UNITS-1 registry validation,
# untyped QtyValue refusals (105/109/210/218), and `xtask check-claims` (INV-UNIT-1).
# Run from the repository root: bash e2e/wp01_units.sh
# Writes 11 NDJSON lines to ${E2E_LOG:-target/e2e/wp01_units.ndjson} and stdout.
# Exit 0 iff all 11 steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/wp01_units.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FAIL=0

emit_line() {
  local line="$1"
  printf '%s\n' "$line" | tee -a "$LOG"
}

emit_xtask_step() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts line
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  line="$(python3 -I - "$ts" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import json, sys
print(json.dumps({
    "ts": sys.argv[1],
    "bead": "BD-032",
    "step": sys.argv[2],
    "input_sha256": sys.argv[3],
    "expected": sys.argv[4],
    "observed": sys.argv[5],
    "verdict": sys.argv[6],
    "exit_code": int(sys.argv[7]),
}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
PY
)"
  emit_line "$line"
  if [ "$verdict" != "pass" ]; then
    FAIL=1
  fi
}

run_xtask() {
  if [ -n "${XTASK_BIN:-}" ] && [ -x "${XTASK_BIN}" ]; then
    "$XTASK_BIN" "$@"
  else
    CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
      cargo run --locked --offline -q -j 1 -p xtask -- "$@"
  fi
}

# Steps 1-6, 10-11: run units_probe in single-run batch mode (zero std::fs/env in S0).
set +e
PROBE_OUT="$(CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run --locked -q -j 1 -p fforest-core --example units_probe </dev/null 2>&1)"
PROBE_RC=$?
set -e

TS_NOW="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS_NOW" "$LOG" "$PROBE_RC" "$PROBE_OUT" <<'PY'
import json, sys
ts, log_path, rc, raw = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
rows = []
for line in raw.splitlines():
    s = line.strip()
    if s.startswith('{"bead":"BD-032"'):
        obj = json.loads(s)
        obj["ts"] = ts
        rows.append(obj)
if len(rows) != 8 or rc != 0 or any(r.get("verdict") != "pass" for r in rows):
    sys.stderr.write(f"units_probe failed: rc={rc} rows={len(rows)}\n{raw}\n")
    sys.exit(8)
with open(log_path, "a", encoding="utf-8") as fh:
    for r in rows:
        enc = json.dumps(r, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(enc)
        fh.write(enc + "\n")
PY
if [ $? -ne 0 ]; then
  FAIL=1
fi

# Step 7: xtask check-claims --root crates/xtask/tests/fixtures/claims/planted -> exit 8
PLANTED_ROOT="crates/xtask/tests/fixtures/claims/planted"
SHA7="$(shasum -a 256 "$PLANTED_ROOT/crates/fforest-growth/src/lib.rs" | awk '{print $1}')"
set +e
OUT7="$(run_xtask check-claims --root "$PLANTED_ROOT" 2>&1)"
RC7=$?
set -e
if [ "$RC7" -eq 8 ] && printf '%s' "$OUT7" | grep -qF 'haul_cost' && printf '%s' "$OUT7" | grep -qF 'mass_t'; then
  V7="pass"
else
  V7="fail"
fi
emit_xtask_step "check_claims_planted_bare_f64" "$SHA7" "exit 8 naming crate fforest-growth, fn haul_cost, param mass_t" "$OUT7" "$V7" "$RC7"

# Step 8: xtask check-claims --root crates/xtask/tests/fixtures/claims/stale_row -> exit 8
STALE_ROOT="crates/xtask/tests/fixtures/claims/stale_row"
SHA8="$(shasum -a 256 "$STALE_ROOT/registries/dimensionless_params.toml" | awk '{print $1}')"
set +e
OUT8="$(run_xtask check-claims --root "$STALE_ROOT" 2>&1)"
RC8=$?
set -e
if [ "$RC8" -eq 8 ] && printf '%s' "$OUT8" | grep -qF 'stale allowlist row' && printf '%s' "$OUT8" | grep -qF 'retired_weight'; then
  V8="pass"
else
  V8="fail"
fi
emit_xtask_step "check_claims_stale_row" "$SHA8" "exit 8 naming stale allowlist row retired_weight" "$OUT8" "$V8" "$RC8"

# Step 9: xtask check-claims on clean repo tree -> exit 0
SHA9="$(shasum -a 256 "registries/dimensionless_params.toml" | awk '{print $1}')"
set +e
OUT9="$(run_xtask check-claims 2>&1)"
RC9=$?
set -e
if [ "$RC9" -eq 0 ]; then
  V9="pass"
else
  V9="fail"
fi
emit_xtask_step "check_claims_clean_tree" "$SHA9" "exit 0 on clean repo with registries/dimensionless_params.toml" "$OUT9" "$V9" "$RC9"

exit "$FAIL"
