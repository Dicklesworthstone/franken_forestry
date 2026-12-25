#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-e2e/logs/dry_run.jsonl}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

sha256_str() {
  if command -v sha256sum >/dev/null 2>&1; then
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  else
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  fi
}

log_step() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" code="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-306","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

XTASK="${XTASK_BIN:-}"
if [[ -z "$XTASK" ]]; then
  cargo build -q -j 1 --locked -p xtask
  XTASK="target/debug/xtask"
fi

PROBE="${DRY_RUN_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example dry_run_probe
  PROBE="target/debug/examples/dry_run_probe"
fi

TMPDIR_FIX="$(mktemp -d)"
trap 'rm -rf "$TMPDIR_FIX"' EXIT
FAIL=0

# 1. Clean tree check-dry-run -> exit 0
rc=0
"$XTASK" check-dry-run --root "$ROOT" || rc=$?
if [[ "$rc" -eq 0 ]]; then
  log_step "check_dry_run_clean" "$(sha256_str "check-dry-run --root .")" '{"exit":0}' '{"clean":true}' "pass" "$rc"
else
  log_step "check_dry_run_clean" "$(sha256_str "check-dry-run --root .")" '{"exit":0}' '{"clean":false}' "fail" "$rc"
  FAIL=1
fi

# 2. Planted registries: prepare with dry_run = "n/a", and execute without confirm -> 218 / exit 8
cat > "$TMPDIR_FIX/planted_prepare.toml" <<'EOF'
[[verb]]
name = "effect prepare"
aliases = []
cluster = "effect"
milestone = "M1"
kind = "prepare"
action_class = "R2Rotation"
worlds = ["sim"]
caveats = []
input_schema = "t.in"
output_schema = "t.out"
latency_class = "bounded_sync"
default_timeout_s = 30
pagination_supported = false
batch_stdin_supported = false
refusals = ["FFOREST-REF-110"]
exits = [0, 2, 8]
idempotency = "principal+intent"
dry_run = "n/a"
confirm_digest_required = false
examples = ["fforest effect prepare"]
mistakes = []
dont = []
next_action = ""
[verb.mcp]
profile = "ops"
cluster = "effect.ops"
EOF

cat > "$TMPDIR_FIX/planted_execute.toml" <<'EOF'
[[verb]]
name = "effect execute"
aliases = []
cluster = "effect"
milestone = "M1"
kind = "execute"
action_class = "R2Rotation"
worlds = ["sim"]
caveats = []
input_schema = "t.in"
output_schema = "t.out"
latency_class = "bounded_sync"
default_timeout_s = 30
pagination_supported = false
batch_stdin_supported = false
refusals = ["FFOREST-REF-110"]
exits = [0, 2, 8]
idempotency = "principal+intent"
dry_run = "n/a"
confirm_digest_required = false
examples = ["fforest effect execute"]
mistakes = []
dont = []
next_action = ""
[verb.mcp]
profile = "ops"
cluster = "effect.ops"
EOF

rc_p=0
out_p="$("$XTASK" check-dry-run --registry "$TMPDIR_FIX/planted_prepare.toml" 2>&1)" || rc_p=$?
rc_e=0
out_e="$("$XTASK" check-dry-run --registry "$TMPDIR_FIX/planted_execute.toml" 2>&1)" || rc_e=$?
if [[ "$rc_p" -eq 8 && "$out_p" == *'"prepare_dry_run"'* && "$rc_e" -eq 8 && "$out_e" == *'"execute_confirm"'* ]]; then
  log_step "check_dry_run_planted" "$(sha256_str "planted-prepare+execute")" '{"prepare_rc":8,"execute_rc":8}' '{"prepare_caught":true,"execute_caught":true}' "pass" 8
else
  log_step "check_dry_run_planted" "$(sha256_str "planted-prepare+execute")" '{"prepare_rc":8,"execute_rc":8}' "{\"prepare_rc\":$rc_p,\"execute_rc\":$rc_e}" "fail" 8
  FAIL=1
fi

# 3. Fixture prepare --dry-run -> exit 0, ledger head unchanged
rc=0
out3="$("$PROBE" dry-run)" || rc=$?
if [[ "$rc" -eq 0 && "$out3" == *'"head_unchanged":true'* ]]; then
  log_step "dry_run_side_effect_free" "$(sha256_str "dry-run")" '{"exit":0,"head_unchanged":true}' "$out3" "pass" "$rc"
else
  log_step "dry_run_side_effect_free" "$(sha256_str "dry-run")" '{"exit":0,"head_unchanged":true}' "${out3:-null}" "fail" "$rc"
  FAIL=1
fi

# 4. Confirm with returned digest -> exit 0
rc=0
out4="$("$PROBE" confirm-ok)" || rc=$?
if [[ "$rc" -eq 0 && "$out4" == *'"handler_calls":1'* ]]; then
  log_step "confirm_ok" "$(sha256_str "confirm-ok")" '{"exit":0,"handler_calls":1}' "$out4" "pass" "$rc"
else
  log_step "confirm_ok" "$(sha256_str "confirm-ok")" '{"exit":0,"handler_calls":1}' "${out4:-null}" "fail" "$rc"
  FAIL=1
fi

# 5. Superseded citation -> 214 / exit 6, stale_refs == data.plan.changed
rc=0
out5="$("$PROBE" superseded-214)" || rc=$?
if [[ "$rc" -eq 6 && "$out5" == *'"FFOREST-REF-214"'* && "$out5" == *'"stale_eq_changed":true'* ]]; then
  log_step "superseded_214" "$(sha256_str "superseded-214")" '{"exit":6,"code":"FFOREST-REF-214","stale_eq_changed":true}' "$out5" "pass" "$rc"
else
  log_step "superseded_214" "$(sha256_str "superseded-214")" '{"exit":6,"code":"FFOREST-REF-214","stale_eq_changed":true}' "${out5:-null}" "fail" "$rc"
  FAIL=1
fi

# 6. Exact retry on Unknown occurrence -> exit 9
rc=0
out6="$("$PROBE" unknown-retry-9)" || rc=$?
if [[ "$rc" -eq 9 && "$out6" == *'"handler_calls":0'* ]]; then
  log_step "unknown_retry_9" "$(sha256_str "unknown-retry-9")" '{"exit":9,"handler_calls":0}' "$out6" "pass" "$rc"
else
  log_step "unknown_retry_9" "$(sha256_str "unknown-retry-9")" '{"exit":9,"handler_calls":0}' "${out6:-null}" "fail" "$rc"
  FAIL=1
fi

# 7. Changed intent on Prepared -> exit 0 amended, on Reserved -> 314 / exit 6
rc7a=0
out7a="$("$PROBE" changed-prepared)" || rc7a=$?
rc7b=0
out7b="$("$PROBE" changed-reserved-314)" || rc7b=$?
if [[ "$rc7a" -eq 0 && "$out7a" == *'"amended":true'* && "$rc7b" -eq 6 && "$out7b" == *'"FFOREST-REF-314"'* ]]; then
  log_step "changed_intent_prepared_and_reserved" "$(sha256_str "changed-intent")" '{"prepared":0,"reserved":6}' "{\"prepared\":$out7a,\"reserved\":$out7b}" "pass" 0
else
  log_step "changed_intent_prepared_and_reserved" "$(sha256_str "changed-intent")" '{"prepared":0,"reserved":6}' "{\"rc_p\":$rc7a,\"rc_r\":$rc7b}" "fail" 8
  FAIL=1
fi

if [[ "$FAIL" -ne 0 ]]; then
  exit 8
fi
exit 0
