#!/usr/bin/env bash
# BD-444. Exercise the M1 slot in a disposable checkout with the real pin.
# The resulting records belong to that checkout alone.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
logs="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$logs"
run=$(mktemp -d "$logs/wp14-l05.XXXXXX")
# Give RCH a private copy. Include staged, unstaged and new source files
# without ever syncing into another user's live checkout on the worker.
base=$(git rev-parse HEAD)
git diff --no-renames --name-only -z "$base" -- >"$run/paths"
git ls-files --others --exclude-standard -z >>"$run/paths"
overlay=()
while IFS= read -r -d '' path; do
    overlay+=(--overlay-path "$path")
done <"$run/paths"
if [[ ! -s "$run/paths" ]]; then overlay=(--no-overlay); fi
rc=0
# Keep the original log for diagnosis, including an RCH recovery id if needed.
RCH_REQUIRE_REMOTE=1 RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    rch exec --base "$base" --clean-overlay "${overlay[@]}" --source-content-receipt -- \
    cargo test -j 2 --locked --config profile.test.debug=0 --config profile.test.incremental=false \
    -p xtask --test gate_lift_01_e2e -- --ignored --exact lift_l05_e2e --nocapture \
    >"$run/cargo.log" 2>&1 || rc=$?

python3 -I -c '
import json
import sys

rc, source, target = sys.argv[1:]
expected = [
    "row_fields", "patch_digests", "runtime_ids_ingest", "register_m1_slot",
    "premature_record", "stale_record", "gate_record_m1", "check_lifts",
    "golden_inputs", "degenerate_signs", "planted_byte", "record_verify",
    "header_edit", "undeclared_rewrite", "earlier_drift",
]
steps = []
passed = False
with open(source, encoding="utf-8", errors="replace") as log:
    for line in log:
        if "test result: ok. 1 passed; 0 failed;" in line:
            passed = True
        if "LIFT05-E2E " in line:
            steps.append(json.loads(line.split("LIFT05-E2E ", 1)[1]))

with open(target, "a", encoding="utf-8") as out:
    for step in steps:
        text = json.dumps(step, ensure_ascii=False)
        print(text)
        print(text, file=out)
ok = (rc == "0" and passed and [s["step"] for s in steps] == expected
      and all(s["bead"] == "BD-444" and s["verdict"] == "pass" for s in steps))
if not ok:
    print(f"BD-444 rehearsal failed (cargo exit {rc}). See {source}", file=sys.stderr)
    sys.exit(8)
print(f"BD-444 rehearsal passed all {len(steps)} steps. See {target}")
' "$rc" "$run/cargo.log" "$logs/BD-444.jsonl"
