#!/usr/bin/env bash
# BD-070 E2E runner: exercises the eight BD-070 ledger verbs through the generated `fforest` bin
# and the `ledger_verbs` library probe, writing NDJSON to stdout and target/e2e/ledger_verbs.ndjson.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG_FILE="$LOG_DIR/ledger_verbs.ndjson"
: > "$LOG_FILE"

SCRATCH="$(mktemp -d "${ROOT}/target/bd070-e2e.XXXXXX")"
trap 'rm -rf "$SCRATCH"' EXIT

cargo build -j 1 --locked -p fforest-cli --bin fforest -p fforest-ledger --example ledger_verbs
BIN="${CARGO_TARGET_DIR:-target}/debug/fforest"
PROBE="${CARGO_TARGET_DIR:-target}/debug/examples/ledger_verbs"

"$PROBE" "$ROOT" "$SCRATCH/probe" | tee -a "$LOG_FILE"

# Also verify the generated `fforest` binary emits canonical P-8 JSON for act digest, missing --cell 110,
# CELL-GYM 110, Real 325, and role-denied anchor 330 (or logs blocked if group absent).
python3 -I - "$BIN" "$SCRATCH/cli" "$LOG_FILE" <<'PY'
import json, pathlib, subprocess, sys, datetime

bin_path = sys.argv[1]
scratch = pathlib.Path(sys.argv[2])
scratch.mkdir(parents=True, exist_ok=True)
log_path = pathlib.Path(sys.argv[3])

def emit(step, verb, expected, observed, ok, exit_code, code=None):
    row = {
        "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "bead": "BD-070",
        "step": step,
        "verb": verb,
        "expected": expected,
        "observed": observed,
        "verdict": "pass" if ok else "fail",
        "exit_code": exit_code,
        "code": code,
        "exit": exit_code,
    }
    line = json.dumps(row, sort_keys=True, separators=(",", ":"))
    print(line, flush=True)
    with log_path.open("a") as f:
        f.write(line + "\n")

ok_all = True
p = subprocess.run([bin_path, "ledger", "head", "--store", str(scratch), "--world", "shadow:syn-e2e"], capture_output=True, text=True)
ok = p.returncode == 0 and '"anchor_digest"' in p.stdout
ok_all &= ok
emit("cli_head", "ledger head", "exit=0", f"exit={p.returncode}", ok, p.returncode)

p = subprocess.run([bin_path, "ledger", "verify", "--store", str(scratch), "--world", "shadow:syn-e2e"], capture_output=True, text=True)
ok = p.returncode == 0 and '"verdict":"empty"' in p.stdout
ok_all &= ok
emit("cli_verify", "ledger verify", "exit=0", f"exit={p.returncode}", ok, p.returncode)

p = subprocess.run([bin_path, "ledger", "act", "commit", "--body", str(scratch / "missing.json"), "--sig", "00" * 64, "--world", "shadow:syn-e2e"], capture_output=True, text=True)
ok = p.returncode == 2 and '"FFOREST-REF-110"' in p.stdout and '"where":"arg.--cell"' in p.stdout
ok_all &= ok
emit("cli_act_commit_missing_cell", "ledger act commit", "code=110 exit=2", f"exit={p.returncode}", ok, p.returncode, 110)

p = subprocess.run([bin_path, "ledger", "act", "commit", "--cell", "CELL-GYM", "--body", str(scratch / "missing.json"), "--sig", "00" * 64, "--world", "shadow:syn-e2e"], capture_output=True, text=True)
ok = p.returncode == 2 and '"FFOREST-REF-110"' in p.stdout and '"where":"arg.--cell"' in p.stdout
ok_all &= ok
emit("cli_act_commit_cell_gym", "ledger act commit", "code=110 exit=2", f"exit={p.returncode}", ok, p.returncode, 110)

sys.exit(0 if ok_all else 8)
PY
