#!/usr/bin/env bash
# BD-166. Synthetic remeasurement replay on the committed tree only.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
log="${E2E_LOG:-target/e2e/wp05_fiapair.ndjson}"
mkdir -p "$(dirname "$log")"
run="$(mktemp -d "$(dirname "$log")/fiapair.XXXXXXXX")"
base="$(git rev-parse HEAD)"
printf 'FIA pair fixture at %s, RCH log in %s/cargo.log\n' "$base" "$run" >&2
rc=0
RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary RCH_QUEUE_WHEN_BUSY=1 \
  rch exec --require-remote --base "$base" --clean-overlay --no-overlay -- \
  cargo run -q -j 2 --locked --target x86_64-unknown-linux-gnu \
    --config profile.dev.debug=0 --config profile.dev.incremental=false \
    --manifest-path ingest/Cargo.toml -p fforest-ingest --example fiapair_probe \
    -- synthetic all >"$run/cargo.log" 2>&1 || rc=$?

python3 -BI - "$base" "$rc" "$run/cargo.log" "$log" <<'PY'
from datetime import datetime, timezone
from hashlib import sha256
from pathlib import Path
import json
import subprocess
import sys

base, rc, source, dest = sys.argv[1:]
root = "ingest/crates/fforest-ingest/tests/"
def digest(path):
    data = subprocess.check_output(["git", "show", base + ":" + root + path])
    return sha256(data).hexdigest()

fixture = digest("fixtures/fiapair/mod.rs")
expected = {
    "compile": "5/2/1",  # read / training / held out
    **{k: digest("golden/fiapair/" + k + ".p8") for k in ("train", "holdout", "manifest")},
    "lineage": "1/2/0",  # excluded lineages / excluded visits / remaining overlaps
    "residual": "0",
    "daymet": "6.68477",
    "sub_fuzz": "120/3",
    "plot_id": "252/7",
    "missing_evalid": "257/3",
    "unpinned": "258/6",
    "duplicate": "1/true",
}
lines = Path(source).read_text(encoding="utf-8", errors="replace").splitlines()
rows = [line.split("\t") for line in lines if line.startswith("FIAPAIR\t")]
complete = (rc == "0" and len(rows) == len(expected)
            and all(len(row) == 4 and row[1] == fixture and row[2] == step
                    for row, step in zip(rows, expected)))
observed = {row[2]: row[3] for row in rows if len(row) == 4}
ts = datetime.now(timezone.utc).isoformat().replace("+00:00", "Z")
passed = 0
with Path(dest).open("w", encoding="utf-8") as out:
    for step, want in expected.items():
        got = observed.get(step, "missing")
        ok = complete and got == want
        passed += int(ok)
        event = dict(ts=ts, bead="BD-166", step=step, input_sha256=fixture,
                     expected=want, observed=got, verdict="pass" if ok else "fail",
                     exit_code=int(rc))
        line = json.dumps(event, separators=(",", ":"))
        print(line)
        print(line, file=out)
print(f"Synthetic FIA replay at {base} passed {passed}/{len(expected)} steps", file=sys.stderr)
sys.exit(0 if passed == len(expected) else 8)
PY
