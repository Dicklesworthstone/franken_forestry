#!/usr/bin/env bash
# BD-041 e2e: §30.8 KernelCtl, PhiloxKey, WorkBudget, CancelProbe, DeterminismClass, MillRankKey.
# Run from the repository root: bash e2e/wp01_kernelctl.sh
# Writes 12 NDJSON lines to ${E2E_LOG:-target/e2e/wp01_kernelctl.ndjson} and stdout.
# Exit 0 iff all 12 steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_PATH="${E2E_LOG:-target/e2e/wp01_kernelctl.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
CAPS_OUT="${LOG_PATH}.caps.out"
RAW_OUT="${LOG_PATH}.stdout"
RAW_ERR="${LOG_PATH}.stderr"

set +e
CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run --locked --offline -q -j 1 -p xtask -- check-caps --root "$ROOT" \
  >"$CAPS_OUT" 2>&1
caps_rc=$?
set -e

attempt=0
while :; do
  attempt=$((attempt + 1))
  set +e
  CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo run --locked --offline -q -j 1 -p fforest-core --example kernelctl_probe \
    <<<"all" >"$RAW_OUT" 2>"$RAW_ERR"
  rc=$?
  set -e
  case "$rc" in 0|8|101) break ;; esac
  [ "$attempt" -lt 3 ] || break
done

python3 -I - "$ROOT" "$caps_rc" "$CAPS_OUT" "$rc" "$LOG_PATH" "$RAW_OUT" "$RAW_ERR" <<'PY'
import datetime, hashlib, json, pathlib, sys
root = pathlib.Path(sys.argv[1])
caps_rc, caps_path, rc, log_path, out_path, err_path = (
    int(sys.argv[2]), sys.argv[3], int(sys.argv[4]), sys.argv[5], sys.argv[6], sys.argv[7]
)
ts = datetime.datetime.now(datetime.timezone.utc).isoformat().replace("+00:00", "Z")
core_sha = hashlib.sha256((root / "crates/fforest-core/src/kernelctl.rs").read_bytes()).hexdigest()
caps_obs = open(caps_path, encoding="utf-8", errors="replace").read().strip()
records = [{
    "bead": "BD-041",
    "exit_code": caps_rc,
    "expected": "exit 0, 0 asupersync hits in fforest-core",
    "input_sha256": core_sha,
    "observed": caps_obs,
    "step": "check_caps_core_zero_asupersync",
    "ts": ts,
    "verdict": "pass" if caps_rc == 0 else "fail",
}]
lines = (open(out_path, encoding="utf-8", errors="replace").read() + "\n"
         + open(err_path, encoding="utf-8", errors="replace").read()).splitlines()
for l in lines:
    if '"bead":"BD-041"' in l:
        rec = json.loads(l[l.index("{"):])
        rec.setdefault("ts", ts)
        records.append(rec)
with open(log_path, "w", encoding="utf-8") as f:
    for rec in records:
        s = json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(s)
        f.write(s + "\n")
want = 12
ok = caps_rc == 0 and rc == 0 and len(records) == want and len({r["step"] for r in records}) == want and all(r["verdict"] == "pass" for r in records)
print(f"wp01_kernelctl e2e: {sum(r['verdict'] == 'pass' for r in records)}/{len(records)} steps pass (want {want}), exit {rc}: {'pass' if ok else 'FAIL'}", file=sys.stderr)
sys.exit(0 if ok else 8)
PY
