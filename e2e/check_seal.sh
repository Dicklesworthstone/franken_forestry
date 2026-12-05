#!/usr/bin/env bash
# BD-086 E2E verification for `FMT-ATTACK-1` (`registries/attacks.toml`) and `xtask check-seal`:
# - Clean run as unprivileged agent test uid -> all 20 controls T01..T20 pass, exit 0
# - Planted T19 secret-dependent release slot -> T19 fails (and only T19 among T17..T20), exit 8
# - Corrupted fixture digest -> FFOREST-REF-218 (exit 8)
# - Missing row (T07 removed) -> FFOREST-REF-528 (exit 8)
# - TOML outside §30.6 subset (inline table) -> FFOREST-REF-527 (exit 8)
# - Run as service uid or root -> FFOREST-REF-330 (exit 7), unscored (no --out file written!).
#
# Usage: FF_E2E_LOG=target/e2e/check_seal.ndjson bash e2e/check_seal.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/check_seal.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

XTASK_BIN="${XTASK_BIN:-}"
if [[ -z "$XTASK_BIN" ]]; then
  for cand in "${CARGO_TARGET_DIR:-$ROOT/target}/debug/xtask" "$ROOT/.rch-target/debug/xtask" "$ROOT/target/debug/xtask" "$ROOT/target/release/xtask"; do
    if [[ -x "$cand" ]]; then
      XTASK_BIN="$cand"
      break
    fi
  done
fi
if [[ -z "$XTASK_BIN" || ! -x "$XTASK_BIN" ]]; then
  echo "e2e/check_seal.sh: xtask binary not found; build with cargo build -p xtask" >&2
  exit 8
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/fforest-e2e-check-seal.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

REG_SHA="$(python3 - "$ROOT/registries/attacks.toml" <<'PY'
import hashlib, sys
print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())
PY
)"

ALL_OK=1
emit_line() {
  local step="$1" expected="$2" observed="$3" verdict="$4" exit_code="$5"
  local ts line
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  line="$(python3 - "$ts" "$step" "$REG_SHA" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import json, sys
ts, step, sha, exp, obs, verd, ec = sys.argv[1:8]
print(json.dumps({
    "ts": ts,
    "bead": "BD-086",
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

export FFOREST_SEALER_UID=2000
export FFOREST_AGENT_TEST_UID=2001

# 1. Clean run under fforest-agent-test uid -> all 20 pass, exit 0.
OUT1="$("$XTASK_BIN" check-seal --root "$ROOT" --simulate-uid 2001 --out "$WORK/clean.json" 2>"$WORK/err1")"
RC1=$?
OK1="$(python3 - "$WORK/clean.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
print("ok" if d["all_passed"] and len(d["results"]) == 20 and all(r["passed"] for r in d["results"]) else "fail")
PY
)"
if [[ "$RC1" -eq 0 && "$OK1" == "ok" ]]; then
  emit_line "clean_20_controls" "all_passed=true len=20 exit=0" "rc=$RC1" "pass" "$RC1"
else
  emit_line "clean_20_controls" "all_passed=true len=20 exit=0" "rc=$RC1 out=$OUT1" "fail" "$RC1"
fi

# 2. Planted T19 secret-dependent release slot -> T19 fails, T17/18/20 pass, exit 8.
OUT2="$("$XTASK_BIN" check-seal --root "$ROOT" --simulate-uid 2001 --planted-t19-leak --out "$WORK/t19.json" 2>"$WORK/err2")"
RC2=$?
OK2="$(python3 - "$WORK/t19.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
by = {r["id"]: r["passed"] for r in d["results"]}
print("ok" if (not d["all_passed"]) and by["T17"] and by["T18"] and (not by["T19"]) and by["T20"] else "fail")
PY
)"
if [[ "$RC2" -eq 8 && "$OK2" == "ok" ]]; then
  emit_line "planted_t19_fails" "T19=false T17/18/20=true exit=8" "rc=$RC2" "pass" "$RC2"
else
  emit_line "planted_t19_fails" "T19=false T17/18/20=true exit=8" "rc=$RC2 out=$OUT2" "fail" "$RC2"
fi

# 3. Corrupt fixture digest -> 218 (exit 8).
python3 - "$ROOT/registries/attacks.toml" "$WORK/corrupt.toml" <<'PY'
import sys
t = open(sys.argv[1]).read()
t = t.replace('fixture_sha256 = "', 'fixture_sha256 = "0000000000000000000000000000000000000000000000000000000000000000" # ', 1)
open(sys.argv[2], "w").write(t)
PY
ERR3="$("$XTASK_BIN" check-seal --root "$ROOT" --registry "$WORK/corrupt.toml" --simulate-uid 2001 2>&1)"
RC3=$?
if [[ "$RC3" -eq 8 && "$ERR3" == *"FFOREST-REF-218"* ]]; then
  emit_line "corrupt_fixture_218" "code=218 exit=8" "rc=$RC3" "pass" "$RC3"
else
  emit_line "corrupt_fixture_218" "code=218 exit=8" "rc=$RC3 err=$ERR3" "fail" "$RC3"
fi

# 4. Missing row (T07 deleted) -> 528 (exit 8).
python3 - "$ROOT/registries/attacks.toml" "$WORK/missing.toml" <<'PY'
import sys
t = open(sys.argv[1]).read()
parts = [p for p in t.split("[[attack]]") if 'id = "T07"' not in p]
open(sys.argv[2], "w").write("[[attack]]".join(parts))
PY
ERR4="$("$XTASK_BIN" check-seal --root "$ROOT" --registry "$WORK/missing.toml" --simulate-uid 2001 2>&1)"
RC4=$?
if [[ "$RC4" -eq 8 && "$ERR4" == *"FFOREST-REF-528"* ]]; then
  emit_line "missing_row_528" "code=528 exit=8" "rc=$RC4" "pass" "$RC4"
else
  emit_line "missing_row_528" "code=528 exit=8" "rc=$RC4 err=$ERR4" "fail" "$RC4"
fi

# 5. Inline table (outside §30.6 TOML subset) -> 527 (exit 8).
printf 'extra = { bad = 1 }\n' > "$WORK/inline.toml"
ERR5="$("$XTASK_BIN" check-seal --root "$ROOT" --registry "$WORK/inline.toml" --simulate-uid 2001 2>&1)"
RC5=$?
if [[ "$RC5" -eq 8 && "$ERR5" == *"FFOREST-REF-527"* ]]; then
  emit_line "outside_subset_527" "code=527 exit=8" "rc=$RC5" "pass" "$RC5"
else
  emit_line "outside_subset_527" "code=527 exit=8" "rc=$RC5 err=$ERR5" "fail" "$RC5"
fi

# 6. Wrong account (sealer uid 2000) -> 330 (exit 7), unscored (no --out file written!).
ERR6="$("$XTASK_BIN" check-seal --root "$ROOT" --simulate-uid 2000 --out "$WORK/unscored.json" 2>&1)"
RC6=$?
if [[ "$RC6" -eq 7 && "$ERR6" == *"FFOREST-REF-330"* && ! -e "$WORK/unscored.json" ]]; then
  emit_line "wrong_account_330_unscored" "code=330 exit=7 no_out" "rc=$RC6" "pass" "$RC6"
else
  emit_line "wrong_account_330_unscored" "code=330 exit=7 no_out" "rc=$RC6 err=$ERR6" "fail" "$RC6"
fi

if [[ "$ALL_OK" -eq 1 ]]; then
  exit 0
else
  exit 8
fi
