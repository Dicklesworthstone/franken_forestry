#!/usr/bin/env bash
# BD-006 e2e: `xtask check-refusals` on the clean registry (exit 0) and on planted copies (each exit 8, naming the
# offending code). Run from the repository root: bash e2e/check_refusals.sh
# Each step prints one JSON line and appends it to ${E2E_LOG_DIR:-target/e2e}/check_refusals.ndjson.
# Exit 0 when every step passes, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/check_refusals.ndjson"
# Planted copies live under the gitignored .scratch/ and are passed as paths relative to the repository root: under
# rch, `cargo run` may execute on a remote worker, which receives the working tree but not target/.
PLANT_DIR=.scratch/e2e/check_refusals
mkdir -p "$PLANT_DIR"
BUILD_DIR="$ROOT/target/e2e-build"
FAILED=0

python3 -I - "$PLANT_DIR" <<'PY'
import os, re, sys
out = sys.argv[1]
text = open("registries/refusals.toml", encoding="utf-8").read()
head, *rows = text.split("[[refusal]]\n")

def at(code):
    hits = [i for i, r in enumerate(rows) if r.startswith(f'code = "FFOREST-REF-{code}"\n')]
    assert len(hits) == 1, code
    return hits[0]

def write(name, rs):
    with open(os.path.join(out, name + ".toml"), "w", encoding="utf-8") as f:
        f.write(head + "".join("[[refusal]]\n" + r for r in rs))

def edit(code, pattern, new):
    rs = list(rows)
    i = at(code)
    rs[i], n = re.subn(pattern, new, rs[i], count=1, flags=re.M)
    assert n == 1, (code, pattern)
    return rs

write("duplicate_528", rows + [rows[at(528)]])
write("live_tombstone_263", edit(263, r"^retired_by = \[.*\]$", "retired_by = []"))
write("wrong_owner_528", edit(528, r'^owner = "30\.9"$', 'owner = "7.5"'))
write("exit_1_528", edit(528, r"^exit = 8$", "exit = 1"))
write("retired_by_missing_126", edit(126, r"^retired_by = \[.*\]$", 'retired_by = ["FFOREST-REF-999"]'))
write("live_552", edit(552, r"^retired_by = \[.*\]$", "retired_by = []"))
write("reserved_585", rows + ['code = "FFOREST-REF-585"\nname = "PlantedReserved"\nexit = 8\nowner = "30.9"\n'
                             'alt_exits = []\nretired_by = []\n'])
PY

# step NAME REGISTRY EXPECTED_EXIT FINDING ("-" for the clean run, which must print `check-refusals: ok`;
# otherwise "<code>: <Rule>", which must start a finding line, so an App. I mismatch alone cannot pass a step)
step() {
  local name=$1 reg=$2 want=$3 named=$4 rc line attempt=0
  # check-refusals exits only 0, 2, 5 or 8. Any other code is the build runner's (rch worker selection, transfer or
  # disk-budget refusals), so retry it after a pause, at most 3 attempts in all. `-j 2` keeps the build's core
  # estimate within the smaller workers' slots.
  while :; do
    attempt=$((attempt + 1))
    set +e
    CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
      cargo run -q -j 2 -p xtask --locked -- check-refusals --registry "$reg" \
      >"$LOG_DIR/check_refusals.$name.stdout" 2>"$LOG_DIR/check_refusals.$name.stderr"
    rc=$?
    set -e
    case "$rc" in 0|2|5|8) break ;; esac
    [ "$attempt" -lt 3 ] || break
    sleep 30
  done
  line="$(python3 -I - "$name" "$reg" "$want" "$named" "$rc" "$LOG_DIR/check_refusals.$name.stdout" \
    "$LOG_DIR/check_refusals.$name.stderr" <<'PY'
import datetime, hashlib, json, sys
name, reg, want, named, rc, out, err = sys.argv[1:8]
stdout = open(out, encoding="utf-8", errors="replace").read()
stderr = open(err, encoding="utf-8", errors="replace").read()
# Read both streams: under rch the program's stdout reaches this host on stderr.
both = (stdout + "\n" + stderr).splitlines()
if named == "-":
    shown = any(l.startswith("check-refusals: ok") for l in both)
else:
    shown = any(l.startswith(named + ":") for l in both)
exp = {"exit": int(want), "named": named, "shown": True}
obs = {"exit": int(rc), "named": named, "shown": shown}
print(json.dumps({"ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                  "bead": "BD-006", "step": name,
                  "input_sha256": hashlib.sha256(open(reg, "rb").read()).hexdigest(),
                  "expected": exp, "observed": obs, "verdict": "pass" if exp == obs else "fail",
                  "exit_code": int(rc)}))
PY
)" || FAILED=1
  echo "$line" | tee -a "$LOG"
  case "$line" in ''|*'"verdict": "fail"'*) FAILED=1 ;; esac
}

step clean registries/refusals.toml 0 -
step duplicate_528 "$PLANT_DIR/duplicate_528.toml" 8 "FFOREST-REF-528: Duplicate"
step live_tombstone_263 "$PLANT_DIR/live_tombstone_263.toml" 8 "FFOREST-REF-263: Collision"
step wrong_owner_528 "$PLANT_DIR/wrong_owner_528.toml" 8 "FFOREST-REF-528: Block"
step exit_1_528 "$PLANT_DIR/exit_1_528.toml" 8 "FFOREST-REF-528: Exit"
step retired_by_missing_126 "$PLANT_DIR/retired_by_missing_126.toml" 8 "FFOREST-REF-126: Collision"
step live_552 "$PLANT_DIR/live_552.toml" 8 "FFOREST-REF-552: Block"
step reserved_585 "$PLANT_DIR/reserved_585.toml" 8 "FFOREST-REF-585: Block"

if [ "$FAILED" -ne 0 ]; then exit 8; fi
exit 0
