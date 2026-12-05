#!/usr/bin/env bash
# E2E verification script for BD-270 (fforest-verify::gates, FMT-GATEREC-1, FMT-GATEADD-1).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${E2E_LOG:-$ROOT/target/e2e/wp08_gates.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

BIN=""
for cand in \
  "${CARGO_TARGET_DIR:-$ROOT/target}/debug/examples/gates_probe" \
  "$ROOT/.rch-target/debug/examples/gates_probe" \
  "$ROOT/target/debug/examples/gates_probe"; do
  if [ -x "$cand" ]; then
    BIN="$cand"
    break
  fi
done

run_probe() {
  if [ -n "$BIN" ]; then
    "$BIN" "$@"
  else
    cargo run -q -p fforest-verify --features t-layer --example gates_probe -- "$@"
  fi
}

FAILURES=0
TMP="$(mktemp -d "${TMPDIR:-/tmp}/wp08_gates.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

sha_of_str() {
  if command -v shasum >/dev/null 2>&1; then
    printf '%s' "$1" | shasum -a 256 | awk '{print $1}'
  else
    printf '%s' "$1" | sha256sum | awk '{print $1}'
  fi
}

sha_file() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    sha256sum "$1" | awk '{print $1}'
  fi
}

log_step() {
  local step="$1" input_sha="$2" expected="$3" observed="$4" verdict="$5" exit_code="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  python3 - "$LOG" "$ts" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import json, sys
path, ts, step, sha, exp, obs, verdict, rc = sys.argv[1:]
row = {
    "ts": ts,
    "bead": "BD-270",
    "step": step,
    "input_sha256": sha,
    "expected": exp,
    "observed": obs,
    "verdict": verdict,
    "exit_code": int(rc),
}
with open(path, "a", encoding="utf-8") as f:
    f.write(json.dumps(row, separators=(",", ":"), sort_keys=True) + "\n")
PY
  if [ "$verdict" != "pass" ]; then
    FAILURES=$((FAILURES + 1))
  fi
}

# Step 1: Revalidate every exported gate record under docs/delivery/gates/ (exit 0).
# Uses --no-git when .git is absent (e.g. stripped remote build copy).
GIT_FLAG=""
if [ ! -d "$ROOT/.git" ]; then
  GIT_FLAG="--no-git"
fi
set +e
OUT1="$(run_probe revalidate --root "$ROOT" $GIT_FLAG 2>&1)"
RC1=$?
set -e
V1="fail"
if [ "$RC1" -eq 0 ] && printf '%s' "$OUT1" | grep -q '"status":"ok"'; then
  V1="pass"
fi
log_step "revalidate_repo_exports" "$(sha_of_str "$ROOT/docs/delivery/gates")" "exit 0 all ok" "rc=$RC1" "$V1" "$RC1"

# Prepare isolated fixture copy from docs/delivery/gates/GATE-SCOPE-01 for planted negatives.
cp -R "$ROOT/docs" "$TMP/docs"
cp -R "$ROOT/registries" "$TMP/registries"

# Step 2: Planted forged execution blob -> exit 8, FFOREST-REF-240.
SCOPE_REC="$TMP/docs/delivery/gates/GATE-SCOPE-01/4e1fbb61195a6d0a6ec940eb3a167d2a6a0038853969d3fbb11533c27fd37acd.json"
OUT_BLOB="$TMP/docs/delivery/gates/GATE-SCOPE-01/blobs/5c745c3bb03d2355814ad2e4340284b369a2602ee6f0861988eeaf524af07a21"
cp "$OUT_BLOB" "$TMP/orig_exec.blob"
printf 'FORGED' > "$OUT_BLOB"
set +e
OUT2="$(run_probe revalidate --root "$TMP" --record 4e1fbb61195a6d0a6ec940eb3a167d2a6a0038853969d3fbb11533c27fd37acd --no-git 2>&1)"
RC2=$?
set -e
V2="fail"
if [ "$RC2" -eq 8 ] && printf '%s' "$OUT2" | grep -q 'FFOREST-REF-240'; then
  V2="pass"
fi
log_step "forged_execution_blob_240" "$(sha_file "$OUT_BLOB")" "exit 8 FFOREST-REF-240" "rc=$RC2 $OUT2" "$V2" "$RC2"
cp "$TMP/orig_exec.blob" "$OUT_BLOB"

# Step 3: Planted missing blob -> exit 8, FFOREST-REF-240.
rm -f "$OUT_BLOB"
set +e
OUT3="$(run_probe revalidate --root "$TMP" --record 4e1fbb61195a6d0a6ec940eb3a167d2a6a0038853969d3fbb11533c27fd37acd --no-git 2>&1)"
RC3=$?
set -e
V3="fail"
if [ "$RC3" -eq 8 ] && printf '%s' "$OUT3" | grep -q 'FFOREST-REF-240'; then
  V3="pass"
fi
log_step "missing_blob_240" "$(sha_file "$SCOPE_REC")" "exit 8 FFOREST-REF-240" "rc=$RC3 $OUT3" "$V3" "$RC3"
cp "$TMP/orig_exec.blob" "$OUT_BLOB"

# Step 4: Closure projection for M0 (exit 0, GATE-SCOPE-01 Closed(Pass,...)).
set +e
OUT4="$(run_probe closure --root "$TMP" --milestone M0 --no-git 2>&1)"
RC4=$?
set -e
V4="fail"
if [ "$RC4" -eq 0 ] && printf '%s' "$OUT4" | grep -q '"gate":"GATE-SCOPE-01"' && printf '%s' "$OUT4" | grep -q 'Closed(Pass,'; then
  V4="pass"
fi
log_step "closure_m0" "$(sha_file "$TMP/registries/gates.toml")" "exit 0 GATE-SCOPE-01 Closed" "rc=$RC4" "$V4" "$RC4"

# Step 5: Revalidate docs/delivery/kills/ (exit 0).
set +e
OUT5="$(run_probe kill --root "$ROOT" --no-git 2>&1)"
RC5=$?
set -e
V5="fail"
if [ "$RC5" -eq 0 ]; then
  V5="pass"
fi
log_step "revalidate_kills_dir" "$(sha_of_str "$ROOT/docs/delivery/kills")" "exit 0" "rc=$RC5 $OUT5" "$V5" "$RC5"

if [ "$FAILURES" -ne 0 ]; then
  echo "wp08_gates.sh: $FAILURES step(s) failed (see $LOG)" >&2
  exit 1
fi
echo "wp08_gates.sh: all 5 steps passed (log: $LOG)"
