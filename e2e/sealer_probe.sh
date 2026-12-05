#!/usr/bin/env bash
# BD-083 E2E verification for the sealer-separation probe library (`arena::probe`):
# - Stopped sealer -> probe reports `absent`, P1..P5 details present
# - Same-uid running sealer -> probe STILL reports `absent` (P1/P4 fail closed!)
# - Client server_uid mismatch -> refuses 330 (exit 7) before sending any frame
# - Unit tests verify all P1..P5 negatives, 618 confirmation guard, and Unsealed score labelling.
#
# Usage: FF_E2E_LOG=target/e2e/sealer_probe.ndjson bash e2e/sealer_probe.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/sealer_probe.ndjson}"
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
  echo "e2e/sealer_probe.sh: fforest-sealer binary not found" >&2
  exit 8
fi

WORK="$ROOT/target/e2e/work-probe-$$"
rm -rf "$WORK"
mkdir -p -m 0700 "$WORK/store" "$WORK/scratch"
mkdir -p -m 0750 "$WORK/sock"
chmod 0700 "$WORK/store" "$WORK/scratch"
chmod 0750 "$WORK/sock"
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
    "bead": "BD-083",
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
OTHER_UID="$((UID_NOW + 999))"

# 1. Stopped sealer -> probe reports absent with P1..P5.
OUT1="$("$SEALER_BIN" client probe --store "$WORK/store" --scratch "$WORK/scratch" --sock-dir "$WORK/sock" --service-uid "$OTHER_UID" 2>&1)"
RC1=$?
OK1="$(python3 - "$OUT1" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
preds = [c["predicate"] for c in d["details"]]
print("ok" if d["state"] == "absent" and preds == ["P1", "P2", "P3", "P4", "P5"] else "fail")
PY
)"
if [[ "$RC1" -eq 0 && "$OK1" == "ok" ]]; then
  emit_line "stopped_sealer_absent" "stopped" "state=absent P1..P5" "rc=$RC1" "pass" "$RC1"
else
  emit_line "stopped_sealer_absent" "stopped" "state=absent P1..P5" "rc=$RC1 out=$OUT1" "fail" "$RC1"
fi

# 2. Start sealer under caller's own UID -> probe MUST STILL report absent (P1 & P4 fail closed!).
cat > "$WORK/principals.toml" <<TOML
sealer_uid = $UID_NOW

[[principal]]
name = "fforest-agent-test"
uid = $UID_NOW
TOML
"$SEALER_BIN" serve \
  --store "$WORK/store" \
  --scratch "$WORK/scratch" \
  --sock-dir "$WORK/sock" \
  --principals "$WORK/principals.toml" \
  --max-requests 3 > "$WORK/serve.out" 2> "$WORK/serve.err" &
SERVER_PID=$!
for _ in $(seq 1 50); do
  [[ -S "$WORK/sock/sealer.sock" ]] && break
  sleep 0.1
done

OUT2="$("$SEALER_BIN" client probe --store "$WORK/store" --scratch "$WORK/scratch" --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
RC2=$?
OK2="$(python3 - "$OUT2" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
by_p = {c["predicate"]: c["passed"] for c in d["details"]}
# P1 must fail (same uid), P4 must fail (caller can read store), overall state MUST be absent!
print("ok" if d["state"] == "absent" and not by_p["P1"] and not by_p["P4"] else "fail")
PY
)"
if [[ "$RC2" -eq 0 && "$OK2" == "ok" ]]; then
  emit_line "same_uid_sealer_absent" "same_uid" "state=absent P1=false P4=false" "rc=$RC2" "pass" "$RC2"
else
  emit_line "same_uid_sealer_absent" "same_uid" "state=absent P1=false P4=false" "rc=$RC2 out=$OUT2" "fail" "$RC2"
fi

# 3. Socket-path swap (server UID != expected service UID) -> client refuses 330 (exit 7).
ZERO_CAMP="0000000000000000000000000000000000000000000000000000000000000000"
OUT3="$("$SEALER_BIN" client status "$ZERO_CAMP" --sock-dir "$WORK/sock" --service-uid "$OTHER_UID" 2>&1)"
RC3=$?
if [[ "$RC3" -eq 7 && "$OUT3" == *"FFOREST-REF-330"* ]]; then
  emit_line "socket_swap_330" "$OTHER_UID" "code=330 exit=7" "rc=$RC3" "pass" "$RC3"
else
  emit_line "socket_swap_330" "$OTHER_UID" "code=330 exit=7" "rc=$RC3 out=$OUT3" "fail" "$RC3"
fi

if [[ "$ALL_OK" -eq 1 ]]; then
  exit 0
else
  exit 8
fi
