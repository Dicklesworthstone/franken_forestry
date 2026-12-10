#!/usr/bin/env bash
# BD-168 e2e: §14.8 GATE-GROW-RECOVER-01 arm probe (5 reps x 5 arms), register_run_slot
# (B3D-WP-00F-a), and xtask check-registries. Never files a gate record.
# Note: recover01_probe reads `--reps N --arm <arm>` on stdin to keep K1 examples s0k-io clean.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/wp05_recover01.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

FAIL=0

sha_str() {
  if command -v shasum >/dev/null 2>&1; then
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  else
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  fi
}

log_row() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  python3 - "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" >> "$LOG" <<'PY'
import json, sys
ts, step, sha, expected, observed, verdict, rc = sys.argv[1:8]
print(json.dumps({
    "ts": ts,
    "bead": "BD-168",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}, separators=(",", ":")))
PY
}

for arm in main zero low height mortality; do
  req="--reps 5 --arm ${arm}"
  sha="$(sha_str "$req")"
  extra_flags=""
  if [[ "$arm" == "zero" ]]; then
    extra_flags="--features t-layer"
  fi
  rc=0
  if [[ -n "$extra_flags" ]]; then
    # shellcheck disable=SC2086
    out="$(printf '%s\n' "$req" | cargo run -q -p fforest-growth --release $extra_flags --example recover01_probe 2>&1)" || rc=$?
  else
    out="$(printf '%s\n' "$req" | cargo run -q -p fforest-growth --release --example recover01_probe 2>&1)" || rc=$?
  fi
  clean_out="$(printf '%s' "$out" | tail -n 1)"
  verdict="fail"
  if [[ "$rc" -eq 0 ]] && [[ "$clean_out" == *"\"arm\":\"${arm}\""* ]] && [[ "$clean_out" == *"\"converged\":5"* ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  log_row "arm_${arm}" "$sha" "rc=0,converged=5" "$clean_out" "$verdict" "$rc"
done

# register_run_slot (B3D-WP-00F-a): append M0 fixture-v1 slot to seeded runs=[] row, then refuse duplicate 240/8.
TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fforest-recover01-slot.XXXXXX")"
mkdir -p "${TMP_DIR}/registries"
cat > "${TMP_DIR}/registries/gates.toml" <<'EOF'
# registries/gates.toml: FMT-GATE-1 gate definitions (§36.1, BD-007), §30.6 TOML subset.
# Commit 1 holds the rows `xtask gate seed` recomputes from the plan (B3D-LEAD-09 (4)); run beads add rows and run
# slots only through `xtask gate record <GATE> --register <row.toml>`. GateDef has no argv: each gate record carries
# its command. A row's `definition` is derive_key("FMT-GATE-1", P-8 JSON of the row, runs included).
[[gate]]
id = "GATE-GROW-RECOVER-01"
claim = "KnownAnswer"
owner = "14.8"
threshold = "Parameter recovery ≥ 90/100 inside the joint χ²_k 2-SE region, M0"
arms = []
operating_curve = []
EOF
cat > "${TMP_DIR}/row.toml" <<'EOF'
[[gate]]
id = "GATE-GROW-RECOVER-01"
claim = "KnownAnswer"
owner = "14.8"
threshold = "Parameter recovery ≥ 90/100 inside the joint χ²_k 2-SE region, M0"
arms = []
operating_curve = []
[[gate.runs]]
milestone = "M0"
scope = "fixture-v1"
EOF

slot_sha="$(sha_str "$(cat "${TMP_DIR}/row.toml")")"
rc1=0
out1="$(cargo run -q -p xtask -- gate record GATE-GROW-RECOVER-01 --register "${TMP_DIR}/row.toml" --repo "${TMP_DIR}" 2>&1)" || rc1=$?
rc2=0
out2="$(cargo run -q -p xtask -- gate record GATE-GROW-RECOVER-01 --register "${TMP_DIR}/row.toml" --repo "${TMP_DIR}" 2>&1)" || rc2=$?
slot_verdict="fail"
if [[ "$rc1" -eq 0 ]] && [[ "$out1" == *"slots appended: (M0, fixture-v1)"* ]] && [[ "$rc2" -eq 8 ]] && [[ "$out2" == *"FFOREST-REF-240"* ]]; then
  slot_verdict="pass"
  slot_rc=0
else
  FAIL=1
  slot_rc=8
fi
log_row "register_run_slot" "$slot_sha" "first=0:slots appended,repeat=8:FFOREST-REF-240" "first=${rc1}:${out1} | repeat=${rc2}:${out2}" "$slot_verdict" "$slot_rc"

# check-registries against repository.
reg_sha="$(sha_str "$(cat registries/gates.toml)")"
reg_rc=0
reg_out="$(cargo run -q -p xtask -- check-registries 2>&1)" || reg_rc=$?
reg_verdict="fail"
if [[ "$reg_rc" -eq 0 ]]; then
  reg_verdict="pass"
else
  FAIL=1
fi
log_row "check_registries" "$reg_sha" "rc=0" "$(printf '%s' "$reg_out" | tail -n 1)" "$reg_verdict" "$reg_rc"

exit "$FAIL"
