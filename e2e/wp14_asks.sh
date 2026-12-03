#!/usr/bin/env bash
# BD-454 e2e: FMT-ASK-1 (`registries/upstream_asks.toml`) verified by `xtask check-registries`.
# Driven by crates/xtask/tests/wp14_asks_e2e.rs (runs the real xtask binary under rch).
# Run from the repository root: bash e2e/wp14_asks.sh
# Writes 6 JSON lines to ${E2E_LOG_DIR:-target/e2e}/BD-454.jsonl and stdout.
# Exit 0 when all 6 steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/BD-454.jsonl"
BUILD_DIR="$ROOT/target/e2e-build"

attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 1 -p xtask --locked --test wp14_asks_e2e -- --nocapture \
    >"$LOG_DIR/wp14_asks.stdout" 2>"$LOG_DIR/wp14_asks.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/wp14_asks.stdout" "$LOG_DIR/wp14_asks.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
steps = [json.loads(l[l.index("WP14-ASKS-E2E ") + len("WP14-ASKS-E2E "):]) for l in lines if "WP14-ASKS-E2E " in l]
with open(log, "w", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
want = 6
ok = rc == 0 and len(steps) == want and len(set(names)) == want and all(s["verdict"] == "pass" for s in steps)
print(f"wp14_asks e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass (want {want}), "
      f"cargo exit {rc}, attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
