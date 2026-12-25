#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG="${E2E_LOG:-e2e/logs/jobs.jsonl}"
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
  printf '{"ts":"%s","bead":"BD-810","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%s}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$code" | tee -a "$LOG"
}

PROBE="${JOBS_PROBE_BIN:-}"
if [[ -z "$PROBE" ]]; then
  cargo build -q -j 1 --locked -p fforest-cli --example jobs_probe
  PROBE="target/debug/examples/jobs_probe"
fi

STORE="$(mktemp -d)"
trap 'rm -rf "$STORE"' EXIT
FAIL=0

# 1. accept (--async) -> job.accepted
out1="$("$PROBE" "$STORE" accept-async)"
JOB1="$(printf '%s' "$out1" | sed -n 's/.*"job":"\([^"]*\)".*/\1/p')"
if [[ "$out1" == *'"event":"job.accepted"'* && "$JOB1" == JOB-* ]]; then
  log_step "accept_async" "$(sha256_str "accept-async")" '{"event":"job.accepted"}' "$out1" "pass" 0
else
  log_step "accept_async" "$(sha256_str "accept-async")" '{"event":"job.accepted"}' "${out1:-null}" "fail" 1
  FAIL=1
fi

# 2. wait expiry (--wait 1 on 3s job) -> job.accepted
out2="$("$PROBE" "$STORE" wait-expiry)"
JOB2="$(printf '%s' "$out2" | sed -n 's/.*"job":"\([^"]*\)".*/\1/p')"
if [[ "$out2" == *'"event":"job.accepted"'* && "$JOB2" == JOB-* ]]; then
  log_step "wait_expiry" "$(sha256_str "wait-1-on-3s")" '{"event":"job.accepted","wait_s":1}' "$out2" "pass" 0
else
  log_step "wait_expiry" "$(sha256_str "wait-1-on-3s")" '{"event":"job.accepted","wait_s":1}' "${out2:-null}" "fail" 1
  FAIL=1
fi

# 3. job status until Done
out3="$("$PROBE" "$STORE" step-complete "$JOB1")"
if [[ "$out3" == *'"state":"done"'* ]]; then
  log_step "status_done" "$(sha256_str "$JOB1")" '{"state":"done"}' "$out3" "pass" 0
else
  log_step "status_done" "$(sha256_str "$JOB1")" '{"state":"done"}' "${out3:-null}" "fail" 1
  FAIL=1
fi

# 4. job result twice -> identical bytes and exit
res_a="$("$PROBE" "$STORE" result "$JOB1")"
res_b="$("$PROBE" "$STORE" result "$JOB1")"
if [[ "$res_a" == "$res_b" && "$res_a" == *'"steps_completed":3'* ]]; then
  log_step "result_replay_twice" "$(sha256_str "replay-$JOB1")" '{"identical":true}' "$res_a" "pass" 0
else
  log_step "result_replay_twice" "$(sha256_str "replay-$JOB1")" '{"identical":true}' "${res_a:-null}" "fail" 1
  FAIL=1
fi

# 5. job cancel on fresh job -> Cancelled
out5="$("$PROBE" "$STORE" cancel "$JOB2")"
if [[ "$out5" == *'"state":"cancelled"'* ]]; then
  log_step "cancel_job" "$(sha256_str "cancel-$JOB2")" '{"state":"cancelled"}' "$out5" "pass" 0
else
  log_step "cancel_job" "$(sha256_str "cancel-$JOB2")" '{"state":"cancelled"}' "${out5:-null}" "fail" 1
  FAIL=1
fi

# 6. resume after checkpoint kill -> no double alpha spend or effect send
out6="$("$PROBE" "$STORE" resume-drill)"
if [[ "$out6" == *'"state":"done"'* && "$out6" == *'"alpha_spends":1'* && "$out6" == *'"effect_sends":1'* ]]; then
  log_step "resume_no_respend" "$(sha256_str "resume-4-steps")" '{"state":"done","alpha_spends":1,"effect_sends":1}' "$out6" "pass" 0
else
  log_step "resume_no_respend" "$(sha256_str "resume-4-steps")" '{"state":"done","alpha_spends":1,"effect_sends":1}' "${out6:-null}" "fail" 1
  FAIL=1
fi

# 7. --progress=json heartbeats on stderr + single envelope on stdout
err7="$(mktemp)"
out7="$("$PROBE" "$STORE" progress 2>"$err7")"
hb_lines="$(wc -l < "$err7" | tr -d ' ')"
first_hb="$(head -n 1 "$err7")"
rm -f "$err7"
if [[ "$hb_lines" -ge 4 && "$first_hb" == *'"progress":'* && "$first_hb" == *'"deadline":'* && "$out7" == *'"event":"job.accepted"'* ]]; then
  log_step "progress_heartbeats" "$(sha256_str "progress-json")" '{"heartbeat_lines":4}' "$out7" "pass" 0
else
  log_step "progress_heartbeats" "$(sha256_str "progress-json")" '{"heartbeat_lines":4}' "${out7:-null}" "fail" 1
  FAIL=1
fi

# 8. job result on cancelled job -> degraded, exit 4, Warning job_cancelled
rc8=0
out8="$("$PROBE" "$STORE" result "$JOB2")" || rc8=$?
if [[ "$rc8" -eq 4 && "$out8" == *'"status":"degraded"'* && "$out8" == *'"job_cancelled"'* ]]; then
  log_step "cancelled_result_4" "$(sha256_str "result-$JOB2")" '{"exit":4,"status":"degraded","warning":"job_cancelled"}' "$out8" "pass" "$rc8"
else
  log_step "cancelled_result_4" "$(sha256_str "result-$JOB2")" '{"exit":4,"status":"degraded","warning":"job_cancelled"}' "${out8:-null}" "fail" "$rc8"
  FAIL=1
fi

exit "$FAIL"
