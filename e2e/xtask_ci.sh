#!/usr/bin/env bash
# BD-021 e2e: the real `xtask ci` (§31.10, ADR-SCOPE-05), driven by crates/xtask/tests/ci_e2e.rs (an ignored test: the
# ci run's own `cargo test --locked` step would otherwise run it again), which runs the real xtask binary wherever
# cargo runs it (under rch, a remote worker) on a fresh repository holding the working tree, fixture hosts.toml
# (a local and a build row for the running os/arch) and the tracker export: a local-host run (exit 0, receipt note
# binding the canonical xtask it built), the canonical xtask rebuilt from a second copy at another path (same
# SHA-256) and, planted, a plain debug build of both copies (different), a build-host run (second receipt),
# `xtask ci compare` (agree except host and timings), an unregistered host and a dirty tree (240), `verify-receipt`
# on a passing chain (0, the digest re-derived from a rebuild), over forged xtask digests (240) and over a commit
# without a note (240), one planted fixture per check family in one commit (each owning step's code, the run's exit
# its first failing step's), and `verify-receipt` over that failing receipt (240). Three full ci runs: expect tens of
# minutes. Run from the repository root:
# bash e2e/xtask_ci.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/xtask_ci.ndjson.
# Exit 0 when all 20 steps pass, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/xtask_ci.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"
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
    cargo test -q -j 2 -p xtask --locked --test ci_e2e -- --ignored --nocapture \
    >"$LOG_DIR/xtask_ci.stdout" 2>"$LOG_DIR/xtask_ci.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/xtask_ci.stdout" "$LOG_DIR/xtask_ci.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
steps = [json.loads(l[l.index("XTASK-CI-E2E ") + len("XTASK-CI-E2E "):]) for l in lines if "XTASK-CI-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
want = 20
ok = rc == 0 and len(steps) == want and len(set(names)) == want and all(s["verdict"] == "pass" for s in steps)
print(f"xtask ci e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass (want {want}), "
      f"cargo exit {rc}, attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
