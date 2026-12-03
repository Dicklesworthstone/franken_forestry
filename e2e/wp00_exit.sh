#!/usr/bin/env bash
# BD-029 e2e: WP-00 exit — every xtask check wired from commit 1 (GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01,
# GATE-REG-01, GATE-SUB-02), fixture bare repository pre-receive hook running `xtask ci verify-receipt <old> <new>`,
# `xtask schedule` runnable, `xtask check-close-reasons` clean over WP-00, and no `.github/workflows`.
# Driven by crates/xtask/tests/wp00_exit_e2e.rs (an ignored test: step 3 runs `xtask ci`, whose `cargo test --locked`
# step would otherwise run this test again).
# Run from the repository root:
#   bash e2e/wp00_exit.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/wp00_exit.ndjson.
# Exit 0 when all 14 steps pass, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/wp00_exit.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"

# Stage tracker export and git history bundle so remote rch workers (which lack .beads/ and .git/)
# can verify the real historical gate commits and real .beads/issues.jsonl.
mkdir -p e2e/logs/tracker
cp .beads/issues.jsonl e2e/logs/tracker/issues.jsonl
if [ -d .git ]; then
  git bundle create e2e/logs/tracker/history.bundle HEAD >/dev/null 2>&1
fi

attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p xtask --locked --test wp00_exit_e2e -- --ignored --nocapture \
    >"$LOG_DIR/wp00_exit.stdout" 2>"$LOG_DIR/wp00_exit.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/wp00_exit.stdout" "$LOG_DIR/wp00_exit.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
steps = [json.loads(l[l.index("WP00-EXIT-E2E ") + len("WP00-EXIT-E2E "):]) for l in lines if "WP00-EXIT-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
want = 14
ok = rc == 0 and len(steps) == want and len(set(names)) == want and all(s["verdict"] == "pass" for s in steps)
print(f"wp00_exit e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass (want {want}), "
      f"cargo exit {rc}, attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
