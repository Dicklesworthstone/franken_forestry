#!/usr/bin/env bash
# BD-063 e2e: exercises G-LEDGER (valid cite, 217 dangling, 218 tampered CAS, 214 stale basis)
# and fforest_ledger::humanact::verify (valid Sim act, 247 bad signature).
# Usage: cargo build -p fforest-ledger --examples && bash e2e/ledger_guard.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROBE="${FFOREST_CELL_PROBE:-$ROOT/target/debug/examples/cell_probe}"
OUT_DIR="$ROOT/target/e2e"
mkdir -p "$OUT_DIR"
OUT_FILE="$OUT_DIR/ledger_guard.ndjson"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

if [ ! -x "$PROBE" ]; then
  echo "cell_probe binary missing at $PROBE; build with cargo build -p fforest-ledger --examples" >&2
  exit 8
fi

RAW="$("$PROBE" "$TMP_DIR")"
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
if len(lines) != 6 or not all_pass:
    sys.exit(8)
PY

exit "$RC"
