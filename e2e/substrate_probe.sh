#!/usr/bin/env bash
# BD-019 e2e: the real `xtask substrate-probe` on a fixture forestry checkout with two git stack rows whose remotes are
# local fixture repositories (`--origin`, no network) and a fixture registries/hosts.toml: the read verb lists moves
# and prints the probe digest (re-derived from the printed probe JSON) and writes nothing; `--record` writes
# docs/delivery/drift/<k>/<probe hex>.json; an exact re-run returns the prior record (SHA-256 unchanged); a dry run
# writes nothing; a force-moved tag is a RetargetedTag with both full ids; a record with no gate records holds every
# move (NoOp with reason, no STACK-AMEND draft); usage errors exit 2, an unreachable origin 5, a corrupt store record
# FFOREST-REF-218 (exit 8). Driven by crates/xtask/tests/substrate_probe_e2e.rs, which runs the real xtask binary wherever
# cargo runs it (under rch, a remote worker).
# Run from the repository root:
# bash e2e/substrate_probe.sh
# Each step's JSON line is printed and appended to ${E2E_LOG_DIR:-target/e2e}/substrate_probe.ndjson.
# Exit 0 when all 11 steps pass, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/substrate_probe.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"

# cargo test exits 0 (pass) or 101 (a failed test). Any other code is the build runner's (rch worker selection,
# transfer or disk-budget refusals), so retry it, at most 3 attempts in all; the attempt count is logged. `-j 2`
# keeps the build's core estimate within the smaller workers' slots (rch RCH-I003 otherwise refuses them).
attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p xtask --locked --test substrate_probe_e2e -- --nocapture \
    >"$LOG_DIR/substrate_probe.stdout" 2>"$LOG_DIR/substrate_probe.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/substrate_probe.stdout" "$LOG_DIR/substrate_probe.stderr" <<'PY'
import json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
# The marker may follow interleaved progress output on the same line (cargo -q prints dots, and under rch
# the two streams arrive merged), so it is found anywhere in the line, not only at its start.
steps = [json.loads(l[l.index("PROBE-E2E ") + len("PROBE-E2E "):]) for l in lines if "PROBE-E2E " in l]
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
ok = rc == 0 and len(steps) == 11 and len(set(names)) == 11 and all(s["verdict"] == "pass" for s in steps)
print(f"substrate_probe e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass, cargo exit {rc}, "
      f"attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
