#!/usr/bin/env bash
# BD-627 e2e: `xtask schedule` (the §41.2 schedule model) in scratch repositories, driven by
# crates/xtask/tests/schedule_e2e.rs, which runs the real xtask binary wherever cargo runs it (under rch, a remote worker):
# report shape on a synthetic tracker, identical bytes on a re-run, --json as canonical P-8, a late synthetic partner
# row moving its dependent's P90, a missing `seed` (exit 8 naming it), rework_q "2/4" (218), the committed owner-set
# constants (exit 8 naming the five unset keys), and the real tracker export with fixture constants (exit 0,
# unestimated beads listed). Run from the repository root:
# bash e2e/schedule.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/schedule.ndjson.
# Exit 0 when all 8 steps pass, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/schedule.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"
# A build runner may not sync .beads/, so the tracker export also travels as e2e/logs/tracker/issues.jsonl.
mkdir -p e2e/logs/tracker
cp .beads/issues.jsonl e2e/logs/tracker/issues.jsonl

# cargo test exits 0 (pass) or 101 (a failed test). Any other code is the build runner's (rch worker selection,
# transfer or disk-budget refusals), so retry it, at most 3 attempts in all; the attempt count is logged.
attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p xtask --locked --test schedule_e2e -- --nocapture \
    >"$LOG_DIR/schedule.stdout" 2>"$LOG_DIR/schedule.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/schedule.stdout" "$LOG_DIR/schedule.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
steps = [json.loads(l[l.index("SCHEDULE-E2E ") + len("SCHEDULE-E2E "):]) for l in lines if "SCHEDULE-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
want = 8
ok = rc == 0 and len(steps) == want and len(set(names)) == want and all(s["verdict"] == "pass" for s in steps)
print(f"schedule e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass (want {want}), "
      f"cargo exit {rc}, attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
