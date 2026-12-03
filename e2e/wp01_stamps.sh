#!/usr/bin/env bash
# BD-037 e2e: TemporalStamp, query modes, VintageRef, FMT-SNAP-1 Snapshot, DocRef.
# Run from the repository root: bash e2e/wp01_stamps.sh
# Writes 9 P-8 NDJSON lines to ${E2E_LOG:-target/e2e/wp01_stamps.ndjson} and stdout.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_PATH="${E2E_LOG:-target/e2e/wp01_stamps.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
RAW_OUT="${LOG_PATH}.stdout"
RAW_ERR="${LOG_PATH}.stderr"

attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo run --locked --offline -q -j 1 -p fforest-core --example stamps_probe \
    <<<"all" >"$RAW_OUT" 2>"$RAW_ERR"
  rc=$?
  set -e
  case "$rc" in 0|8|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$LOG_PATH" "$RAW_OUT" "$RAW_ERR" <<'PY'
import json, sys
rc, log_path, out_path, err_path = int(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
lines = (open(out_path, encoding="utf-8", errors="replace").read() + "\n"
         + open(err_path, encoding="utf-8", errors="replace").read()).splitlines()
records = []
for l in lines:
    if '"bead":"BD-037"' in l:
        records.append(json.loads(l[l.index("{"):]))
with open(log_path, "w", encoding="utf-8") as f:
    for rec in records:
        s = json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(s)
        f.write(s + "\n")
want = 9
ok = rc == 0 and len(records) == want and len({r["step"] for r in records}) == want and all(r["verdict"] == "pass" for r in records)
print(f"wp01_stamps e2e: {sum(r['verdict'] == 'pass' for r in records)}/{len(records)} steps pass (want {want}), exit {rc}: {'pass' if ok else 'FAIL'}", file=sys.stderr)
sys.exit(0 if ok else 8)
PY
