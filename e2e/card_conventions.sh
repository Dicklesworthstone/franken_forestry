#!/usr/bin/env bash
# BD-022 e2e: registries/card_conventions.toml against the golden, then the string-level basis fixture with the row
# removed (FFOREST-REF-531) and restored ("Moisture.DryBasis", 10,800 MPa at 12%), driven by the fforest-core
# integration test crates/fforest-core/tests/card_conventions_e2e.rs wherever cargo runs it (under rch, a remote worker).
# Run from the repository root: bash e2e/card_conventions.sh
# Each step's JSON line (input_sha256 = SHA-256 of the registry bytes the step used) is printed and appended to
# ${E2E_LOG_DIR:-target/e2e}/card_conventions.ndjson. Exit 0 when all 3 steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/card_conventions.ndjson"
BUILD_DIR="$ROOT/target/e2e-build"

# cargo test exits 0 (pass) or 101 (a failed test). Any other code is the build runner's (rch worker selection,
# transfer or disk-budget refusals), so retry it, at most 3 attempts in all; the attempt count is logged. `-j 2`
# keeps the build's core estimate within the smaller workers' slots (rch RCH-I003 otherwise refuses them).
attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -q -j 2 -p fforest-core --locked --test card_conventions_e2e -- --nocapture \
    >"$LOG_DIR/card_conventions.stdout" 2>"$LOG_DIR/card_conventions.stderr"
  rc=$?
  set -e
  case "$rc" in 0|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$attempt" "$LOG" "$LOG_DIR/card_conventions.stdout" "$LOG_DIR/card_conventions.stderr" <<'PY'
import datetime, hashlib, json, sys
rc, attempts, log, out, err = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = (open(out, encoding="utf-8", errors="replace").read() + "\n"
         + open(err, encoding="utf-8", errors="replace").read()).splitlines()
# The marker may follow interleaved progress output on the same line (cargo -q prints dots, and under rch
# the two streams arrive merged), so it is found anywhere in the line, not only at its start.
steps = [json.loads(l[l.index("CARDCONV-E2E ") + len("CARDCONV-E2E "):]) for l in lines if "CARDCONV-E2E " in l]
ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
for i, s in enumerate(steps):
    sha = hashlib.sha256(bytes.fromhex(s.pop("input_hex"))).hexdigest()
    steps[i] = {"ts": ts, "bead": s["bead"], "step": s["step"], "input_sha256": sha, **{k: s[k] for k in
                ("expected", "observed", "verdict", "exit_code")}}
with open(log, "a", encoding="utf-8") as f:
    for s in steps:
        s["attempts"] = attempts
        line = json.dumps(s, ensure_ascii=False)
        print(line)
        f.write(line + "\n")
names = [s["step"] for s in steps]
ok = rc == 0 and len(steps) == 3 and len(set(names)) == 3 and all(s["verdict"] == "pass" for s in steps)
print(f"card_conventions e2e: {sum(s['verdict'] == 'pass' for s in steps)}/{len(steps)} steps pass, cargo exit {rc}, "
      f"attempts {attempts}: {'pass' if ok else 'FAIL'}")
sys.exit(0 if ok else 8)
PY
