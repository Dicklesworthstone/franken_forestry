#!/usr/bin/env bash
# BD-040 e2e: §11.4 / §29.7 refusal catalogue (`xtask check-refusals` + `fforest-core` `refusal_probe`).
# Run from the repository root: bash e2e/wp01_refusals.sh
# Writes 15 NDJSON lines to ${E2E_LOG:-target/e2e/wp01_refusals.ndjson} and stdout.
# Exit 0 iff all 15 steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_PATH="${E2E_LOG:-target/e2e/wp01_refusals.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
CHECK_OUT="${LOG_PATH}.check.out"
RAW_OUT="${LOG_PATH}.stdout"
RAW_ERR="${LOG_PATH}.stderr"

set +e
CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run --locked --offline -q -j 1 -p xtask -- check-refusals --root "$ROOT" \
  >"$CHECK_OUT" 2>&1
check_rc=$?
set -e

attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo run --locked --offline -q -j 1 -p fforest-core --example refusal_probe \
    <<<"all" >"$RAW_OUT" 2>"$RAW_ERR"
  rc=$?
  set -e
  case "$rc" in 0|8|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$ROOT" "$check_rc" "$CHECK_OUT" "$rc" "$LOG_PATH" "$RAW_OUT" "$RAW_ERR" <<'PY'
import datetime, hashlib, json, pathlib, sys
root = pathlib.Path(sys.argv[1])
check_rc, check_path, rc, log_path, out_path, err_path = (
    int(sys.argv[2]), sys.argv[3], int(sys.argv[4]), sys.argv[5], sys.argv[6], sys.argv[7]
)
ts = datetime.datetime.now(datetime.timezone.utc).isoformat().replace("+00:00", "Z")
reg_sha = hashlib.sha256((root / "registries/refusals.toml").read_bytes()).hexdigest()
check_obs = open(check_path, encoding="utf-8", errors="replace").read().strip()
records = [{
    "bead": "BD-040",
    "exit_code": check_rc,
    "expected": "exit 0",
    "input_sha256": reg_sha,
    "observed": check_obs,
    "step": "check_refusals_tree",
    "ts": ts,
    "verdict": "pass" if check_rc == 0 else "fail",
}]
lines = (open(out_path, encoding="utf-8", errors="replace").read() + "\n"
         + open(err_path, encoding="utf-8", errors="replace").read()).splitlines()
for l in lines:
    if '"bead":"BD-040"' in l:
        rec = json.loads(l[l.index("{"):])
        rec.setdefault("ts", ts)
        records.append(rec)
with open(log_path, "w", encoding="utf-8") as f:
    for rec in records:
        s = json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(s)
        f.write(s + "\n")
want = 15
ok = check_rc == 0 and rc == 0 and len(records) == want and len({r["step"] for r in records}) == want and all(r["verdict"] == "pass" for r in records)
print(f"wp01_refusals e2e: {sum(r['verdict'] == 'pass' for r in records)}/{len(records)} steps pass (want {want}), exit {rc}: {'pass' if ok else 'FAIL'}", file=sys.stderr)
sys.exit(0 if ok else 8)
PY
