#!/usr/bin/env bash
# BD-445 e2e: the L-06 lift (FrankenSim fs-rand qmc.rs lines 30-31 and 47-217 -> fforest-core::lift::qmc, Sobol and
# Owen with the B3D-WP-14-05 re-key). On the real tree: the row's fields (excluding 1-29, 32-46, 218-972; two
# patches), both patch digests, the kept lines at the pin (the origin rebuilt from the target hashes to the pinned
# blob, the excluded ranges are the complement of 30-31 and 47-217, and the target is exactly the kept lines but for
# the re-key), `xtask check-lifts` (exit 0, L-06 `verified` from FF-SIM-00's RemoteRef, its L-06/origin_generator
# results row met) and the rebuilt header. On fixture trees under target/e2e/lift/ (fforest-core re-headered for a
# file:// fixture origin carrying the real origin bytes): the clean replay with the real golden run once, every
# `lift::golden::l06_` test at 1 and 4 test threads with the Owen own-seed stability digest equal in both, the 12-axis
# growth fixture, six planted copies refusing FFOREST-REF-519 (exit 8: the excluded `use crate::{Stream, StreamKey,
# ...}` import kept, a Joe-Kuo byte, an altered blob, a path rewrite no patch declares, a header `Excluded:` edit, a
# short origin path) and an Unverified pin replayed with --origin (candidate). Driven by
# crates/xtask/tests/lift_e2e.rs; only the real-tree check-lifts step touches the network (it fetches FF-SIM-00 from
# GitHub once per origin mirror). Run from the repository root: bash e2e/wp14_lift_l06.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/BD-445.jsonl.
# Exit 0 when all 15 steps pass, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/BD-445.jsonl"
BUILD_DIR="$ROOT/target/e2e-build"

# cargo test exits 0 (pass) or 101 (a failed test). Any other code is the build runner's (rch worker selection,
# transfer or disk-budget refusals), so retry it, at most 3 attempts in all; the attempt count is logged. `-j 2`
# keeps the build's core estimate within the smaller workers' slots (rch RCH-I003 otherwise refuses them).
attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p xtask --locked --test lift_e2e -- --exact lift_l06_e2e --nocapture \
    >"$LOG_DIR/wp14_lift_l06.stdout" 2>"$LOG_DIR/wp14_lift_l06.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/wp14_lift_l06.stdout" "$LOG_DIR/wp14_lift_l06.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
# The marker may follow interleaved progress output on the same line (cargo -q prints dots, and under rch
# the two streams arrive merged), so it is found anywhere in the line, not only at its start.
steps = [json.loads(l[l.index("LIFT-E2E ") + len("LIFT-E2E "):]) for l in lines if "LIFT-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
# The bead's seven named steps are among them.
required = ["row_fields", "excluded_ranges_complement", "check_lifts", "golden_once", "owen_stability",
            "twelve_axis", "planted_import"]
ok = (rc == 0 and len(steps) == 15 and len(set(names)) == 15 and all(r in names for r in required)
      and all(s["verdict"] == "pass" for s in steps))
print(f"wp14_lift_l06 e2e (BD-445): {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass, cargo exit {rc}, "
      f"attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
