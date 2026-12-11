#!/usr/bin/env bash
# BD-165 e2e: §14.8 GATE-GROW-ROLL-01 probe (worlds-100, planted P1-P3, superseding, control C1),
# register_run_slot (B3D-WP-00F-a), and record-export validation when a gate record is present.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/wp05_gate_roll.ndjson}"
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
    "bead": "BD-165",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}, separators=(",", ":")))
PY
}

run_probe() {
  local step="$1" want_rc="$2" want_substr="$3"
  local sha rc out clean_out verdict
  sha="$(sha_str "$step")"
  rc=0
  out="$(printf '%s\n' "$step" | cargo run -q -p fforest-growth --release --example gate_roll_probe 2>&1)" || rc=$?
  clean_out="$(printf '%s' "$out" | tail -n 1)"
  verdict="fail"
  if [[ "$rc" -eq "$want_rc" ]] && [[ "$clean_out" == *"$want_substr"* ]]; then
    verdict="pass"
  else
    FAIL=1
  fi
  log_row "$step" "$sha" "rc=${want_rc},${want_substr}" "$clean_out" "$verdict" "$rc"
}

run_probe "worlds-100"                 0 "\"verdict\":\"Pass\""
run_probe "planted-harvest"            3 "\"refusal_code\":711"
run_probe "planted-mortality-reclass"  3 "\"refusal_code\":711"
run_probe "planted-double-booked"      3 "\"refusal_code\":711"
run_probe "superseding"                0 "\"passed\":true"
run_probe "control-701"                8 "\"refusal_code\":701"

# register_run_slot (B3D-WP-00F-a): append M1 fixture-v1 slot to seeded runs=[] row, then refuse duplicate 240/8.
TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fforest-roll01-slot.XXXXXX")"
trap 'rm -rf "$TMP_DIR"' EXIT
mkdir -p "${TMP_DIR}/registries"
cat > "${TMP_DIR}/registries/gates.toml" <<'EOF'
# registries/gates.toml: FMT-GATE-1 gate definitions (§36.1, BD-007), §30.6 TOML subset.
# Commit 1 holds the rows `xtask gate seed` recomputes from the plan (B3D-LEAD-09 (4)); run beads add rows and run
# slots only through `xtask gate record <GATE> --register <row.toml>`. GateDef has no argv: each gate record carries
# its command. A row's `definition` is derive_key("FMT-GATE-1", P-8 JSON of the row, runs included).
[[gate]]
id = "GATE-GROW-ROLL-01"
claim = "KnownAnswer"
owner = "14.8"
threshold = "Roll-forward identity and planted unbooked flows, M1"
arms = []
operating_curve = []
EOF
cat > "${TMP_DIR}/row.toml" <<'EOF'
[[gate]]
id = "GATE-GROW-ROLL-01"
claim = "KnownAnswer"
owner = "14.8"
threshold = "Roll-forward identity and planted unbooked flows, M1"
arms = []
operating_curve = []
[[gate.runs]]
milestone = "M1"
scope = "fixture-v1"
EOF

slot_sha="$(sha_str "$(cat "${TMP_DIR}/row.toml")")"
rc1=0
out1="$(cargo run -q -p xtask -- gate record GATE-GROW-ROLL-01 --register "${TMP_DIR}/row.toml" --repo "${TMP_DIR}" 2>&1)" || rc1=$?
rc2=0
out2="$(cargo run -q -p xtask -- gate record GATE-GROW-ROLL-01 --register "${TMP_DIR}/row.toml" --repo "${TMP_DIR}" 2>&1)" || rc2=$?
slot_verdict="fail"
slot_rc=8
if [[ "$rc1" -eq 0 ]] && [[ "$out1" == *"slots appended: (M1, fixture-v1)"* ]] && [[ "$rc2" -eq 8 ]] && [[ "$out2" == *"FFOREST-REF-240"* ]]; then
  slot_verdict="pass"
  slot_rc=0
else
  FAIL=1
fi
log_row "register_run_slot" "$slot_sha" "first=0:slots appended,repeat=8:FFOREST-REF-240" "first=${rc1}:${out1} | repeat=${rc2}:${out2}" "$slot_verdict" "$slot_rc"

# record-export: validate newest docs/delivery/gates/GATE-GROW-ROLL-01/*.json.
newest=""
if [[ -d "docs/delivery/gates/GATE-GROW-ROLL-01" ]]; then
  newest="$(ls -t docs/delivery/gates/GATE-GROW-ROLL-01/*.json 2>/dev/null | head -n 1 || true)"
fi
if [[ -n "$newest" ]] && [[ -f "$newest" ]]; then
  rec_sha="$(sha_str "$(cat "$newest")")"
  rec_rc=0
  rec_out="$(python3 - "$newest" <<'PY'
import json, sys
with open(sys.argv[1], "r", encoding="utf-8") as fh:
    doc = json.load(fh)
ok = (
    doc.get("gate") == "GATE-GROW-ROLL-01"
    and doc.get("verdict") == "Pass"
    and doc.get("synthetic") is True
    and doc.get("bead") == "BD-165"
    and doc.get("milestone") == "M1"
    and doc.get("scope") == "fixture-v1"
    and doc.get("n") == 10003
    and doc.get("dispositions") == []
)
print(f"gate={doc.get('gate')} verdict={doc.get('verdict')} synthetic={doc.get('synthetic')} bead={doc.get('bead')} milestone={doc.get('milestone')}")
sys.exit(0 if ok else 1)
PY
)" || rec_rc=$?
  rec_verdict="fail"
  if [[ "$rec_rc" -eq 0 ]]; then
    rec_verdict="pass"
  else
    FAIL=1
  fi
  log_row "record-export" "$rec_sha" "Pass,synthetic=true,BD-165,M1" "$rec_out" "$rec_verdict" "$rec_rc"
else
  rec_sha="$(sha_str "missing-record")"
  FAIL=1
  log_row "record-export" "$rec_sha" "docs/delivery/gates/GATE-GROW-ROLL-01/*.json present" "missing (requires registered-host xtask gate record)" "fail" 3
fi

if [[ "$FAIL" -ne 0 ]]; then
  echo "e2e/wp05_gate_roll.sh FAILED (see $LOG)" >&2
  exit 1
fi
echo "e2e/wp05_gate_roll.sh PASS (log: $LOG)"
