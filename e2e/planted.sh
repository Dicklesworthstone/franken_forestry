#!/usr/bin/env bash
# BD-020 e2e: `xtask planted` over tests/planted/ (driven by crates/xtask/tests/planted_e2e.rs, which runs the real xtask
# binary wherever cargo runs it; under rch, a remote worker). The full run exits 0 with one results line per fixture
# (pass or pending, zero fail), the pending set is BD-750 x2, BD-117 x1, BD-077 x2, every active negative is refused
# by its owner with a nonzero run, the clean-tree control passes with every step 0, and with BD-117 closed in a
# tracker copy the pending unlisted-exchange-format fixture fails (exit 8). Run from the repository root:
# bash e2e/planted.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/planted.ndjson.
# Exit 0 when every step passes (6 + one per fixture directory), 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/planted.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"
FIXTURES=$(find tests/planted -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')
# A build runner may not sync .beads/ or .git/, so stage tracker export and git history bundle.
mkdir -p e2e/logs/tracker
cp .beads/issues.jsonl e2e/logs/tracker/issues.jsonl
if [ -d .git ]; then
  git bundle create e2e/logs/tracker/history.bundle HEAD >/dev/null 2>&1
fi

# cargo test exits 0 (pass) or 101 (a failed test). Any other code is the build runner's (rch worker selection,
# transfer or disk-budget refusals), so retry it, at most 3 attempts in all; the attempt count is logged.
attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p xtask --locked --test planted_e2e -- --nocapture \
    >"$LOG_DIR/planted.stdout" 2>"$LOG_DIR/planted.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/planted.stdout" "$LOG_DIR/planted.stderr" "$FIXTURES" <<'PY'
import json, sys
rc, attempts, log, out, err, fixtures = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5], int(sys.argv[6])
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
steps = [json.loads(l[l.index("PLANTED-E2E ") + len("PLANTED-E2E "):]) for l in lines if "PLANTED-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
want = 6 + fixtures
ok = rc == 0 and len(steps) == want and len(set(names)) == want and all(s["verdict"] == "pass" for s in steps)
print(f"planted e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass (want {want}), "
      f"cargo exit {rc}, attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
