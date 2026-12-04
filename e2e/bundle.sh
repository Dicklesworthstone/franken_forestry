#!/usr/bin/env bash
# BD-840 E2E verification for §12.6 `fforest ledger bundle verify <bundle>` (FMT-BUNDLE-1)
# through the generated `fforest` bin.
#
# Usage: FF_E2E_LOG=target/e2e/bundle.ndjson bash e2e/bundle.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/bundle.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

FFOREST_BIN="${FFOREST_BIN:-}"
if [[ -z "$FFOREST_BIN" ]]; then
  for cand in \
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
  echo "e2e/bundle.sh: fforest binary not found; build with cargo build -p fforest-cli --bin fforest or set FFOREST_BIN" >&2
  exit 8
fi

GOLDEN_DIR="$ROOT/crates/fforest-ledger/tests/golden/bundle"
CLEAN_SRC="$GOLDEN_DIR/clean"
KEYS_FILE="$GOLDEN_DIR/witness_keys.toml"
if [[ ! -f "$CLEAN_SRC/manifest.json" || ! -f "$KEYS_FILE" ]]; then
  echo "e2e/bundle.sh: missing checked-in bundle goldens under $GOLDEN_DIR" >&2
  exit 8
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fforest-e2e-bundle.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

MANIFEST_SHA="$(python3 - "$CLEAN_SRC/manifest.json" <<'PY'
import hashlib, sys
print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())
PY
)"

ALL_OK=1
emit_line() {
  local step="$1" expected="$2" observed="$3" verdict="$4" exit_code="$5"
  local ts
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  local line
  line="$(python3 - "$ts" "$step" "$MANIFEST_SHA" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import json, sys
ts, step, sha, exp, obs, verd, ec = sys.argv[1:8]
obj = {
    "ts": ts,
    "bead": "BD-840",
    "step": step,
    "input_sha256": sha,
    "expected": exp,
    "observed": obs,
    "verdict": verd,
    "exit_code": int(ec),
}
print(json.dumps(obj, sort_keys=True, separators=(",", ":")))
PY
)"
  echo "$line" | tee -a "$LOG_PATH"
  if [[ "$verdict" != "pass" ]]; then
    ALL_OK=0
  fi
}

WORLD="shadow:syn-bd840"

# 1. Clean golden bundle verifies offline -> exit 0, 1 established anchor, 1 cert, 1 registration.
OUT1="$(FFOREST_WITNESS_KEYS="$KEYS_FILE" "$FFOREST_BIN" ledger bundle verify "$CLEAN_SRC" --world "$WORLD" 2>"$WORK/err1")"
RC1=$?
OK1="$(python3 - "$OUT1" <<'PY'
import json, sys
try:
    d = json.loads(sys.argv[1])
    ok = (
        isinstance(d.get("bundle_id"), str)
        and len(d["bundle_id"]) == 64
        and len(d.get("established_anchors", [])) == 1
        and len(d.get("certificates", [])) == 1
        and len(d.get("registrations_verified", [])) == 1
        and len(d.get("rejected_witnesses", [])) == 0
    )
    print("pass" if ok else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC1" -eq 0 && "$OK1" == "pass" ]]; then
  emit_line "clean_golden" "exit=0 anchors=1 certs=1 regs=1" "exit=$RC1 verified" "pass" "$RC1"
else
  emit_line "clean_golden" "exit=0" "rc=$RC1 out=$OUT1" "fail" "$RC1"
fi

# 2. Flipped CAS byte -> FFOREST-REF-218, exit 8.
cp -R "$CLEAN_SRC" "$WORK/flipped_cas"
python3 - "$WORK/flipped_cas" <<'PY'
import json, os, sys
d = sys.argv[1]
m = json.load(open(os.path.join(d, "manifest.json")))
h = m["cert_roots"][0]
p = os.path.join(d, "cas", h[:2], h)
b = bytearray(open(p, "rb").read())
b[0] ^= 0x01
open(p, "wb").write(b)
PY
OUT2="$(FFOREST_WITNESS_KEYS="$KEYS_FILE" "$FFOREST_BIN" ledger bundle verify "$WORK/flipped_cas" --world "$WORLD" 2>"$WORK/err2")"
RC2=$?
OK2="$(python3 - "$OUT2" <<'PY'
import json, sys
try:
    print("pass" if json.loads(sys.argv[1]).get("code") == "FFOREST-REF-218" else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC2" -eq 8 && "$OK2" == "pass" ]]; then
  emit_line "flipped_cas_byte_218" "code=218 exit=8" "code=218 exit=$RC2" "pass" "$RC2"
else
  emit_line "flipped_cas_byte_218" "code=218 exit=8" "rc=$RC2 out=$OUT2" "fail" "$RC2"
fi

# 3. Flipped certificate byte (leaf blob under cert root) -> FFOREST-REF-218, exit 8.
cp -R "$CLEAN_SRC" "$WORK/flipped_cert"
python3 - "$WORK/flipped_cert" <<'PY'
import json, os, sys
d = sys.argv[1]
m = json.load(open(os.path.join(d, "manifest.json")))
h = m["cert_roots"][0]
node = open(os.path.join(d, "cas", h[:2], h), "rb").read()
# Level-1 CAS node: 9-byte header + 32-byte leaf digest
leaf_hex = node[9:41].hex()
lp = os.path.join(d, "cas", leaf_hex[:2], leaf_hex)
b = bytearray(open(lp, "rb").read())
b[0] ^= 0x04
open(lp, "wb").write(b)
PY
OUT3="$(FFOREST_WITNESS_KEYS="$KEYS_FILE" "$FFOREST_BIN" ledger bundle verify "$WORK/flipped_cert" --world "$WORLD" 2>"$WORK/err3")"
RC3=$?
OK3="$(python3 - "$OUT3" <<'PY'
import json, sys
try:
    print("pass" if json.loads(sys.argv[1]).get("code") == "FFOREST-REF-218" else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC3" -eq 8 && "$OK3" == "pass" ]]; then
  emit_line "flipped_cert_byte_218" "code=218 exit=8" "code=218 exit=$RC3" "pass" "$RC3"
else
  emit_line "flipped_cert_byte_218" "code=218 exit=8" "rc=$RC3 out=$OUT3" "fail" "$RC3"
fi

# 4. Flipped manifest byte -> FFOREST-REF-218, exit 8.
cp -R "$CLEAN_SRC" "$WORK/flipped_manifest"
printf '\n' >> "$WORK/flipped_manifest/manifest.json"
OUT4="$(FFOREST_WITNESS_KEYS="$KEYS_FILE" "$FFOREST_BIN" ledger bundle verify "$WORK/flipped_manifest" --world "$WORLD" 2>"$WORK/err4")"
RC4=$?
OK4="$(python3 - "$OUT4" <<'PY'
import json, sys
try:
    print("pass" if json.loads(sys.argv[1]).get("code") == "FFOREST-REF-218" else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC4" -eq 8 && "$OK4" == "pass" ]]; then
  emit_line "flipped_manifest_byte_218" "code=218 exit=8" "code=218 exit=$RC4" "pass" "$RC4"
else
  emit_line "flipped_manifest_byte_218" "code=218 exit=8" "rc=$RC4 out=$OUT4" "fail" "$RC4"
fi

# 5. Unanchored registration (no witness keys trusted -> receipt establishes no anchor -> 225/3).
OUT5="$(FFOREST_WITNESS_KEYS="" "$FFOREST_BIN" ledger bundle verify "$CLEAN_SRC" --world "$WORLD" 2>"$WORK/err5")"
RC5=$?
OK5="$(python3 - "$OUT5" <<'PY'
import json, sys
try:
    print("pass" if json.loads(sys.argv[1]).get("code") == "FFOREST-REF-225" else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC5" -eq 3 && "$OK5" == "pass" ]]; then
  emit_line "unanchored_registration_225" "code=225 exit=3" "code=225 exit=$RC5" "pass" "$RC5"
else
  emit_line "unanchored_registration_225" "code=225 exit=3" "rc=$RC5 out=$OUT5" "fail" "$RC5"
fi

# 6. Bad witness token (untrusted key, no registration depending on it) -> establishes NO anchor.
cp -R "$CLEAN_SRC" "$WORK/bad_witness"
python3 - "$WORK/bad_witness/manifest.json" <<'PY'
import json, sys
p = sys.argv[1]
m = json.load(open(p))
m["registrations"] = []
open(p, "w", encoding="utf-8").write(json.dumps(m, sort_keys=True, separators=(",", ":")))
PY
OUT6="$(FFOREST_WITNESS_KEYS="" "$FFOREST_BIN" ledger bundle verify "$WORK/bad_witness" --world "$WORLD" 2>"$WORK/err6")"
RC6=$?
OK6="$(python3 - "$OUT6" <<'PY'
import json, sys
try:
    d = json.loads(sys.argv[1])
    ok = len(d.get("established_anchors", [])) == 0 and len(d.get("rejected_witnesses", [])) == 1
    print("pass" if ok else "fail")
except Exception:
    print("fail")
PY
)"
if [[ "$RC6" -eq 0 && "$OK6" == "pass" ]]; then
  emit_line "bad_witness_token_no_anchor" "exit=0 established_anchors=0 rejected=1" "exit=$RC6 established=0" "pass" "$RC6"
else
  emit_line "bad_witness_token_no_anchor" "exit=0 established_anchors=0" "rc=$RC6 out=$OUT6" "fail" "$RC6"
fi

if [[ "$ALL_OK" -eq 1 ]]; then
  exit 0
else
  exit 8
fi
