#!/usr/bin/env bash
# BD-010 e2e: `xtask check-stack` on the real franken-stack.lock (exit 0), on every FMT-STACK-1 golden (exit 0; the
# check includes the canonical round trip), then on the planted missing-lock-line fixture (518, exit 8) and the
# planted wrong-tool-digest fixture (526, exit 6). Run from the repository root: bash e2e/stack_lock.sh
# Each step prints one JSON line and appends it to ${E2E_LOG_DIR:-target/e2e}/stack_lock.ndjson.
# Exit 0 when every step passes, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/stack_lock.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"
# Fixture paths are relative to the repository root: under rch, `cargo run` may execute on a remote worker, which
# receives the working tree (with the planted tool's executable bit) but not target/.
FX=crates/xtask/tests/fixtures/stack
FAILED=0

# step NAME LOCK EXPECTED_EXIT NEEDLE [check-stack options...]
# NEEDLE must start a line of the output: `check-stack: ok` for a clean run, else the refusal code.
step() {
  local name=$1 lock=$2 want=$3 needle=$4 rc line attempt=0
  shift 4
  # check-stack exits only 0, 2, 5, 6 or 8. Any other code is the build runner's (rch worker selection, transfer or
  # disk-probe failures), so retry it after a pause, at most 3 attempts in all; the attempt count is logged with the
  # step. `-j 2` keeps the build's core estimate within the smaller workers' slots.
  while :; do
    attempt=$((attempt + 1))
    [ "$attempt" -eq 1 ] || sleep 30
    set +e
    CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
      cargo run -q -j 2 -p xtask --locked -- check-stack --lock "$lock" "$@" \
      >"$LOG_DIR/stack_lock.$name.stdout" 2>"$LOG_DIR/stack_lock.$name.stderr"
    rc=$?
    set -e
    case "$rc" in 0|2|5|6|8) break ;; esac
    [ "$attempt" -lt 3 ] || break
  done
  line="$(python3 -I - "$name" "$lock" "$want" "$needle" "$rc" "$LOG_DIR/stack_lock.$name.stdout" \
    "$LOG_DIR/stack_lock.$name.stderr" "$attempt" <<'PY'
import datetime, hashlib, json, sys
name, lock, want, needle, rc, out, err, attempts = sys.argv[1:9]
# Read both streams: under rch the program's stdout reaches this host on stderr.
both = (open(out, encoding="utf-8", errors="replace").read() + "\n"
        + open(err, encoding="utf-8", errors="replace").read()).splitlines()
shown = any(l.startswith(needle) for l in both)
exp = {"exit": int(want), "needle": needle, "shown": True}
obs = {"exit": int(rc), "needle": needle, "shown": shown}
print(json.dumps({"ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                  "bead": "BD-010", "step": name,
                  "input_sha256": hashlib.sha256(open(lock, "rb").read()).hexdigest(),
                  "expected": exp, "observed": obs, "verdict": "pass" if exp == obs else "fail",
                  "exit_code": int(rc), "attempts": int(attempts)}))
PY
)" || FAILED=1
  echo "$line" | tee -a "$LOG"
  case "$line" in ''|*'"verdict": "fail"'*) FAILED=1 ;; esac
}

step real_lock franken-stack.lock 0 "check-stack: ok"
for g in consume lift data worker oracle pattern ff_sim_00 ff_fa_00 ff_nix_00 ff_ed25519_00 git_rev bundle \
  archive_licence; do
  step "golden_$g" "$FX/$g.toml" 0 "check-stack: ok"
done
step oracle_tool_matches "$FX/oracle.toml" 0 "check-stack: ok" --tool-path "$FX/planted/bin"
step planted_missing_lock_line "$FX/planted/missing_lock_line.toml" 8 "FFOREST-REF-518 DependencyRowIncomplete" \
  --root "$FX/planted/root"
step planted_wrong_tool_digest "$FX/planted/wrong_tool_digest.toml" 6 "FFOREST-REF-526 OracleToolUnpinned" \
  --tool-path "$FX/planted/bin"

if [ "$FAILED" -ne 0 ]; then exit 8; fi
exit 0
