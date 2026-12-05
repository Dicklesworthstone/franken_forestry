#!/usr/bin/env bash
# BD-067 E2E verification for §12.6 `fforest ledger replay` through the generated `fforest` bin.
# Steps 1..6 cover: toy match (0), one-ulp divergence (219/8), lost reader (243/3),
# erased payload (243/3), absent certificate without --campaign (217/6), and
# --campaign sealed-status dispatch (status only, 0). BD-082 appends sealed steps later.
#
# Usage: bash e2e/replay.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/replay.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

FFOREST_BIN="${FFOREST_BIN:-}"
if [[ -z "$FFOREST_BIN" ]]; then
  for cand in \
    "${CARGO_TARGET_DIR:-$ROOT/target}/debug/fforest" \
    "$ROOT/.rch-target/debug/fforest" \
    "$ROOT/target/debug/fforest" \
    "$ROOT/target/release/fforest"
  do
    if [[ -x "$cand" ]]; then
      FFOREST_BIN="$cand"
      break
    fi
  done
fi
if [[ -z "$FFOREST_BIN" || ! -x "$FFOREST_BIN" ]]; then
  echo "e2e/replay.sh: fforest binary not found; build with cargo build -p fforest-cli --bin fforest or set FFOREST_BIN" >&2
  exit 8
fi

GOLDEN_DIR="$ROOT/crates/fforest-ledger/tests/golden/replay"
if [[ ! -f "$GOLDEN_DIR/manifest.json" ]]; then
  echo "e2e/replay.sh: missing golden manifest at $GOLDEN_DIR/manifest.json" >&2
  exit 8
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fforest-e2e-replay.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

cp -R "$GOLDEN_DIR/." "$WORK/store/"

MANIFEST_SHA="$(python3 - "$GOLDEN_DIR/manifest.json" <<'PY'
import hashlib, sys
print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())
PY
)"

read -r TOY_CERT ONE_ULP_CERT INPUT_DIGEST < <(python3 - "$GOLDEN_DIR/manifest.json" <<'PY'
import json, sys
m = json.load(open(sys.argv[1], "r", encoding="utf-8"))
print(m["cert_cas_root"], m["one_ulp_cert_cas_root"], m["input_digest"])
PY
)

ALL_OK=1
emit_line() {
  local step="$1" expected="$2" observed="$3" verdict="$4" exit_code="$5" outcome="$6" code_json="$7"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  local line
  line="$(python3 - "$ts" "$step" "$MANIFEST_SHA" "$expected" "$observed" "$verdict" "$exit_code" "$outcome" "$code_json" <<'PY'
import json, sys
ts, step, sha, exp, obs, verd, ec, outc, code_s = sys.argv[1:10]
code_v = None if code_s == "null" else int(code_s)
obj = {
    "ts": ts,
    "bead": "BD-067",
    "step": step,
    "input_sha256": sha,
    "expected": exp,
    "observed": obs,
    "verdict": verd,
    "exit_code": int(ec),
    "outcome": outc,
    "code": code_v,
    "exit": int(ec),
}
print(json.dumps(obj, sort_keys=True, separators=(",", ":")))
PY
)"
  echo "$line" | tee -a "$LOG_PATH"
  if [[ "$verdict" != "pass" ]]; then
    ALL_OK=0
  fi
}

WORLD="shadow:syn-bd067"

# 1. Replay the golden toy certificate -> match, exit 0.
OUT1="$("$FFOREST_BIN" ledger replay "$TOY_CERT" --store "$WORK/store" --world "$WORLD" 2>"$WORK/err1")"
RC1=$?
OK1="$(python3 - "$OUT1" "$TOY_CERT" <<'PY'
import json, sys
try:
    d = json.loads(sys.argv[1])
    ok = d.get("outcome") == "match" and d.get("certificate") == sys.argv[2] and d.get("class") == "BitwisePortable"
    print("pass" if ok else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC1" -eq 0 && "$OK1" == "pass" ]]; then
  emit_line "toy_match" "outcome=match exit=0" "outcome=match exit=$RC1" "pass" "$RC1" "match" "null"
else
  emit_line "toy_match" "outcome=match exit=0" "rc=$RC1 out=$OUT1" "fail" "$RC1" "error" "null"
fi

# 2. Replay the one-ulp perturbed certificate -> FFOREST-REF-219, exit 8, naming kernel and class.
OUT2="$("$FFOREST_BIN" ledger replay "$ONE_ULP_CERT" --store "$WORK/store" --world "$WORLD" 2>"$WORK/err2")"
RC2=$?
OK2="$(python3 - "$OUT2" <<'PY'
import json, sys
try:
    d = json.loads(sys.argv[1])
    w = d.get("where", "")
    ok = (
        d.get("code") == "FFOREST-REF-219"
        and "kernel=toy-bitwise-kernel" in w
        and "class=BitwisePortable" in w
    )
    print("pass" if ok else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC2" -eq 8 && "$OK2" == "pass" ]]; then
  emit_line "one_ulp_divergence_219" "code=219 exit=8 kernel=toy-bitwise-kernel class=BitwisePortable" "code=219 exit=$RC2" "pass" "$RC2" "divergence" "219"
else
  emit_line "one_ulp_divergence_219" "code=219 exit=8" "rc=$RC2 out=$OUT2" "fail" "$RC2" "error" "219"
fi

# 3. Replay a lost-reader fixture -> FFOREST-REF-243, exit 3.
mkdir -p "$WORK/lost_reader/retention"
cp -R "$WORK/store/cas" "$WORK/lost_reader/cas"
DISP_READER="7171717171717171717171717171717171717171717171717171717171717171"
printf '{"unavailable_payloads":[],"unavailable_readers":[{"disposition":"%s","format":"FMT-CERT-1","version":1}]}' "$DISP_READER" > "$WORK/lost_reader/retention/index.json"
OUT3="$("$FFOREST_BIN" ledger replay "$TOY_CERT" --store "$WORK/lost_reader" --world "$WORLD" 2>"$WORK/err3")"
RC3=$?
OK3="$(python3 - "$OUT3" "$DISP_READER" <<'PY'
import json, sys
try:
    d = json.loads(sys.argv[1])
    w = d.get("where", "")
    ok = d.get("code") == "FFOREST-REF-243" and "format=FMT-CERT-1@v1" in w and sys.argv[2] in w
    print("pass" if ok else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC3" -eq 3 && "$OK3" == "pass" ]]; then
  emit_line "lost_reader_243" "code=243 exit=3 format=FMT-CERT-1@v1" "code=243 exit=$RC3" "pass" "$RC3" "unavailable" "243"
else
  emit_line "lost_reader_243" "code=243 exit=3" "rc=$RC3 out=$OUT3" "fail" "$RC3" "error" "243"
fi

# 4. Replay an erased-payload fixture -> FFOREST-REF-243, exit 3.
mkdir -p "$WORK/erased_payload/retention"
cp -R "$WORK/store/cas" "$WORK/erased_payload/cas"
# Erase the input CAS blob from disk and record its tombstone in retention/index.json.
rm -f "$WORK/erased_payload/cas/${INPUT_DIGEST:0:2}/$INPUT_DIGEST"
DISP_PAYLOAD="7272727272727272727272727272727272727272727272727272727272727272"
printf '{"unavailable_payloads":[{"digest":"%s","disposition":"%s"}],"unavailable_readers":[]}' "$INPUT_DIGEST" "$DISP_PAYLOAD" > "$WORK/erased_payload/retention/index.json"
OUT4="$("$FFOREST_BIN" ledger replay "$TOY_CERT" --store "$WORK/erased_payload" --world "$WORLD" 2>"$WORK/err4")"
RC4=$?
OK4="$(python3 - "$OUT4" "$INPUT_DIGEST" "$DISP_PAYLOAD" <<'PY'
import json, sys
try:
    d = json.loads(sys.argv[1])
    w = d.get("where", "")
    ok = d.get("code") == "FFOREST-REF-243" and f"payload={sys.argv[2]}" in w and sys.argv[3] in w
    print("pass" if ok else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC4" -eq 3 && "$OK4" == "pass" ]]; then
  emit_line "erased_payload_243" "code=243 exit=3 payload=$INPUT_DIGEST" "code=243 exit=$RC4" "pass" "$RC4" "unavailable" "243"
else
  emit_line "erased_payload_243" "code=243 exit=3" "rc=$RC4 out=$OUT4" "fail" "$RC4" "error" "243"
fi

# 5. Replay an absent certificate without --campaign -> FFOREST-REF-217, exit 6.
ABSENT_CERT="9999999999999999999999999999999999999999999999999999999999999999"
OUT5="$("$FFOREST_BIN" ledger replay "$ABSENT_CERT" --store "$WORK/store" --world "$WORLD" 2>"$WORK/err5")"
RC5=$?
OK5="$(python3 - "$OUT5" <<'PY'
import json, sys
try:
    d = json.loads(sys.argv[1])
    print("pass" if d.get("code") == "FFOREST-REF-217" else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC5" -eq 6 && "$OK5" == "pass" ]]; then
  emit_line "absent_cert_217" "code=217 exit=6" "code=217 exit=$RC5" "pass" "$RC5" "dangling" "217"
else
  emit_line "absent_cert_217" "code=217 exit=6" "rc=$RC5 out=$OUT5" "fail" "$RC5" "error" "217"
fi

# 6. Replay with --campaign against test SealedStatus -> only the status result, exit 0.
CAMP_HEX="5555555555555555555555555555555555555555555555555555555555555555"
mkdir -p "$WORK/sealed_only/sealed/status"
EXPECTED_STATUS="$(printf '{"campaign":"%s","finalized_replays_matched":true,"status":"ok"}' "$CAMP_HEX")"
printf '%s' "$EXPECTED_STATUS" > "$WORK/sealed_only/sealed/status/$CAMP_HEX.json"
OUT6="$("$FFOREST_BIN" ledger replay "$ABSENT_CERT" --campaign "$CAMP_HEX" --store "$WORK/sealed_only" --world "$WORLD" 2>"$WORK/err6")"
RC6=$?
if [[ "$RC6" -eq 0 && "$OUT6" == "$EXPECTED_STATUS" ]]; then
  emit_line "campaign_status_only" "status_only exit=0" "status_only exit=$RC6" "pass" "$RC6" "sealed_status" "null"
else
  emit_line "campaign_status_only" "status_only exit=0" "rc=$RC6 out=$OUT6" "fail" "$RC6" "error" "null"
fi

# BD-082 live-sealer sealed replay steps (when fforest-sealer binary is available alongside fforest).
SEALER_BIN="${FFOREST_SEALER_BIN:-}"
if [[ -z "$SEALER_BIN" ]]; then
  for cand in "${CARGO_TARGET_DIR:-$ROOT/target}/debug/fforest-sealer" "$ROOT/.rch-target/debug/fforest-sealer" "$ROOT/target/debug/fforest-sealer" "$ROOT/target/release/fforest-sealer"; do
    if [[ -x "$cand" ]]; then
      SEALER_BIN="$cand"
      break
    fi
  done
fi
if [[ -n "$SEALER_BIN" && -x "$SEALER_BIN" ]]; then
  emit_bd082() {
    local step="$1" expected="$2" observed="$3" verdict="$4" exit_code="$5" outcome="$6" code_json="$7"
    local ts line
    ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
    line="$(python3 - "$ts" "$step" "$MANIFEST_SHA" "$expected" "$observed" "$verdict" "$exit_code" "$outcome" "$code_json" <<'PY'
import json, sys
ts, step, sha, exp, obs, verd, ec, outc, code_s = sys.argv[1:10]
code_v = None if code_s == "null" else int(code_s)
print(json.dumps({
    "ts": ts,
    "bead": "BD-082",
    "step": step,
    "input_sha256": sha,
    "expected": exp,
    "observed": obs,
    "verdict": verd,
    "exit_code": int(ec),
    "outcome": outc,
    "code": code_v,
    "exit": int(ec),
}, sort_keys=True, separators=(",", ":")))
PY
)"
    echo "$line" | tee -a "$LOG_PATH"
    if [[ "$verdict" != "pass" ]]; then
      ALL_OK=0
    fi
  }

  UID_NOW="$(id -u)"
  SWORK="$ROOT/target/e2e/work-replay-bd082-$$"
  rm -rf "$SWORK"
  mkdir -p -m 0700 "$SWORK/store_ok" "$SWORK/scratch_ok" "$SWORK/store_div" "$SWORK/scratch_div"
  mkdir -p -m 0750 "$SWORK/sock_ok" "$SWORK/sock_div"
  chmod 0700 "$SWORK/store_ok" "$SWORK/scratch_ok" "$SWORK/store_div" "$SWORK/scratch_div"
  chmod 0750 "$SWORK/sock_ok" "$SWORK/sock_div"
  cat > "$SWORK/principals.toml" <<TOML
sealer_uid = $UID_NOW

[[principal]]
name = "fforest-agent-test"
uid = $UID_NOW
TOML
  CONTRACT82="8282828282828282828282828282828282828282828282828282828282828282"
  CAND82="8383838383838383838383838383838383838383838383838383838383838383"

  # 7. Live sealer with clean sealed replay -> `fforest ledger replay --campaign` returns match (exit 0).
  "$SEALER_BIN" serve --store "$SWORK/store_ok" --scratch "$SWORK/scratch_ok" --sock-dir "$SWORK/sock_ok" \
    --principals "$SWORK/principals.toml" --open-contract "$CONTRACT82" --max-requests 4 > "$SWORK/ok.out" 2> "$SWORK/ok.err" &
  PID_OK=$!
  for _ in $(seq 1 50); do [[ -S "$SWORK/sock_ok/sealer.sock" && -s "$SWORK/ok.out" ]] && break; sleep 0.1; done
  CAMP_OK="$(python3 - "$SWORK/ok.out" <<'PY'
import json, sys; print(json.loads(open(sys.argv[1]).readline())["campaign"])
PY
)"
  Q_OK="$("$SEALER_BIN" client estimate "$CAMP_OK" "$CONTRACT82" "$CAND82" --sock-dir "$SWORK/sock_ok" --service-uid "$UID_NOW")"
  QID_OK="$(python3 - "$Q_OK" <<'PY'
import json, sys; print(json.loads(sys.argv[1])["quote_id"])
PY
)"
  "$SEALER_BIN" client commit "$CAMP_OK" "$CONTRACT82" "$CAND82" "$QID_OK" 1 --sock-dir "$SWORK/sock_ok" --service-uid "$UID_NOW" >/dev/null
  OUT7="$(FFOREST_SEALER_SOCK_DIR="$SWORK/sock_ok" FFOREST_SEALER_UID="$UID_NOW" "$FFOREST_BIN" ledger replay "$ABSENT_CERT" --campaign "$CAMP_OK" --store "$WORK/sealed_only" --world "$WORLD" 2>"$WORK/err7")"
  RC7=$?
  kill "$PID_OK" 2>/dev/null || true; wait "$PID_OK" 2>/dev/null || true
  if [[ "$RC7" -eq 0 && "$OUT7" == *'"outcome":"match"'* ]]; then
    emit_bd082 "live_sealed_replay_match" "outcome=match exit=0" "rc=$RC7" "pass" "$RC7" "match" "null"
  else
    emit_bd082 "live_sealed_replay_match" "outcome=match exit=0" "rc=$RC7 out=$OUT7" "fail" "$RC7" "error" "null"
  fi

  # 8. Live sealer with planted 1-ulp divergence -> `fforest ledger replay --campaign` refuses 219/8 REDACTED.
  "$SEALER_BIN" serve --store "$SWORK/store_div" --scratch "$SWORK/scratch_div" --sock-dir "$SWORK/sock_div" \
    --principals "$SWORK/principals.toml" --open-contract "$CONTRACT82" --planted-divergent --max-requests 4 > "$SWORK/div.out" 2> "$SWORK/div.err" &
  PID_DIV=$!
  for _ in $(seq 1 50); do [[ -S "$SWORK/sock_div/sealer.sock" && -s "$SWORK/div.out" ]] && break; sleep 0.1; done
  CAMP_DIV="$(python3 - "$SWORK/div.out" <<'PY'
import json, sys; print(json.loads(open(sys.argv[1]).readline())["campaign"])
PY
)"
  Q_DIV="$("$SEALER_BIN" client estimate "$CAMP_DIV" "$CONTRACT82" "$CAND82" --sock-dir "$SWORK/sock_div" --service-uid "$UID_NOW")"
  QID_DIV="$(python3 - "$Q_DIV" <<'PY'
import json, sys; print(json.loads(sys.argv[1])["quote_id"])
PY
)"
  "$SEALER_BIN" client commit "$CAMP_DIV" "$CONTRACT82" "$CAND82" "$QID_DIV" 1 --sock-dir "$SWORK/sock_div" --service-uid "$UID_NOW" >/dev/null
  OUT8="$(FFOREST_SEALER_SOCK_DIR="$SWORK/sock_div" FFOREST_SEALER_UID="$UID_NOW" "$FFOREST_BIN" ledger replay "$ABSENT_CERT" --campaign "$CAMP_DIV" --store "$WORK/sealed_only" --world "$WORLD" 2>"$WORK/err8")"
  RC8=$?
  kill "$PID_DIV" 2>/dev/null || true; wait "$PID_DIV" 2>/dev/null || true
  REDACTED_OK="$(python3 - "$OUT8" <<'PY'
import json, sys
raw = sys.argv[1]
d = json.loads(raw)
leaks = [tok for tok in ["toy-bitwise-kernel", "BitwisePortable", "DeterministicPerIsa", "Exact", "ThreadVariant"] if tok in raw]
print("ok" if d.get("code") == "FFOREST-REF-219" and not leaks else f"leaks:{leaks}")
PY
)"
  if [[ "$RC8" -eq 8 && "$REDACTED_OK" == "ok" ]]; then
    emit_bd082 "live_sealed_replay_divergent_219_redacted" "code=219 exit=8 redacted" "rc=$RC8" "pass" "$RC8" "divergence" "219"
  else
    emit_bd082 "live_sealed_replay_divergent_219_redacted" "code=219 exit=8 redacted" "rc=$RC8 out=$OUT8 red=$REDACTED_OK" "fail" "$RC8" "error" "219"
  fi
  rm -rf "$SWORK"
fi

if [[ "$ALL_OK" -eq 1 ]]; then
  exit 0
else
  exit 8
fi
