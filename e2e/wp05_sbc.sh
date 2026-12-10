#!/usr/bin/env bash
# BD-162 e2e: §14.8 GATE-GROW-SBC-01 unit suite, register_run_slot (B3D-WP-00F-a), and
# xtask gate record / export verification (reports recorded verdict honestly without forcing).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

LOG="${E2E_LOG:-target/e2e/wp05_sbc.ndjson}"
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
    "bead": "BD-162",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}, separators=(",", ":")))
PY
}

# Step 1: inventory::sbc::tests unit suite.
s1_sha="$(sha_str "$(cat crates/fforest-growth/src/inventory/sbc.rs)")"
rc1=0
out1="$(cargo test -q -p fforest-growth --lib -- inventory::sbc::tests 2>&1)" || rc1=$?
v1="fail"
if [[ "$rc1" -eq 0 ]]; then
  v1="pass"
else
  FAIL=1
fi
log_row "unit_suite" "$s1_sha" "rc=0" "$(printf '%s' "$out1" | tail -n 2 | tr '\n' ' ')" "$v1" "$rc1"

# Step 2: register_run_slot (B3D-WP-00F-a) against fixture registry with runs=[].
TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fforest-sbc01-slot.XXXXXX")"
mkdir -p "${TMP_DIR}/registries"
cat > "${TMP_DIR}/registries/gates.toml" <<'EOF'
# registries/gates.toml: FMT-GATE-1 gate definitions (§36.1, BD-007), §30.6 TOML subset.
# Commit 1 holds the rows `xtask gate seed` recomputes from the plan (B3D-LEAD-09 (4)); run beads add rows and run
# slots only through `xtask gate record <GATE> --register <row.toml>`. GateDef has no argv: each gate record carries
# its command. A row's `definition` is derive_key("FMT-GATE-1", P-8 JSON of the row, runs included).
[[gate]]
id = "GATE-GROW-SBC-01"
claim = "KnownAnswer"
owner = "14.8"
threshold = "Simulation-based calibration of assimilation, M0"
arms = []
operating_curve = []
EOF
cat > "${TMP_DIR}/row.toml" <<'EOF'
[[gate]]
id = "GATE-GROW-SBC-01"
claim = "KnownAnswer"
owner = "14.8"
threshold = "Simulation-based calibration of assimilation, M0"
arms = []
operating_curve = []
[[gate.runs]]
milestone = "M0"
scope = "fixture-v1"
EOF

slot_sha="$(sha_str "$(cat "${TMP_DIR}/row.toml")")"
r_a=0
o_a="$(cargo run -q -p xtask -- gate record GATE-GROW-SBC-01 --register "${TMP_DIR}/row.toml" --repo "${TMP_DIR}" 2>&1)" || r_a=$?
r_b=0
o_b="$(cargo run -q -p xtask -- gate record GATE-GROW-SBC-01 --register "${TMP_DIR}/row.toml" --repo "${TMP_DIR}" 2>&1)" || r_b=$?
v_slot="fail"
if [[ "$r_a" -eq 0 ]] && [[ "$o_a" == *"slots appended: (M0, fixture-v1)"* ]] && [[ "$r_b" -eq 8 ]] && [[ "$o_b" == *"FFOREST-REF-240"* ]]; then
  v_slot="pass"
  rc_slot=0
else
  FAIL=1
  rc_slot=8
fi
log_row "register_run_slot" "$slot_sha" "first=0:slots appended,repeat=8:FFOREST-REF-240" "first=${r_a}:${o_a} | repeat=${r_b}:${o_b}" "$v_slot" "$rc_slot"

# Step 3: record GATE-GROW-SBC-01 via xtask gate record (uses e2e/gate_harness_exec.sh).
head_sha="$(git rev-parse HEAD)"
rec_rc=0
rec_out="$(cargo run -q -p xtask -- gate record GATE-GROW-SBC-01 --milestone M0 --scope fixture-v1 --bead BD-162 -- e2e/gate_harness_exec.sh cargo test -p fforest-growth --release --lib -- --ignored --nocapture gate_grow_sbc_01 2>&1)" || rec_rc=$?
v_rec="fail"
if [[ "$rec_rc" -eq 0 ]]; then
  v_rec="pass"
else
  FAIL=1
fi
log_row "gate_record" "$head_sha" "rc=0,FMT-GATEREC-1 exported" "$(printf '%s' "$rec_out" | tail -n 3 | tr '\n' ' ')" "$v_rec" "$rec_rc"

# Step 4: verify exported record fields and idempotent measurements digest.
latest="$(ls -t docs/delivery/gates/GATE-GROW-SBC-01/*.json 2>/dev/null | head -n 1 || true)"
if [[ -n "$latest" ]]; then
  exp_sha="$(sha_str "$(cat "$latest")")"
  ver_rc=0
  ver_out="$(cargo run -q -p xtask -- gate verify "$latest" 2>&1)" || ver_rc=$?
  fields_msg="$(python3 - "$latest" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1], "rb"))
ok = (
    rec.get("gate") == "GATE-GROW-SBC-01"
    and rec.get("milestone") == "M0"
    and rec.get("scope") == "fixture-v1"
    and rec.get("synthetic") is True
    and rec.get("n") == 1000
    and rec.get("bead") == "BD-162"
)
print(("OK:" if ok else "BAD:") + f"verdict={rec.get('verdict')} n={rec.get('n')} measurements={rec.get('measurements')}")
PY
  )"
  if [[ "$ver_rc" -eq 0 ]] && [[ "$fields_msg" == OK:* ]]; then
    log_row "export_verify" "$exp_sha" "verified M0 fixture-v1 n=1000 synthetic=true bead=BD-162" "${ver_out} | ${fields_msg}" "pass" 0
  else
    FAIL=1
    log_row "export_verify" "$exp_sha" "verified M0 fixture-v1 n=1000 synthetic=true bead=BD-162" "${ver_out} | ${fields_msg}" "fail" "${ver_rc:-8}"
  fi
else
  FAIL=1
  log_row "export_verify" "$head_sha" "export under docs/delivery/gates/GATE-GROW-SBC-01/" "missing export" "fail" 8
fi

exit "$FAIL"
