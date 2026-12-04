#!/usr/bin/env bash
# BD-652 E2E verification for §12.4 FMT-RECOVERY-1 and clean-host authority restoration drill
# (GATE-LEDGER-01 recovery leg + RPO/RTO measurements for BD-078).
#
# Usage: FF_E2E_LOG=target/e2e/recovery.ndjson bash e2e/recovery.sh
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOG_PATH="${FF_E2E_LOG:-$ROOT/target/e2e/recovery.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
: > "$LOG_PATH"

PROBE_BIN="${RECOVERY_PROBE_BIN:-}"
if [[ -z "$PROBE_BIN" ]]; then
  for cand in \
    "$ROOT/target/debug/examples/recovery_probe" \
    "$ROOT/target/release/examples/recovery_probe"
  do
    if [[ -x "$cand" ]]; then
      PROBE_BIN="$cand"
      break
    fi
  done
fi

if [[ -n "$PROBE_BIN" && -x "$PROBE_BIN" ]]; then
  OUT="$("$PROBE_BIN" 2>"$ROOT/target/e2e/recovery.err")"
  RC=$?
else
  OUT="$(cargo run -q -j 2 --locked -p fforest-ledger --example recovery_probe 2>"$ROOT/target/e2e/recovery.err")"
  RC=$?
fi

if [[ "$RC" -ne 0 ]]; then
  echo "e2e/recovery.sh: recovery_probe failed (rc=$RC)" >&2
  cat "$ROOT/target/e2e/recovery.err" >&2 || true
  exit 8
fi

python3 - "$OUT" "$LOG_PATH" <<'PY'
import datetime, hashlib, json, sys

raw, log_path = sys.argv[1], sys.argv[2]
data = json.loads(raw)
ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
input_sha = hashlib.sha256(raw.encode("utf-8")).hexdigest()
metrics = data["metrics"]

steps = [
    ("backup_and_manifest", "manifest_digest_present", f"digest={data['manifest_digest']}", True, 0, None),
    ("missing_cas_241", "code=241", f"code={data['missing_cas_code']}", data["missing_cas_code"] == 241, 6, None),
    ("reconcile_authority", "spent_alpha=35000", f"spent_alpha={data['spent_alpha_millionths']}", data["spent_alpha_millionths"] == 35000, 0, None),
    ("trust_root_recovery", "witnesses=1", f"witnesses={data['verified_witness_count']}", data["verified_witness_count"] == 1, 0, None),
    ("signed_receipt_and_reopen", "receipt_digest_present", f"receipt={data['receipt_digest']}", bool(data["receipt_digest"]), 0, None),
    ("erased_payload_replay_243", "code=243", f"code={data['replay_erased_code']}", data["replay_erased_code"] == 243, 3, None),
    (
        "rpo_rto_measurement",
        "rpo_bytes=0 rto_s<=86400 authority_loss=0",
        f"rpo_bytes={metrics['rpo_bytes']} rto_s={metrics['rto_s']} authority_loss={metrics['authority_loss_count']}",
        metrics["meets_open_ledger_2_defaults"] and metrics["authority_loss_count"] == 0,
        0,
        {"rpo_bytes": metrics["rpo_bytes"], "rto_s": metrics["rto_s"]},
    ),
]

all_ok = True
with open(log_path, "a", encoding="utf-8") as fh:
    for step, exp, obs, ok, ec, extra in steps:
        if not ok:
            all_ok = False
        row = {
            "ts": ts,
            "bead": "BD-652",
            "step": step,
            "input_sha256": input_sha,
            "expected": exp,
            "observed": obs,
            "verdict": "pass" if ok else "fail",
            "exit_code": ec,
        }
        if extra:
            row.update(extra)
        line = json.dumps(row, sort_keys=True, separators=(",", ":"))
        print(line)
        fh.write(line + "\n")

sys.exit(0 if all_ok else 8)
PY
