#!/usr/bin/env bash
# BD-066 e2e: exercises FMT-CERT-1 certificates, determinism classes, CAS digest verification,
# registries/kernels.toml validation, and xtask check-det on planted fixtures & clean tree.
# Usage: cargo build -p fforest-ledger --examples && cargo build -p xtask && bash e2e/cert.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROBE="${FFOREST_CERT_PROBE:-$ROOT/target/debug/examples/cert_probe}"
XTASK="${FFOREST_XTASK_BIN:-$ROOT/target/debug/xtask}"
OUT_DIR="$ROOT/target/e2e"
mkdir -p "$OUT_DIR"
OUT_FILE="$OUT_DIR/cert.ndjson"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

if [ ! -x "$PROBE" ]; then
  echo "cert_probe binary missing at $PROBE; build with cargo build -p fforest-ledger --examples" >&2
  exit 8
fi
if [ ! -x "$XTASK" ]; then
  echo "xtask binary missing at $XTASK; build with cargo build -p xtask" >&2
  exit 8
fi

RAW_PROBE="$("$PROBE" "$ROOT/registries/kernels.toml" "$TMP_DIR/probe")"

# Step 7: run xtask check-det on both planted fixtures (expecting 246, exit 8) and on the clean tree (exit 0).
python3 - "$ROOT" "$XTASK" "$TMP_DIR/det" "$RAW_PROBE" "$OUT_FILE" <<'PY'
import datetime, hashlib, json, pathlib, shutil, subprocess, sys

root = pathlib.Path(sys.argv[1])
xtask = sys.argv[2]
scratch_base = pathlib.Path(sys.argv[3])
raw_probe = sys.argv[4]
out_path = pathlib.Path(sys.argv[5])

ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

def apply_edit_file(src_text: str, edit_text: str) -> str:
    lines = edit_text.splitlines(keepends=True)
    i = 0
    text = src_text
    while i < len(lines):
        if lines[i].strip() == "@@ old":
            i += 1
            old_buf = []
            while i < len(lines) and lines[i].strip() != "@@ new":
                old_buf.append(lines[i])
                i += 1
            i += 1
            new_buf = []
            while i < len(lines) and lines[i].strip() != "@@ end":
                new_buf.append(lines[i])
                i += 1
            old_s = "".join(old_buf)
            new_s = "".join(new_buf)
            assert text.count(old_s) == 1, f"expected unique match for planted edit"
            text = text.replace(old_s, new_s, 1)
        i += 1
    return text

def run_planted(fixture_name: str, needle: str) -> tuple[bool, int, str, str]:
    work = scratch_base / fixture_name
    shutil.copytree(root / "registries", work / "registries")
    for crate in ("fforest-core", "fforest-verify", "fforest-ledger"):
        shutil.copytree(root / "crates" / crate, work / "crates" / crate)
    edit_rel = pathlib.Path("crates/fforest-ledger/src/replay.rs.edit")
    edit_path = root / "tests/planted" / fixture_name / edit_rel
    target = work / "crates/fforest-ledger/src/replay.rs"
    edit_bytes = edit_path.read_bytes()
    target.write_text(apply_edit_file(target.read_text(encoding="utf-8"), edit_bytes.decode("utf-8")), encoding="utf-8")
    proc = subprocess.run([xtask, "check-det", "--root", str(work)], capture_output=True, text=True)
    combined = (proc.stdout + proc.stderr).strip()
    ok = proc.returncode == 8 and "FFOREST-REF-246" in combined and needle in combined
    return ok, proc.returncode, combined, hashlib.sha256(edit_bytes).hexdigest()

ok_sin, rc_sin, out_sin, sha_sin = run_planted("det-f64-sin", "f64::sin")
ok_und, rc_und, out_und, sha_und = run_planted("det-undeclared-kernel", "unlisted-planted-kernel")
proc_clean = subprocess.run([xtask, "check-det", "--root", str(root)], capture_output=True, text=True)
ok_clean = proc_clean.returncode == 0

rows = []
all_pass = True
for line in raw_probe.splitlines():
    if not line.strip():
        continue
    row = json.loads(line)
    row["ts"] = ts
    if row.get("verdict") != "pass":
        all_pass = False
    rows.append(row)

step7_ok = ok_sin and ok_und and ok_clean
all_pass = all_pass and step7_ok
rows.append({
    "ts": ts,
    "bead": "BD-066",
    "step": "7_check_det_planted_and_clean",
    "input_sha256": hashlib.sha256((sha_sin + ":" + sha_und).encode()).hexdigest(),
    "expected": "det-f64-sin=246/8 det-undeclared-kernel=246/8 clean=0",
    "observed": f"det-f64-sin=rc:{rc_sin} det-undeclared-kernel=rc:{rc_und} clean=rc:{proc_clean.returncode}",
    "verdict": "pass" if step7_ok else "fail",
    "exit_code": 0 if step7_ok else 8,
})

encoded_lines = [json.dumps(r, sort_keys=True, separators=(",", ":")) for r in rows]
for l in encoded_lines:
    print(l)
out_path.write_text("\n".join(encoded_lines) + "\n", encoding="utf-8")
if len(encoded_lines) != 7 or not all_pass:
    sys.exit(8)
PY
