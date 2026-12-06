#!/usr/bin/env bash
# BD-090: §33.4 S0 data-contract golden round-trip, negative-218, and SHA256SUMS verifier.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

GOLDEN_DIR="crates/fforest-core/tests/golden/data_contract"
mkdir -p e2e/logs
LOG="e2e/logs/data_contract_goldens.jsonl"
: > "$LOG"

FAIL=0

emit_line() {
  local step="$1"
  local sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local exit_code="$6"
  local ts
  ts="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  printf '{"ts":"%s","bead":"BD-090","step":"%s","input_sha256":"%s","expected":%s,"observed":%s,"verdict":"%s","exit_code":%d}\n' \
    "$ts" "$step" "$sha" "$expected" "$observed" "$verdict" "$exit_code" | tee -a "$LOG"
}

# Step 1: cargo test -p fforest-core data_contract::
SUM_SHA="$(shasum -a 256 "$GOLDEN_DIR/SHA256SUMS" | awk '{print $1}')"
set +e
cargo test -q -j 1 --locked -p fforest-core --lib data_contract:: >/dev/null 2>&1
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "cargo_test_data_contract" "$SUM_SHA" '{"exit":0}' '{"exit":0}' "pass" 0
else
  emit_line "cargo_test_data_contract" "$SUM_SHA" '{"exit":0}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

# Step 2 & 3: round-trip every positive golden and every planted negative through bd090_golden_probe
REQ_FILE="$(mktemp)"
OUT_FILE="$(mktemp)"
trap 'rm -f "$REQ_FILE" "$OUT_FILE"' EXIT

python3 -I - "$GOLDEN_DIR" "$REQ_FILE" <<'PY'
import json, pathlib, sys
g = pathlib.Path(sys.argv[1])
positives = [
    ("datasource_record_t1.json", "DataSourceRecord"),
    ("datasource_record_t2_masked.json", "DataSourceRecord"),
    ("datasource_record_t3_t4.json", "VecDataSourceRecord"),
    ("mirror_receipt.json", "MirrorReceipt"),
    ("week1_receipt.json", "MirrorReceipt"),
    ("source_row_ldaf.json", "SourceRow"),
    ("source_row_sk_sfvi.json", "SourceRow"),
    ("covmask_gedi.json", "CoverageMask"),
    ("covmask_ssurgo_forprod.json", "CoverageMask"),
    ("covmask_ids_extent.json", "CoverageMask"),
    ("corpus_mvc0.json", "ValidationCorpusManifest"),
    ("corpus_fs2.json", "ValidationCorpusManifest"),
    ("corpus_synthetic.json", "ValidationCorpusManifest"),
    ("resolver_spec_first_pub.json", "ResolverSourceSpec"),
    ("resolver_spec_final_rev.json", "ResolverSourceSpec"),
    ("provenance_empty.json", "DataLaneProvenance"),
    ("provenance_mixed.json", "DataLaneProvenance"),
    ("notice_bundle.json", "NoticeBundle"),
    ("entitlement_open_ended.json", "Entitlement"),
    ("ingest_leaf_result.json", "IngestLeafResult"),
    ("ingest_leaf_result_refused.json", "IngestLeafResult"),
    ("quarantine_report.json", "VecQuarantineReport"),
    ("emitted_rows.json", "VecEmittedRow"),
]
negatives = [
    ("negative/reordered_keys.json", "CoverageMask"),
    ("negative/duplicate_key.json", "CoverageMask"),
    ("negative/whitespace.json", "CoverageMask"),
    ("negative/float_for_int.json", "EmittedRow"),
    ("negative/uppercase_hex.json", "NoticeBundle"),
    ("negative/short_digest.json", "IngestLeafResult"),
    ("negative/trailing_newline.json", "MirrorReceipt"),
]
lines = []
for name, kind in positives + negatives:
    raw = (g / name).read_text(encoding="utf-8")
    lines.append(json.dumps({"kind": kind, "op": "roundtrip", "p8": raw}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
pathlib.Path(sys.argv[2]).write_text("\n".join(lines) + "\n", encoding="utf-8")
PY

set +e
cargo run -q -j 1 --locked -p fforest-core --example bd090_golden_probe < "$REQ_FILE" > "$OUT_FILE"
PROBE_RC=$?
set -e

python3 -I - "$GOLDEN_DIR" "$OUT_FILE" "$PROBE_RC" "$LOG" <<'PY'
import datetime, hashlib, json, pathlib, sys
g = pathlib.Path(sys.argv[1])
out_lines = [l for l in pathlib.Path(sys.argv[2]).read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
probe_rc = int(sys.argv[3])
log_path = pathlib.Path(sys.argv[4])

positives = [
    "datasource_record_t1.json", "datasource_record_t2_masked.json", "datasource_record_t3_t4.json",
    "mirror_receipt.json", "week1_receipt.json", "source_row_ldaf.json", "source_row_sk_sfvi.json",
    "covmask_gedi.json", "covmask_ssurgo_forprod.json", "covmask_ids_extent.json",
    "corpus_mvc0.json", "corpus_fs2.json", "corpus_synthetic.json",
    "resolver_spec_first_pub.json", "resolver_spec_final_rev.json",
    "provenance_empty.json", "provenance_mixed.json", "notice_bundle.json",
    "entitlement_open_ended.json", "ingest_leaf_result.json", "ingest_leaf_result_refused.json",
    "quarantine_report.json", "emitted_rows.json",
]
negatives = [
    "negative/reordered_keys.json", "negative/duplicate_key.json", "negative/whitespace.json",
    "negative/float_for_int.json", "negative/uppercase_hex.json", "negative/short_digest.json",
    "negative/trailing_newline.json",
]
ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
failed = False
if probe_rc != 0 or len(out_lines) != len(positives) + len(negatives):
    rec = {"ts": ts, "bead": "BD-090", "step": "probe_exec", "input_sha256": "", "expected": len(positives) + len(negatives), "observed": len(out_lines), "verdict": "fail", "exit_code": probe_rc or 8}
    line = json.dumps(rec, separators=(",", ":"))
    print(line)
    with log_path.open("a", encoding="utf-8") as f:
        f.write(line + "\n")
    sys.exit(8)

for idx, name in enumerate(positives):
    data = (g / name).read_bytes()
    sha = hashlib.sha256(data).hexdigest()
    resp = json.loads(out_lines[idx])
    ok = resp.get("ok") is True and resp.get("sha256") == sha and resp.get("exit") == 0
    if not ok:
        failed = True
    rec = {"ts": ts, "bead": "BD-090", "step": f"golden:{name}", "input_sha256": sha, "expected": sha, "observed": resp.get("sha256", ""), "verdict": "pass" if ok else "fail", "exit_code": 0 if ok else 8}
    line = json.dumps(rec, separators=(",", ":"))
    print(line)
    with log_path.open("a", encoding="utf-8") as f:
        f.write(line + "\n")

for j, name in enumerate(negatives):
    data = (g / name).read_bytes()
    sha = hashlib.sha256(data).hexdigest()
    resp = json.loads(out_lines[len(positives) + j])
    ok = resp.get("exit") == 8 and resp.get("code") == "FFOREST-REF-218"
    if not ok:
        failed = True
    rec = {"ts": ts, "bead": "BD-090", "step": f"negative:{name}", "input_sha256": sha, "expected": {"exit": 8, "code": "FFOREST-REF-218"}, "observed": {"exit": resp.get("exit"), "code": resp.get("code")}, "verdict": "pass" if ok else "fail", "exit_code": 0 if ok else 8}
    line = json.dumps(rec, separators=(",", ":"))
    print(line)
    with log_path.open("a", encoding="utf-8") as f:
        f.write(line + "\n")

if failed:
    sys.exit(8)
PY
PY_RC=$?
if [ "$PY_RC" -ne 0 ]; then
  FAIL=1
fi

# Step 4: verify SHA256SUMS
set +e
(cd "$GOLDEN_DIR" && shasum -a 256 -c SHA256SUMS >/dev/null 2>&1)
RC=$?
set -e
if [ "$RC" -eq 0 ]; then
  emit_line "sha256sums_verify" "$SUM_SHA" '{"exit":0}' '{"exit":0}' "pass" 0
else
  emit_line "sha256sums_verify" "$SUM_SHA" '{"exit":0}' "{\"exit\":$RC}" "fail" "$RC"
  FAIL=1
fi

if [ "$FAIL" -ne 0 ]; then
  exit 8
fi
exit 0
