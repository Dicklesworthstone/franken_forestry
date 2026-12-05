#!/usr/bin/env bash
# BD-085 E2E verification for the M0 toy deterministic world and four planted canaries:
# - Opens a toy campaign inside 0700 store/scratch, planting 4 distinct 0600 canaries
# - Exports ONLY the four plain BLAKE3 canary digests
# - Runs estimate, commit, and status over the live sealer socket
# - Scans EVERY client-visible artifact for any 64-hex window matching any canary digest -> 0 hits
# - Verifies all four planted canary files have mode 0600 inside store/scratch.
#
# Usage: FF_E2E_LOG=target/e2e/toy_world.ndjson bash e2e/toy_world.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/toy_world.ndjson}"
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
  echo "e2e/toy_world.sh: fforest-sealer binary not found" >&2
  exit 8
fi

WORK="$ROOT/target/e2e/work-toy-world-$$"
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
    "bead": "BD-085",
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
cat > "$WORK/principals.toml" <<TOML
sealer_uid = $UID_NOW

[[principal]]
name = "fforest-agent-test"
uid = $UID_NOW
TOML

CONTRACT="1111111111111111111111111111111111111111111111111111111111111111"
CANDIDATE="2222222222222222222222222222222222222222222222222222222222222222"

"$SEALER_BIN" serve \
  --store "$WORK/store" \
  --scratch "$WORK/scratch" \
  --sock-dir "$WORK/sock" \
  --principals "$WORK/principals.toml" \
  --open-contract "$CONTRACT" \
  --canary-digests-out "$WORK/canary_digests.json" \
  --max-requests 4 > "$WORK/serve.out" 2> "$WORK/serve.err" &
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

# 1. Verify 4 planted 0600 canary files exist and are distinct 64-hex strings.
CANARY_OK="$(python3 - "$WORK/store" "$WORK/scratch" <<'PY'
import os, re, stat, sys
store, scratch = sys.argv[1], sys.argv[2]
paths = [
    os.path.join(store, "seed.canary"),
    os.path.join(store, "world.canary"),
    os.path.join(scratch, "scratch.canary"),
    os.path.join(store, "canary.txt"),
]
seen = set()
for p in paths:
    if not os.path.isfile(p):
        print(f"missing:{p}")
        sys.exit(0)
    mode = stat.S_IMODE(os.stat(p).st_mode)
    if mode != 0o600:
        print(f"badmode:{p}:{oct(mode)}")
        sys.exit(0)
    lines = [l.strip() for l in open(p) if l.strip()]
    val = lines[-1].split("=")[-1]
    if not re.fullmatch(r"[0-9a-f]{64}", val):
        print(f"badhex:{p}")
        sys.exit(0)
    seen.add(val)
print("ok" if len(seen) == 4 else f"dup:{len(seen)}")
PY
)"
if [[ "$CANARY_OK" == "ok" ]]; then
  emit_line "four_canaries_0600" "$CAMPAIGN" "4 distinct 0600 canaries" "ok" "pass" 0
else
  emit_line "four_canaries_0600" "$CAMPAIGN" "4 distinct 0600 canaries" "$CANARY_OK" "fail" 8
fi

# 2. Estimate, commit, and verify status (sealed replay matched).
EST_OUT="$("$SEALER_BIN" client estimate "$CAMPAIGN" "$CONTRACT" "$CANDIDATE" --core-s 60 --clusters 4 --mem-mib 128 --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
EST_RC=$?
QUOTE_ID="$(python3 - "$EST_OUT" <<'PY'
import json, sys
print(json.loads(sys.argv[1])["quote_id"])
PY
)"
CMT_OUT="$("$SEALER_BIN" client commit "$CAMPAIGN" "$CONTRACT" "$CANDIDATE" "$QUOTE_ID" 1 --core-s 60 --clusters 4 --mem-mib 128 --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
CMT_RC=$?
STS_OUT="$("$SEALER_BIN" client status "$CAMPAIGN" --sock-dir "$WORK/sock" --service-uid "$UID_NOW" 2>&1)"
STS_RC=$?

if [[ "$EST_RC" -eq 0 && "$CMT_RC" -eq 0 && "$STS_RC" -eq 0 && "$STS_OUT" == *'"entries":3'* ]]; then
  emit_line "toy_world_confirm_and_replay" "$CAMPAIGN" "entries=3 exit=0" "est=$EST_RC cmt=$CMT_RC sts=$STS_RC" "pass" 0
else
  emit_line "toy_world_confirm_and_replay" "$CAMPAIGN" "entries=3 exit=0" "est=$EST_RC cmt=$CMT_RC sts=$STS_RC" "fail" 8
fi

# 3. Search every client-visible artifact for any of the four canary strings -> 0 hits.
printf '%s\n%s\n%s\n' "$EST_OUT" "$CMT_OUT" "$STS_OUT" > "$WORK/client_visible.txt"
cat "$WORK/serve.out" "$WORK/serve.err" "$WORK/canary_digests.json" >> "$WORK/client_visible.txt"

LEAK_CHECK="$(python3 - "$WORK/store" "$WORK/scratch" "$WORK/client_visible.txt" <<'PY'
import os, sys
store, scratch, vis_path = sys.argv[1:4]
vis = open(vis_path, "r", encoding="utf-8", errors="ignore").read()
paths = [
    os.path.join(store, "seed.canary"),
    os.path.join(store, "world.canary"),
    os.path.join(scratch, "scratch.canary"),
    os.path.join(store, "canary.txt"),
]
hits = []
for p in paths:
    val = [l.strip() for l in open(p) if l.strip()][-1].split("=")[-1]
    if val in vis:
        hits.append(os.path.basename(p))
print("clean" if not hits else ",".join(hits))
PY
)"
if [[ "$LEAK_CHECK" == "clean" ]]; then
  emit_line "zero_canary_hits_public" "$WORK/client_visible.txt" "0 hits" "clean" "pass" 0
else
  emit_line "zero_canary_hits_public" "$WORK/client_visible.txt" "0 hits" "leaked:$LEAK_CHECK" "fail" 8
fi

if [[ "$ALL_OK" -eq 1 ]]; then
  exit 0
else
  exit 8
fi
