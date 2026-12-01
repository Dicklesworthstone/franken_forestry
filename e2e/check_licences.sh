#!/usr/bin/env bash
# BD-015 e2e: `xtask check-licences` in internal mode (the real tree; BD-014's fixture lock and crates from a temporary
# CARGO_HOME with its held row, without any row (518/8), and with an empty CARGO_HOME (exit 5)) and in release mode
# (the real M0 registry refusing 269/7; clean tar.gz and zip artifacts; eight planted 269/7 conditions), driven by the
# integration test crates/xtask/tests/check_licences_e2e.rs, which runs the real xtask binary wherever cargo runs it (under
# rch, a remote worker). Run from the repository root: bash e2e/check_licences.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/check_licences.ndjson.
# Exit 0 when all 15 steps pass, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/check_licences.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"

# cargo test exits 0 (pass) or 101 (a failed test). Any other code is the build runner's (rch worker selection,
# transfer or disk-budget refusals), so retry it, at most 3 attempts in all; the attempt count is logged. `-j 2`
# keeps the build's core estimate within the smaller workers' slots (rch RCH-I003 otherwise refuses them).
attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p xtask --locked --test check_licences_e2e -- --nocapture \
    >"$LOG_DIR/check_licences.stdout" 2>"$LOG_DIR/check_licences.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/check_licences.stdout" "$LOG_DIR/check_licences.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
# The marker may follow interleaved progress output on the same line (cargo -q prints dots, and under rch
# the two streams arrive merged), so it is found anywhere in the line, not only at its start.
steps = [json.loads(l[l.index("LICENCES-E2E ") + len("LICENCES-E2E "):]) for l in lines if "LICENCES-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
ok = rc == 0 and len(steps) == 15 and len(set(names)) == 15 and all(s["verdict"] == "pass" for s in steps)
print(f"check_licences e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass, cargo exit {rc}, "
      f"attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
