#!/usr/bin/env bash
# BD-540 e2e: stages commit-pinned registries/gates.toml & hosts.toml for shipped exports in
# docs/delivery/gates/ and drives intake_probe to verify import, idempotency, addenda, and 240 refusals.
# Usage: cargo build -p fforest-ledger --examples && FF_E2E_LOG=target/e2e/gate_intake.ndjson bash e2e/gate_intake.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROBE="${FFOREST_INTAKE_PROBE:-$ROOT/target/debug/examples/intake_probe}"
OUT_FILE="${FF_E2E_LOG:-$ROOT/target/e2e/gate_intake.ndjson}"
mkdir -p "$(dirname "$OUT_FILE")"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

if [ ! -x "$PROBE" ]; then
  echo "intake_probe binary missing at $PROBE; build with cargo build -p fforest-ledger --examples" >&2
  exit 8
fi

STAGED="$TMP_DIR/staged"
mkdir -p "$STAGED/registries" "$STAGED/docs/delivery"
cp -R "$ROOT/docs/delivery/gates" "$STAGED/docs/delivery/gates"
cp "$ROOT/registries/gates.toml" "$STAGED/registries/gates.toml"
cp "$ROOT/registries/hosts.toml" "$STAGED/registries/hosts.toml"

# Populate commits/<commit>/registries/{gates,hosts}.toml for each shipped export (B3D-WP-00F-b).
python3 - "$ROOT" "$STAGED" <<'PY'
import json, pathlib, subprocess, sys
root, staged = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
for rec_path in sorted((staged / "docs/delivery/gates").glob("*/*.json")):
    rec = json.loads(rec_path.read_text(encoding="utf-8"))
    commit = rec["commit"]
    out_dir = staged / "commits" / commit / "registries"
    out_dir.mkdir(parents=True, exist_ok=True)
    for rel in ("registries/gates.toml", "registries/hosts.toml"):
        p = subprocess.run(["git", "-C", str(root), "show", f"{commit}:{rel}"], capture_output=True)
        if p.returncode == 0:
            (out_dir / pathlib.Path(rel).name).write_bytes(p.stdout)
PY

RAW="$("$PROBE" "$STAGED" "$TMP_DIR/ledger")"
RC=$?

python3 - "$RAW" "$OUT_FILE" <<'PY'
import datetime, json, pathlib, sys
raw, out_path = sys.argv[1], pathlib.Path(sys.argv[2])
ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
lines = []
all_pass = True
for line in raw.splitlines():
    if not line.strip():
        continue
    row = json.loads(line)
    row["ts"] = ts
    if row.get("verdict") != "pass":
        all_pass = False
    encoded = json.dumps(row, sort_keys=True, separators=(",", ":"))
    print(encoded)
    lines.append(encoded)
out_path.write_text("\n".join(lines) + ("\n" if lines else ""), encoding="utf-8")
if len(lines) != 5 or not all_pass:
    sys.exit(8)
PY

exit "$RC"
