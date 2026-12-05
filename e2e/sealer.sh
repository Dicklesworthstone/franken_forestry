#!/usr/bin/env bash
# BD-081 E2E verification for the live `fforest-sealer` Unix socket protocol:
# - Missing principals file -> 218 (exit 8), no socket bound
# - Mismatched sealer_uid -> 330 (exit 7), no socket bound
# - Live Unix socket: status, unpowered estimate -> 613/3, powered estimate -> Quote,
#   commit -> index 1 + JobId, exact retry -> idempotent same index & JobId,
#   changed bytes under same quote -> 625/6, early receipt -> 629/6 with retry_after_s,
#   tag-4 mill_key from fforest-mirror -> mode 0400 custody file, tag-4 from agent -> 330/7.
#
# Usage: FF_E2E_LOG=target/e2e/sealer.ndjson bash e2e/sealer.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/sealer.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

SEALER_BIN="${FFOREST_SEALER_BIN:-}"
if [[ -z "$SEALER_BIN" ]]; then
  for cand in "${CARGO_TARGET_DIR:-$ROOT/target}/debug/fforest-sealer" "$ROOT/.rch-target/debug/fforest-sealer" "$ROOT/target/debug/fforest-sealer" "$ROOT/target/release/fforest-sealer"; do
    if [[ -x "$cand" ]]; then
      SEALER_BIN="$cand"
      break
    fi
  done
fi
if [[ -z "$SEALER_BIN" || ! -x "$SEALER_BIN" ]]; then
  echo "e2e/sealer.sh: fforest-sealer binary not found; build with cargo build -p fforest-gym --bin fforest-sealer" >&2
  exit 8
fi

# Use ext4-backed target directory so CELL-GYM CellJournal::open_sealer exercises real 0600 files.
WORK="$ROOT/target/e2e/work-sealer-$$"
rm -rf "$WORK"
mkdir -p "$WORK"
SERVER_PID=""
cleanup() {
  if [[ -n "$SERVER_PID" ]]; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  rm -rf "$WORK"
}
trap cleanup EXIT

ALL_OK=1
emit_line() {
  local step="$1" input_str="$2" expected="$3" observed="$4" verdict="$5" exit_code="$6"
  local ts sha line
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  sha="$(python3 - "$input_str" <<'PY'
import hashlib, sys
print(hashlib.sha256(sys.argv[1].encode()).hexdigest())
PY
)"
  line="$(python3 - "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import json, sys
ts, step, sha, exp, obs, verd, ec = sys.argv[1:8]
print(json.dumps({
    "ts": ts,
    "bead": "BD-081",
    "step": step,
    "input_sha256": sha,
    "expected": exp,
    "observed": obs,
    "verdict": verd,
    "exit_code": int(ec),
}, sort_keys=True, separators=(",", ":")))
PY
)"
  echo "$line" | tee -a "$LOG_PATH"
  if [[ "$verdict" != "pass" ]]; then
    ALL_OK=0
  fi
}

UID_NOW="$(id -u)"
WRONG_UID="$((UID_NOW + 12345))"
mkdir -p -m 0700 "$WORK/store" "$WORK/scratch"
mkdir -p -m 0750 "$WORK/sock"
chmod 0700 "$WORK/store" "$WORK/scratch"
chmod 0750 "$WORK/sock"

# 1. Missing principals file -> 218 (exit 8), no socket bound.
OUT1="$("$SEALER_BIN" serve --store "$WORK/store" --scratch "$WORK/scratch" --sock-dir "$WORK/sock" --principals "$WORK/missing.toml" 2>&1)"
RC1=$?
if [[ "$RC1" -eq 8 && "$OUT1" == *"FFOREST-REF-218"* && ! -S "$WORK/sock/sealer.sock" ]]; then
  emit_line "missing_principals_218" "missing.toml" "code=218 exit=8 no_sock" "rc=$RC1" "pass" "$RC1"
else
  emit_line "missing_principals_218" "missing.toml" "code=218 exit=8 no_sock" "rc=$RC1 out=$OUT1" "fail" "$RC1"
fi

# 2. Wrong sealer_uid -> 330 (exit 7), no socket bound.
cat > "$WORK/wrong_principals.toml" <<TOML
sealer_uid = $WRONG_UID

[[principal]]
name = "fforest-agent-test"
uid = $UID_NOW
TOML
OUT2="$("$SEALER_BIN" serve --store "$WORK/store" --scratch "$WORK/scratch" --sock-dir "$WORK/sock" --principals "$WORK/wrong_principals.toml" 2>&1)"
RC2=$?
if [[ "$RC2" -eq 7 && "$OUT2" == *"FFOREST-REF-330"* && ! -S "$WORK/sock/sealer.sock" ]]; then
  emit_line "wrong_sealer_uid_330" "wrong_principals.toml" "code=330 exit=7 no_sock" "rc=$RC2" "pass" "$RC2"
else
  emit_line "wrong_sealer_uid_330" "wrong_principals.toml" "code=330 exit=7 no_sock" "rc=$RC2 out=$OUT2" "fail" "$RC2"
fi

# 3. Start live sealer with current uid authorized as fforest-mirror (also an authorized principal).
cat > "$WORK/principals.toml" <<TOML
sealer_uid = $UID_NOW

[[principal]]
name = "fforest-mirror"
uid = $UID_NOW
TOML
CONTRACT="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
CANDIDATE="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"

"$SEALER_BIN" serve \
  --store "$WORK/store" \
  --scratch "$WORK/scratch" \
  --sock-dir "$WORK/sock" \
  --principals "$WORK/principals.toml" \
  --open-contract "$CONTRACT" \
  --canary-digests-out "$WORK/canaries.json" \
  --max-requests 10 > "$WORK/serve.out" 2> "$WORK/serve.err" &
SERVER_PID=$!

for _ in $(seq 1 50); do
  [[ -S "$WORK/sock/sealer.sock" && -s "$WORK/serve.out" ]] && break
  sleep 0.1
done

CAMPAIGN="$(python3 - "$WORK/serve.out" <<'PY'
import json, sys
print(json.loads(open(sys.argv[1]).readline())["campaign"])
PY
)"

# 3a. Live status call -> entries=1, exit 0.
OUT3="$("$SEALER_BIN" client status "$CAMPAIGN" --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC3=$?
if [[ "$RC3" -eq 0 && "$OUT3" == *'"entries":1'* ]]; then
  emit_line "live_status" "$CAMPAIGN" "entries=1 exit=0" "rc=$RC3 out=$OUT3" "pass" "$RC3"
else
  emit_line "live_status" "$CAMPAIGN" "entries=1 exit=0" "rc=$RC3 out=$OUT3" "fail" "$RC3"
fi

# 3b. Unpowered estimate -> 613 (exit 3).
OUT4="$("$SEALER_BIN" client estimate "$CAMPAIGN" "$CONTRACT" "$CANDIDATE" --core-s 10 --clusters 1 --mem-mib 32 --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC4=$?
if [[ "$RC4" -eq 3 && "$OUT4" == *"FFOREST-REF-613"* ]]; then
  emit_line "unpowered_estimate_613" "core_s=10" "code=613 exit=3" "rc=$RC4" "pass" "$RC4"
else
  emit_line "unpowered_estimate_613" "core_s=10" "code=613 exit=3" "rc=$RC4 out=$OUT4" "fail" "$RC4"
fi

# 3c. Powered estimate -> Quote, exit 0.
OUT5="$("$SEALER_BIN" client estimate "$CAMPAIGN" "$CONTRACT" "$CANDIDATE" --core-s 60 --clusters 4 --mem-mib 128 --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC5=$?
if [[ "$RC5" -eq 0 && "$OUT5" == *'"quote_id":'* ]]; then
  emit_line "powered_estimate" "core_s=60" "quote exit=0" "rc=$RC5" "pass" "$RC5"
else
  emit_line "powered_estimate" "core_s=60" "quote exit=0" "rc=$RC5 out=$OUT5" "fail" "$RC5"
fi

read -r QUOTE_ID REQ_DIGEST < <(python3 - "$OUT5" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
print(d["quote_id"], d["request"])
PY
)

# 3d. Commit -> index=1, JobId.
OUT6="$("$SEALER_BIN" client commit "$CAMPAIGN" "$CONTRACT" "$CANDIDATE" "$QUOTE_ID" 1 --core-s 60 --clusters 4 --mem-mib 128 --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC6=$?
if [[ "$RC6" -eq 0 && "$OUT6" == *'"index":1'* ]]; then
  emit_line "live_commit" "$QUOTE_ID" "index=1 exit=0" "rc=$RC6" "pass" "$RC6"
else
  emit_line "live_commit" "$QUOTE_ID" "index=1 exit=0" "rc=$RC6 out=$OUT6" "fail" "$RC6"
fi

# 3e. Exact retry -> identical CommitResult, exit 0.
OUT7="$("$SEALER_BIN" client commit "$CAMPAIGN" "$CONTRACT" "$CANDIDATE" "$QUOTE_ID" 1 --core-s 60 --clusters 4 --mem-mib 128 --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC7=$?
if [[ "$RC7" -eq 0 && "$OUT7" == "$OUT6" ]]; then
  emit_line "exact_retry_idempotent" "$QUOTE_ID" "identical exit=0" "rc=$RC7" "pass" "$RC7"
else
  emit_line "exact_retry_idempotent" "$QUOTE_ID" "identical exit=0" "rc=$RC7 out=$OUT7" "fail" "$RC7"
fi

# 3f. Reused quote with changed budget -> 625 (exit 6).
OUT8="$("$SEALER_BIN" client commit "$CAMPAIGN" "$CONTRACT" "$CANDIDATE" "$QUOTE_ID" 1 --core-s 90 --clusters 4 --mem-mib 128 --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC8=$?
if [[ "$RC8" -eq 6 && "$OUT8" == *"FFOREST-REF-625"* ]]; then
  emit_line "reused_quote_changed_bytes_625" "core_s=90" "code=625 exit=6" "rc=$RC8" "pass" "$RC8"
else
  emit_line "reused_quote_changed_bytes_625" "core_s=90" "code=625 exit=6" "rc=$RC8 out=$OUT8" "fail" "$RC8"
fi

# 3g. Early receipt before release deadline -> 629 (exit 6) with retryable=true and retry_after_s.
OUT9="$("$SEALER_BIN" client receipt "$REQ_DIGEST" --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC9=$?
if [[ "$RC9" -eq 6 && "$OUT9" == *"FFOREST-REF-629"* && "$OUT9" == *'"retryable":true'* ]]; then
  emit_line "early_receipt_629" "$REQ_DIGEST" "code=629 retryable=true exit=6" "rc=$RC9" "pass" "$RC9"
else
  emit_line "early_receipt_629" "$REQ_DIGEST" "code=629 retryable=true exit=6" "rc=$RC9 out=$OUT9" "fail" "$RC9"
fi

# 3h. Tag-4 mill_key requester as fforest-mirror -> mode 0400 custody file.
OUT10="$("$SEALER_BIN" client mill-key --custody-root "$WORK/custody" --wedge "pnw-douglas-fir" --as-of-us 1735689600000000 --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC10=$?
MODE10="$(python3 - "$OUT10" <<'PY'
import os, stat, sys
p = sys.argv[1].strip()
print(oct(stat.S_IMODE(os.stat(p).st_mode)) if os.path.isfile(p) else "missing")
PY
)"
if [[ "$RC10" -eq 0 && "$MODE10" == "0o400" ]]; then
  emit_line "mill_key_tag4_custody_0400" "pnw-douglas-fir" "mode=0o400 exit=0" "rc=$RC10 mode=$MODE10" "pass" "$RC10"
else
  emit_line "mill_key_tag4_custody_0400" "pnw-douglas-fir" "mode=0o400 exit=0" "rc=$RC10 mode=$MODE10 out=$OUT10" "fail" "$RC10"
fi

# 3i. Client-side P3 server-uid mismatch -> 330 (exit 7) before sending any frame.
OUT11="$("$SEALER_BIN" client status "$CAMPAIGN" --sock-dir "$WORK/sock" --service-uid "$WRONG_UID" 2>&1)"
RC11=$?
if [[ "$RC11" -eq 7 && "$OUT11" == *"FFOREST-REF-330"* ]]; then
  emit_line "client_server_uid_mismatch_330" "$WRONG_UID" "code=330 exit=7" "rc=$RC11" "pass" "$RC11"
else
  emit_line "client_server_uid_mismatch_330" "$WRONG_UID" "code=330 exit=7" "rc=$RC11 out=$OUT11" "fail" "$RC11"
fi

# 3j. Status after commit -> entries=3 (Opened + Admitted + Finalized), replay matched.
OUT12="$("$SEALER_BIN" client status "$CAMPAIGN" --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC12=$?
if [[ "$RC12" -eq 0 && "$OUT12" == *'"entries":3'* ]]; then
  emit_line "status_after_finalize" "$CAMPAIGN" "entries=3 exit=0" "rc=$RC12" "pass" "$RC12"
else
  emit_line "status_after_finalize" "$CAMPAIGN" "entries=3 exit=0" "rc=$RC12 out=$OUT12" "fail" "$RC12"
fi

if [[ "$ALL_OK" -eq 1 ]]; then
  exit 0
else
  exit 8
fi
