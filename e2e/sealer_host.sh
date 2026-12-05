#!/usr/bin/env bash
# BD-080 E2E: `fforest-sealer` binary layout/separation checks, `sealer-user.sh --dry-run` goldens,
# and FMT-MILLKEY-1 0400 custody-file writer.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="${FF_E2E_LOG:-$ROOT/e2e/logs/sealer_host.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

SEALER_BIN="${FFOREST_SEALER_BIN:-}"
if [[ -z "$SEALER_BIN" ]]; then
  for cand in "${CARGO_TARGET_DIR:-$ROOT/target}/debug/fforest-sealer" "$ROOT/.rch-target/debug/fforest-sealer" "$ROOT/target/debug/fforest-sealer"; do
    if [[ -x "$cand" ]]; then
      SEALER_BIN="$cand"
      break
    fi
  done
fi
if [[ -z "$SEALER_BIN" ]]; then
  cargo build -j 2 --locked -p fforest-gym --bin fforest-sealer --manifest-path "$ROOT/Cargo.toml"
  SEALER_BIN="$ROOT/target/debug/fforest-sealer"
fi

TMP="$(mktemp -d "${TMPDIR:-/tmp}/ff_bd080_e2e.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

sha_str() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$1"
}

emit() {
  local step="$1" sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  python3 -I - "$LOG" "$step" "$sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import datetime, json, sys
path, step, sha, expected, observed, verdict, rc = sys.argv[1:]
row = {
    "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "bead": "BD-080",
    "step": step,
    "input_sha256": sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(rc),
}
with open(path, "a", encoding="utf-8") as f:
    f.write(json.dumps(row, sort_keys=True) + "\n")
PY
}

FAIL=0

# Step 1: dry-run golden Linux
OUT_LNX="$(bash "$ROOT/scripts/host/sealer-user.sh" --dry-run --os linux)"
GOLD_LNX="$(cat "$ROOT/crates/fforest-gym/tests/golden/sealer_user_linux.txt")"
if [[ "$OUT_LNX" == "$GOLD_LNX" ]]; then
  emit "dry_run_golden_linux" "$(sha_str "$OUT_LNX")" "matches golden" "matches golden" "pass" 0
else
  emit "dry_run_golden_linux" "$(sha_str "$OUT_LNX")" "matches golden" "differs" "fail" 8
  FAIL=1
fi

# Step 2: dry-run golden macOS
OUT_MAC="$(bash "$ROOT/scripts/host/sealer-user.sh" --dry-run --os macos)"
GOLD_MAC="$(cat "$ROOT/crates/fforest-gym/tests/golden/sealer_user_macos.txt")"
if [[ "$OUT_MAC" == "$GOLD_MAC" ]]; then
  emit "dry_run_golden_macos" "$(sha_str "$OUT_MAC")" "matches golden" "matches golden" "pass" 0
else
  emit "dry_run_golden_macos" "$(sha_str "$OUT_MAC")" "matches golden" "differs" "fail" 8
  FAIL=1
fi

# Step 3: provisioned 0700 fixture layout accepted
UID_NOW="$(id -u)"
mkdir -p "$TMP/ok/store" "$TMP/ok/scratch" "$TMP/ok/sock"
chmod 0700 "$TMP/ok/store" "$TMP/ok/scratch"
cat > "$TMP/ok/sealer_principals.toml" <<TOML
sealer_uid = $UID_NOW

[[principal]]
id = "fforest-agent-test"
uid = $UID_NOW
role = "agent"
TOML
set +e
OUT_OK="$("$SEALER_BIN" check-layout --service-uid "$UID_NOW" --store "$TMP/ok/store" --scratch "$TMP/ok/scratch" --sock-dir "$TMP/ok/sock" --principals "$TMP/ok/sealer_principals.toml" 2>&1)"
RC_OK=$?
set -e
if [[ $RC_OK -eq 0 && "$OUT_OK" == *"sealer layout ok"* ]]; then
  emit "accepts_provisioned_0700_layout" "$(sha_str "$OUT_OK")" "exit=0 ready" "exit=$RC_OK" "pass" "$RC_OK"
else
  emit "accepts_provisioned_0700_layout" "$(sha_str "$OUT_OK")" "exit=0 ready" "exit=$RC_OK $OUT_OK" "fail" "$RC_OK"
  FAIL=1
fi

# Step 4: wrong UID refuses 618 exit 7
WRONG_UID=$((UID_NOW + 1))
set +e
OUT_UID="$("$SEALER_BIN" check-layout --service-uid "$WRONG_UID" --store "$TMP/ok/store" --scratch "$TMP/ok/scratch" --sock-dir "$TMP/ok/sock" 2>&1)"
RC_UID=$?
set -e
if [[ $RC_UID -eq 7 && "$OUT_UID" == *"FFOREST-REF-618"* ]]; then
  emit "refuses_wrong_uid_618" "$(sha_str "$OUT_UID")" "exit=7 FFOREST-REF-618" "exit=$RC_UID" "pass" "$RC_UID"
else
  emit "refuses_wrong_uid_618" "$(sha_str "$OUT_UID")" "exit=7 FFOREST-REF-618" "exit=$RC_UID $OUT_UID" "fail" "$RC_UID"
  FAIL=1
fi

# Step 5: loose store mode (0750) refuses 618 exit 7
mkdir -p "$TMP/loose/store" "$TMP/loose/scratch" "$TMP/loose/sock"
chmod 0750 "$TMP/loose/store"
chmod 0700 "$TMP/loose/scratch"
set +e
OUT_LOOSE="$("$SEALER_BIN" check-layout --service-uid "$UID_NOW" --store "$TMP/loose/store" --scratch "$TMP/loose/scratch" --sock-dir "$TMP/loose/sock" 2>&1)"
RC_LOOSE=$?
set -e
if [[ $RC_LOOSE -eq 7 && "$OUT_LOOSE" == *"FFOREST-REF-618"* ]]; then
  emit "refuses_loose_mode_618" "$(sha_str "$OUT_LOOSE")" "exit=7 FFOREST-REF-618" "exit=$RC_LOOSE" "pass" "$RC_LOOSE"
else
  emit "refuses_loose_mode_618" "$(sha_str "$OUT_LOOSE")" "exit=7 FFOREST-REF-618" "exit=$RC_LOOSE $OUT_LOOSE" "fail" "$RC_LOOSE"
  FAIL=1
fi

# Step 6: FMT-MILLKEY-1 custody file mode 0400
set +e
CUST_PATH="$("$SEALER_BIN" millkey-fixture --custody-root "$TMP/custody" --wedge "pacific-nw" --as-of-us 1767225600000000 2>&1)"
RC_MK=$?
set -e
MODE_MK="$(python3 -I -c 'import os,stat,sys; print(oct(stat.S_IMODE(os.stat(sys.argv[1]).st_mode)))' "$CUST_PATH" 2>/dev/null || echo err)"
if [[ $RC_MK -eq 0 && "$MODE_MK" == "0o400" ]]; then
  emit "millkey_custody_mode_0400" "$(sha_str "$CUST_PATH")" "exit=0 mode=0o400" "exit=$RC_MK mode=$MODE_MK" "pass" "$RC_MK"
else
  emit "millkey_custody_mode_0400" "$(sha_str "$CUST_PATH")" "exit=0 mode=0o400" "exit=$RC_MK mode=$MODE_MK $CUST_PATH" "fail" "$RC_MK"
  FAIL=1
fi

cat "$LOG"
exit "$FAIL"
