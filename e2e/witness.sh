#!/usr/bin/env bash
# BD-068 e2e: exercises FMT-WITNESS-1 receipts against a local bare Git stand-in remote
# (zero network) and synthetic fixture witness keys.
# Usage: cargo build -p fforest-ledger --examples && bash e2e/witness.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROBE="${FFOREST_WITNESS_PROBE:-$ROOT/target/debug/examples/witness_probe}"
KEYS="$ROOT/crates/fforest-ledger/tests/fixtures/witness_keys.toml"
OUT_DIR="$ROOT/target/e2e"
mkdir -p "$OUT_DIR"
OUT_FILE="$OUT_DIR/witness.ndjson"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

if [ ! -x "$PROBE" ]; then
  echo "witness_probe binary missing at $PROBE; build with cargo build -p fforest-ledger --examples" >&2
  exit 8
fi

# Set up a local bare Git stand-in remote and push a synthetic head-manifest commit (no network).
git init --bare -q "$TMP_DIR/remote.git"
git init -q -b main "$TMP_DIR/work"
(
  cd "$TMP_DIR/work"
  git config user.name "witness-e2e"
  git config user.email "witness@example.invalid"
  printf 'e37158d0618cc6b1b02f344cb1654e0e13228e8d422831aa05832d9467033df0\n' > head.manifest
  git add head.manifest
  GIT_AUTHOR_DATE="@1780000000 +0000" GIT_COMMITTER_DATE="@1780000000 +0000" \
    git commit -q --no-gpg-sign -m "witness head manifest"
  git remote add witness-origin "$TMP_DIR/remote.git"
  git push -q witness-origin main:refs/heads/witness-evid
)
COMMIT_ID="$(git -C "$TMP_DIR/remote.git" rev-parse refs/heads/witness-evid)"

RAW="$("$PROBE" "$KEYS" "$COMMIT_ID" "refs/heads/witness-evid")"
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
