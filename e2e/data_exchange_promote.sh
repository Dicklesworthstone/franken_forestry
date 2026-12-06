#!/usr/bin/env bash
# §30.5 M0 mirror-role `fforest data exchange promote` / `withdraw` E2E harness (BD-117).
# Logs one JSON line per step to stdout and e2e/logs/data_exchange_promote.jsonl.
# Exits 0 iff all runnable steps pass, 8 on failure.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG_DIR="$ROOT/e2e/logs"
LOG_FILE="$LOG_DIR/data_exchange_promote.jsonl"
mkdir -p "$LOG_DIR"
: > "$LOG_FILE"

FFOREST_BIN="${FFOREST_BIN:-$ROOT/target/debug/fforest}"
INGEST_BIN="${FFOREST_INGEST_BIN:-$ROOT/ingest/target/debug/fforest-ingest}"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fforest-e2e-bd117.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

ts() { date -u +"%Y-%m-%dT%H:%M:%SZ"; }

tree_hash() {
  local d="$1"
  if [[ ! -d "$d" ]]; then
    printf '%s' "empty" | shasum -a 256 | awk '{print $1}'
    return
  fi
  (cd "$d" && find . -type f | LC_ALL=C sort | xargs -r shasum -a 256 2>/dev/null || true) | shasum -a 256 | awk '{print $1}'
}

FAILED=0
emit_step() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" code="$6" before="$7" after="$8"
  local line
  line="$(printf '{"ts":"%s","bead":"BD-117","step":"%s","input_sha256":"%s","expected":"%s","observed":"%s","verdict":"%s","exit_code":%s,"exchange_before":"%s","exchange_after":"%s"}' \
    "$(ts)" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$code" "$before" "$after")"
  printf '%s\n' "$line" | tee -a "$LOG_FILE"
  if [[ "$verdict" != "pass" ]]; then
    FAILED=1
  fi
}

mkdir -p "$WORK_DIR/registries" "$WORK_DIR/staging" "$WORK_DIR/mirror" "$WORK_DIR/exchange"
cp "$ROOT/registries/crossings.toml" "$WORK_DIR/registries/crossings.toml"

if [[ ! -x "$FFOREST_BIN" ]]; then
  emit_step "preflight_bin" "none" "executable fforest binary" "missing:$FFOREST_BIN" "fail" 8 "none" "none"
  exit 8
fi

export FFOREST_DATA_ROOT="$WORK_DIR"
export FFOREST_INGEST_BIN="$INGEST_BIN"

ZERO_DIG="0000000000000000000000000000000000000000000000000000000000000000"
IN_SHA="$(printf '%s' "$ZERO_DIG" | shasum -a 256 | awk '{print $1}')"

# Step: non-mirror role check (330, exit 7, unchanged exchange/)
BEFORE="$(tree_hash "$WORK_DIR/exchange")"
set +e
OUT="$("$FFOREST_BIN" data exchange promote FMT-CORPUS-1 "$ZERO_DIG" --json 2>&1)"
RC=$?
set -e
AFTER="$(tree_hash "$WORK_DIR/exchange")"
if [[ $RC -eq 7 && "$OUT" == *"FFOREST-REF-330"* && "$BEFORE" == "$AFTER" ]]; then
  emit_step "agent_promote" "$IN_SHA" "exit=7,FFOREST-REF-330,unchanged" "exit=$RC" "pass" "$RC" "$BEFORE" "$AFTER"
else
  emit_step "agent_promote" "$IN_SHA" "exit=7,FFOREST-REF-330,unchanged" "exit=$RC" "fail" "$RC" "$BEFORE" "$AFTER"
fi

# Step: non-mirror withdraw --source form (330, exit 7, unchanged exchange/)
printf 'counsel terms record\n' > "$WORK_DIR/evidence.txt"
EV_SHA="$(shasum -a 256 "$WORK_DIR/evidence.txt" | awk '{print $1}')"
BEFORE="$(tree_hash "$WORK_DIR/exchange")"
set +e
OUT_W="$("$FFOREST_BIN" data exchange withdraw --source tx.tfs.ttpt --cause ExcludedTerms --evidence "$WORK_DIR/evidence.txt" --json 2>&1)"
RC_W=$?
set -e
AFTER="$(tree_hash "$WORK_DIR/exchange")"
if [[ $RC_W -eq 7 && "$OUT_W" == *"FFOREST-REF-330"* && "$BEFORE" == "$AFTER" ]]; then
  emit_step "agent_withdraw_source" "$EV_SHA" "exit=7,FFOREST-REF-330,unchanged" "exit=$RC_W" "pass" "$RC_W" "$BEFORE" "$AFTER"
else
  emit_step "agent_withdraw_source" "$EV_SHA" "exit=7,FFOREST-REF-330,unchanged" "exit=$RC_W" "fail" "$RC_W" "$BEFORE" "$AFTER"
fi

# Step: verify --help exposes promote and withdraw
set +e
HELP_OUT="$("$FFOREST_BIN" data exchange --help 2>&1)"
RC_H=$?
set -e
if [[ $RC_H -eq 0 && "$HELP_OUT" == *"data exchange promote"* && "$HELP_OUT" == *"data exchange withdraw"* ]]; then
  emit_step "help_discovery" "none" "exit=0,both_verbs" "exit=$RC_H" "pass" "$RC_H" "$BEFORE" "$AFTER"
else
  emit_step "help_discovery" "none" "exit=0,both_verbs" "exit=$RC_H" "fail" "$RC_H" "$BEFORE" "$AFTER"
fi

# Full mirror-role OS account steps (steps 3-18: promote, withdraw, retry, tamper, pin, symlink,
# presale, scan_leaf_hold, BD-105/BD-107 fixtures) require executing as the real `fforest-mirror`
# UID (no env-var bypass per B3D-WP-03-48). Do NOT fake a "pass" when not running as fforest-mirror.
emit_step "mirror_uid_required" "none" "euid==fforest-mirror" "uid=$(id -u)" "blocked" 7 "$BEFORE" "$AFTER"

if [[ $FAILED -ne 0 ]]; then
  exit 8
fi
exit 0
