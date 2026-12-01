#!/usr/bin/env bash
# BD-018 e2e: `xtask check-verbs --static` on the real registries/verbs.toml (exit 0, seven staged substrate rows, the
# probes 519/523/525 observed), on registry fixtures (a staged row removed, a required field removed, milestone M5,
# an MCP bucket past seven: FFOREST-REF-218, exit 8), `xtask check-allowlist` with an M3 row placed in dispatch (523,
# exit 8) or as a locked name (exit 0), the FMT-DRIFT-1 output fixture (verifies; unsorted moves and a foreign probe
# 218), and `xtask check-contracts` on a contract citing `fforest substrate nope` (525, exit 8). Driven by
# crates/xtask/tests/verbs_static_e2e.rs, which runs the real xtask binary wherever cargo runs it (under rch, a remote worker).
# Run from the repository root:
# bash e2e/verbs_static.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/verbs_static.ndjson.
# Exit 0 when all 14 steps pass, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/verbs_static.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"

# cargo test exits 0 (pass) or 101 (a failed test). Any other code is the build runner's (rch worker selection,
# transfer or disk-budget refusals), so retry it, at most 3 attempts in all; the attempt count is logged. `-j 2`
# keeps the build's core estimate within the smaller workers' slots (rch RCH-I003 otherwise refuses them).
attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p xtask --locked --test verbs_static_e2e -- --nocapture \
    >"$LOG_DIR/verbs_static.stdout" 2>"$LOG_DIR/verbs_static.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/verbs_static.stdout" "$LOG_DIR/verbs_static.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
# The marker may follow interleaved progress output on the same line (cargo -q prints dots, and under rch
# the two streams arrive merged), so it is found anywhere in the line, not only at its start.
steps = [json.loads(l[l.index("VERBS-E2E ") + len("VERBS-E2E "):]) for l in lines if "VERBS-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
ok = rc == 0 and len(steps) == 14 and len(set(names)) == 14 and all(s["verdict"] == "pass" for s in steps)
print(f"verbs_static e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass, cargo exit {rc}, "
      f"attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
