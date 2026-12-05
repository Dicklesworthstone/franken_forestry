#!/usr/bin/env bash
# Companion E2E verification suite for the 2026-12-04 reality-check bridge beads
# (ff-d9ea, ff-0r08, ff-czrf, ff-x1dw).
#
# Runs the real `fforest` and `xtask` binaries, the full AGENTS.md static check
# suite (plus check-programs, check-partners, api-listing --check), clippy -D
# warnings across fforest-core/fforest-cli/fforest-gym, and beads graph checks.
#
# Emits structured NDJSON to ${FF_E2E_LOG:-target/e2e/reality_check_bridge.ndjson}
# without silencing stderr on failures.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

LOG="${FF_E2E_LOG:-target/e2e/reality_check_bridge.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

TMP="$(mktemp -d "${TMPDIR:-/tmp}/ff_bridge_e2e.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

PASS_COUNT=0
FAIL_COUNT=0

emit_step() {
  local step="$1"
  local input_str="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local exit_code="$6"
  python3 - "$LOG" "$step" "$input_str" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import datetime, hashlib, json, sys
log_path, step, input_str, expected, observed, verdict, exit_code = sys.argv[1:8]
rec = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "ff-x1dw",
    "step": step,
    "input_sha256": hashlib.sha256(input_str.encode("utf-8")).hexdigest(),
    "expected": expected,
    "observed": observed[:1200],
    "verdict": verdict,
    "exit_code": int(exit_code),
}
with open(log_path, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(rec, sort_keys=True) + "\n")
PY
  if [[ "$verdict" == "pass" ]]; then
    PASS_COUNT=$((PASS_COUNT + 1))
    printf '[PASS] %s (exit=%s)\n' "$step" "$exit_code"
  else
    FAIL_COUNT=$((FAIL_COUNT + 1))
    printf '[FAIL] %s (exit=%s): expected=%s observed=%s\n' "$step" "$exit_code" "$expected" "$observed" >&2
  fi
}

run_expect() {
  local step="$1"
  local expect_exit="$2"
  local expect_substr="$3"
  shift 3
  local out_file="$TMP/${step}.out"
  local err_file="$TMP/${step}.err"
  local cmd_str="$*"
  "$@" >"$out_file" 2>"$err_file"
  local rc=$?
  local combined
  combined="$(cat "$out_file"; if [[ -s "$err_file" ]]; then printf '\n[stderr]\n'; cat "$err_file"; fi)"
  local ok=1
  if [[ "$rc" -ne "$expect_exit" ]]; then
    ok=0
  fi
  if [[ -n "$expect_substr" ]] && ! grep -Fq -- "$expect_substr" "$out_file" "$err_file"; then
    ok=0
  fi
  if [[ "$ok" -eq 1 ]]; then
    emit_step "$step" "$cmd_str" "exit=$expect_exit contains=$expect_substr" "${combined//$'\n'/ | }" "pass" "$rc"
  else
    emit_step "$step" "$cmd_str" "exit=$expect_exit contains=$expect_substr" "${combined//$'\n'/ | }" "fail" "$rc"
    printf -- '--- %s stdout ---\n' "$step" >&2
    cat "$out_file" >&2
    printf -- '--- %s stderr ---\n' "$step" >&2
    cat "$err_file" >&2
  fi
}

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
FFOREST_BIN="${FFOREST_BIN:-$TARGET_DIR/debug/fforest}"
XTASK_BIN="${XTASK_BIN:-$TARGET_DIR/debug/xtask}"

if [[ "${SKIP_BUILD:-0}" != "1" ]] || [[ ! -x "$FFOREST_BIN" ]] || [[ ! -x "$XTASK_BIN" ]]; then
  run_expect "build_binaries" 0 "" cargo build -j 2 --locked -p fforest-cli -p xtask
fi

SHADOW="shadow:syn-bridge-e2e"

# 1. fforest --help lists all four wired M0 clusters without leaking locked names.
run_expect "cli_help_clusters" 0 "claim show" "$FFOREST_BIN" --help
for verb in "ledger head" "claim refclass list" "units cards" "substrate scope status"; do
  step_key="cli_help_has_${verb// /_}"
  run_expect "$step_key" 0 "$verb" "$FFOREST_BIN" --help
done
# Verify locked verbs do not leak into --help
if "$FFOREST_BIN" --help | grep -Fq "substrate drift record"; then
  emit_step "cli_help_no_locked_leak" "$FFOREST_BIN --help" "no locked verb names" "found substrate drift record" "fail" 1
else
  emit_step "cli_help_no_locked_leak" "$FFOREST_BIN --help" "no locked verb names" "clean" "pass" 0
fi

# 2. Representative positive & negative invocations across claim / units / substrate.
run_expect "cli_units_cards" 0 '"constants"' \
  "$FFOREST_BIN" units cards --from Mass:scale.v1:Green --to Mass:scale.v1:OvenDry \
  --support region=us-se --limit 10 --world "$SHADOW" --json
run_expect "cli_units_calendar_missing_selector_110" 2 "FFOREST-REF-110" \
  "$FFOREST_BIN" units calendar show --world "$SHADOW" --json
run_expect "cli_units_show_missing_world_110" 2 "FFOREST-REF-110" \
  "$FFOREST_BIN" units show "$TMP/nonexistent.claim" --json

run_expect "cli_claim_refclass_list" 0 "[]" \
  "$FFOREST_BIN" claim refclass list --world "$SHADOW" --json
run_expect "cli_claim_refclass_list_paginated" 0 '"total":0' \
  "$FFOREST_BIN" claim refclass list --limit 5 --cursor 0 --world "$SHADOW" --json
run_expect "cli_claim_refclass_show_unknown_110" 2 "FFOREST-REF-110" \
  "$FFOREST_BIN" claim refclass show rc-does-not-exist --world "$SHADOW" --json
run_expect "cli_claim_refclass_real_via_env_308" 7 "FFOREST-REF-308" \
  env FFOREST_WORLD="real:syn-bridge-e2e" "$FFOREST_BIN" claim refclass list --json

run_expect "cli_substrate_status" 0 '"count":' \
  "$FFOREST_BIN" substrate status --world "$SHADOW" --json
run_expect "cli_substrate_status_bad_closure_110" 2 "FFOREST-REF-110" \
  "$FFOREST_BIN" substrate status --closure Bogus --world "$SHADOW" --json
run_expect "cli_substrate_scope_status" 0 '"active":"M0"' \
  "$FFOREST_BIN" substrate scope status --world "$SHADOW" --json
run_expect "cli_substrate_lift_list" 0 '"count":1' \
  "$FFOREST_BIN" substrate lift list --id L-03 --world "$SHADOW" --json
run_expect "cli_substrate_crate_contract" 0 '"Refusals"' \
  "$FFOREST_BIN" substrate crate contract fforest-core --section refusals --world "$SHADOW" --json
run_expect "cli_substrate_drift" 0 '"count":' \
  "$FFOREST_BIN" substrate drift --since 2026-01-01 --world "$SHADOW" --json
run_expect "cli_substrate_drift_record_locked_110" 2 "FFOREST-REF-110" \
  "$FFOREST_BIN" substrate drift record --world "$SHADOW" --json
run_expect "cli_substrate_lift_verify_locked_110" 2 "FFOREST-REF-110" \
  "$FFOREST_BIN" substrate lift verify --world "$SHADOW" --json

# 3. Full AGENTS.md static check sweep (+ check-claims, check-programs, check-partners, check-det, api-listing).
for chk in allowlist artifacts caps claims contracts crossings deny features formats generated \
           layers licences refusals registries runtime-ids stack det programs partners; do
  run_expect "xtask_check_${chk}" 0 "ok" "$XTASK_BIN" "check-${chk}"
done
if [[ -n "${FF_NAMES_ROOT:-}" ]]; then
  run_expect "xtask_check_names" 0 "ok" "$XTASK_BIN" check-names --root "$FF_NAMES_ROOT"
else
  run_expect "xtask_check_names" 0 "ok" "$XTASK_BIN" check-names
fi
run_expect "xtask_check_verbs_static" 0 "ok" "$XTASK_BIN" check-verbs --static
if [[ -n "${FF_NAMES_ROOT:-}" ]]; then
  run_expect "xtask_check_close_reasons" 0 "0 failures" "$XTASK_BIN" check-close-reasons --root "$FF_NAMES_ROOT"
else
  run_expect "xtask_check_close_reasons" 0 "0 failures" "$XTASK_BIN" check-close-reasons
fi
run_expect "xtask_api_listing_check" 0 "api-listing fforest-core sha256:" \
  "$XTASK_BIN" api-listing --check --target-dir "$TMP/rustdoc-target"

# 4. Clippy -D warnings across fforest-core, fforest-claim, fforest-cli, fforest-gym, xtask.
run_expect "clippy_core_claim_cli_gym_xtask" 0 "" \
  cargo clippy -j 2 --locked -p fforest-core -p fforest-claim -p fforest-cli -p fforest-gym -p xtask --all-targets -- -D warnings

# 5. Beads graph integrity (br_check.py + br dep cycles).
BR_ROOT="${FF_BR_ROOT:-$ROOT}"
run_expect "br_check_b3" 0 "problems=0" python3 -I "$ROOT/planning/tools/br_check.py" --workspace "$BR_ROOT" --phase B3
if [[ "${ALLOW_MISSING_BR_DB:-0}" != "1" ]] && command -v br >/dev/null 2>&1 && [[ -f "$BR_ROOT/.beads/beads.db" ]]; then
  run_expect "br_dep_cycles" 0 "cycles=0" bash -c 'br dep cycles --json | python3 -I -c "import json,sys; d=json.load(sys.stdin); c=d.get(\"count\",-1); print(f\"cycles={c}\"); sys.exit(0 if c==0 else 8)"'
elif [[ "${ALLOW_MISSING_BR_DB:-0}" == "1" ]]; then
  # Verify cycle-freedom directly on .beads/issues.jsonl in pure Python on remote rch workers where .beads/beads.db is not synced.
  run_expect "br_dep_cycles_jsonl" 0 "cycles=0" python3 -I - "$BR_ROOT/.beads/issues.jsonl" <<'PY'
import json, sys
adj = {}
for line in open(sys.argv[1], encoding="utf-8"):
    if not line.strip():
        continue
    row = json.loads(line)
    if row.get("status") == "closed":
        continue
    u = row["id"]
    adj.setdefault(u, [])
    for d in row.get("dependencies", []):
        v = d.get("depends_on_id")
        if v:
            adj[u].append(v)
state = {}
cycles = 0
def dfs(u):
    global cycles
    state[u] = 1
    for v in adj.get(u, []):
        if v not in adj:
            continue
        if state.get(v, 0) == 1:
            cycles += 1
        elif state.get(v, 0) == 0:
            dfs(v)
    state[u] = 2
for n in list(adj):
    if state.get(n, 0) == 0:
        dfs(n)
print(f"cycles={cycles}")
sys.exit(0 if cycles == 0 else 8)
PY
else
  emit_step "br_dep_cycles" "br dep cycles --json" '"count": 0' "br or .beads/beads.db not present" "fail" 127
fi

printf 'reality_check_bridge: pass=%d fail=%d log=%s\n' "$PASS_COUNT" "$FAIL_COUNT" "$LOG"
[[ "$FAIL_COUNT" -eq 0 ]]
