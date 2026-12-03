#!/usr/bin/env bash
# BD-446 e2e: GATE-LIFT-01 (M0) through the real recorder. GATE-LIFT-01's committed row is BD-007's seeded row plus
# the (M0, repo) slot, which `xtask gate record GATE-LIFT-01 --register <row.toml>` writes byte for byte over the
# seeded file; duplicate, unparseable, id-mismatched, argv-carrying and unknown-field rows, and a record with no
# registered slot, refuse FFOREST-REF-240. On a fixture checkout of this repository (its tree as it is in a fresh
# repository, with a fixture registries/hosts.toml row for the running machine), `xtask gate record GATE-LIFT-01
# --milestone M0 --scope repo --bead BD-446 -- xtask check-lifts` fetches FF-SIM-00 from its RemoteRef (GitHub), replays
# L-01, L-02, L-03, L-04, L-06 and L-08 at the pin, runs each golden once through cargo and exits 0 with a Pass export:
# every result met (pin, origin blob ids, patch names, zero-fuzz replay, header, excluded lines, golden, golden cases
# at §31.7's denominators, origin generator, the L-02 Dd sum and L-06 Owen stability tests), n 318462, every patch,
# target and golden corpus file an input blob, and ten planted controls (a one-byte drift in each M0 target, an altered
# origin blob id, a surviving excluded line, a header edit, a failing golden) each observing FFOREST-REF-519 with exit
# 8. Then `xtask gate verify` passes; a check writing no measurement document refuses 240; the exact re-run is a
# duplicate; check-close-reasons accepts gate=<id> closing BD-446 and refuses it on BD-444's row; after an (M1, repo)
# slot lands the M0 record still verifies; late registrations refuse 240; and with FF-SIM-00 P-10 Unverified the next
# record is run 2, Fail, exit 8, 529 for every lift. Driven by crates/xtask/tests/gate_lift_01_e2e.rs, which runs the
# real xtask binary wherever cargo runs it (under rch, a remote worker, which needs network access to GitHub).
# Run from the repository root:
# bash e2e/gate_lift_01.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/BD-446.jsonl.
# Exit 0 when all 22 steps pass, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/BD-446.jsonl"
BUILD_DIR="$ROOT/target/e2e-build"

# cargo test exits 0 (pass) or 101 (a failed test). Any other code is the build runner's (rch worker selection,
# transfer or disk-budget refusals), so retry it, at most 3 attempts in all; the attempt count is logged. `-j 2`
# keeps the build's core estimate within the smaller workers' slots (rch RCH-I003 otherwise refuses them).
attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p xtask --locked --test gate_lift_01_e2e -- --nocapture \
    >"$LOG_DIR/gate_lift_01.stdout" 2>"$LOG_DIR/gate_lift_01.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/gate_lift_01.stdout" "$LOG_DIR/gate_lift_01.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
# The marker may follow interleaved progress output on the same line (cargo -q prints dots, and under rch
# the two streams arrive merged), so it is found anywhere in the line, not only at its start.
steps = [json.loads(l[l.index("LIFT01-E2E ") + len("LIFT01-E2E "):]) for l in lines if "LIFT01-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
ok = rc == 0 and len(steps) == 22 and len(set(names)) == 22 and all(s["verdict"] == "pass" for s in steps)
print(f"gate_lift_01 e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass, cargo exit {rc}, "
      f"attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
