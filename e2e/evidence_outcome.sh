#!/usr/bin/env bash
# BD-733 e2e: §36.1 S0 EvidenceOutcome, KillAssessment, BandEvidence classifier, wire digests.
# Run from the repository root: bash e2e/evidence_outcome.sh > target/e2e/evidence_outcome.ndjson
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5

OUT="$(CARGO_PROFILE_DEV_DEBUG=0 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
  cargo run -q -j 1 --locked -p fforest-core --example evidence_probe)"

TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
python3 -I - "$TS" "$OUT" <<'PY'
import json, sys

ts, raw = sys.argv[1], sys.argv[2]
lines = [l for l in raw.splitlines() if l.strip().startswith("{")]
if len(lines) != 9:
    sys.stderr.write(f"expected 9 NDJSON steps from evidence_probe, got {len(lines)}\n")
    sys.exit(8)
fail = 0
for l in lines:
    o = json.loads(l)
    o["ts"] = ts
    if o.get("verdict") != "pass":
        fail = 1
    print(json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
sys.exit(8 if fail else 0)
PY
