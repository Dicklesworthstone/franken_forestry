#!/usr/bin/env bash
# BD-813 e2e: §28.6 S0 Ratification and PlanLineRef wire (FMT-RATIFY-1) via stratify/ratify_probe.
# Run from the repository root: bash e2e/ratify.sh
# Writes 10 NDJSON lines to stdout (and ${E2E_LOG:-target/e2e/ratify.ndjson}).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_PATH="${E2E_LOG:-target/e2e/ratify.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
RAW_OUT="${LOG_PATH}.stdout"
RAW_ERR="${LOG_PATH}.stderr"

attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo run --locked --offline -q -j 1 -p fforest-core --example ratify_probe \
    <<<"all" >"$RAW_OUT" 2>"$RAW_ERR"
  rc=$?
  set -e
  case "$rc" in 0|8|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$rc" "$LOG_PATH" "$RAW_OUT" "$RAW_ERR" <<'PY'
import datetime, json, sys
rc, log_path, out_path, err_path = int(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
ts = datetime.datetime.now(datetime.timezone.utc).isoformat().replace("+00:00", "Z")
lines = (open(out_path, encoding="utf-8", errors="replace").read() + "\n"
         + open(err_path, encoding="utf-8", errors="replace").read()).splitlines()
records = []
for l in lines:
    if '"bead":"BD-813"' in l:
        rec = json.loads(l[l.index("{"):])
        rec.setdefault("ts", ts)
        records.append(rec)
with open(log_path, "w", encoding="utf-8") as f:
    for rec in records:
        s = json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(s)
        f.write(s + "\n")
want = 10
ok = rc == 0 and len(records) == want and len({r["step"] for r in records}) == want and all(r["verdict"] == "pass" for r in records)
print(f"ratify e2e: {sum(r['verdict'] == 'pass' for r in records)}/{len(records)} steps pass (want {want}), exit {rc}: {'pass' if ok else 'FAIL'}", file=sys.stderr)
sys.exit(0 if ok else 8)
PY
