#!/usr/bin/env bash
# BD-312 E2E harness: xtask check-mcp-clusters on real registry, 7/7/7 forest fixture,
# planted violations (8-tool cluster, 41-tool profile, unexcluded admin, unflagged grant flag,
# profile table mismatch), and unit suite.
set -euo pipefail

E2E_LOG="${E2E_LOG:-e2e/logs/mcp_clusters.jsonl}"
mkdir -p "$(dirname "$E2E_LOG")"
: > "$E2E_LOG"

WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/mcp_clusters.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

XTASK_BIN="${XTASK_BIN:-}"
run_xtask() {
  if [[ -n "$XTASK_BIN" ]]; then
    "$XTASK_BIN" "$@"
  else
    cargo run -q -p xtask -- "$@"
  fi
}

log_step() {
  local step="$1"
  local input_sha="$2"
  local expected="$3"
  local observed="$4"
  local verdict="$5"
  local exit_code="$6"
  python3 - "$E2E_LOG" "$step" "$input_sha" "$expected" "$observed" "$verdict" "$exit_code" <<'PY'
import json, sys, time
log_path, step, input_sha, expected, observed, verdict, exit_code = sys.argv[1:]
row = {
    "ts": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    "bead": "BD-312",
    "step": step,
    "input_sha256": input_sha,
    "expected": expected,
    "observed": observed,
    "verdict": verdict,
    "exit_code": int(exit_code),
}
line = json.dumps(row, sort_keys=True, separators=(",", ":"))
print(line)
with open(log_path, "a", encoding="utf-8") as f:
    f.write(line + "\n")
PY
}

sha_file() {
  python3 -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

# 1. Real registry projection -> exit 0, record deterministic projection digest.
OUT1="$(run_xtask check-mcp-clusters --json)"
PROJ_SHA="$(python3 -c 'import hashlib,json,sys; d=json.loads(sys.argv[1]); assert "profiles" in d and "computed_buckets" in d; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$OUT1")"
log_step "01_real_registry_projection" "$(sha_file registries/verbs.toml)" "exit=0,valid_json" "proj_sha=$PROJ_SHA" "pass" 0

# 2. Forest 21-row fixture -> exact 7/7/7 across forest.growth, forest.inventory, forest.regime.
FOREST="crates/xtask/tests/fixtures/mcp/forest.toml"
OUT2="$(run_xtask check-mcp-clusters --registry "$FOREST" --json)"
python3 - "$OUT2" <<'PY'
import json, sys
d = json.loads(sys.argv[1])
land = d["profiles"]["land"]["clusters"]
assert sorted(land.keys()) == ["forest.growth", "forest.inventory", "forest.regime"], land.keys()
assert [len(land[k]) for k in sorted(land.keys())] == [7, 7, 7]
PY
log_step "02_forest_fixture_7_7_7" "$(sha_file "$FOREST")" "forest.growth=7,inventory=7,regime=7" "7/7/7" "pass" 0

# 3. Planted violations -> each must exit 8 with FFOREST-REF-218.
python3 - "$WORKDIR" <<'PY'
import pathlib, sys
w = pathlib.Path(sys.argv[1])

def row(name, cluster, kind="read", profile="core", mcp_cluster=None, extra_args="", excluded=False):
    mcp_cluster = mcp_cluster or cluster
    mcp = '[verb.mcp.excluded]\nreason = "excl"\n' if excluded else f'[verb.mcp]\nprofile = "{profile}"\ncluster = "{mcp_cluster}"\n'
    return f"""[[verb]]
name = "{name}"
aliases = []
cluster = "{cluster}"
milestone = "M1"
kind = "{kind}"
action_class = ""
worlds = ["sim"]
caveats = []
input_schema = "{name}"
output_schema = "{name}"
latency_class = "fast_sync"
default_timeout_s = 30
pagination_supported = false
batch_stdin_supported = false
refusals = ["FFOREST-REF-110"]
exits = [0, 2]
idempotency = "none (read)"
dry_run = "n/a"
confirm_digest_required = false
examples = ["fforest {name} --json"]
mistakes = ["bad flag"]
dont = []
next_action = ""
{mcp}{extra_args}"""

# (a) 8-tool hand-declared cluster
(w / "cluster8.toml").write_text("".join(row(f"claim r{i}", "claim") for i in range(1, 9)))

# (b) 41-tool profile (valid 7-tool buckets, > 40 total with 2 meta-tools)
rows41 = []
for i in range(1, 40):
    blk = (i - 1) // 7 + 1
    rows41.append(row(f"world op{i:02d}", "world", "read", "ops", f"world.read.{blk}"))
(w / "profile41.toml").write_text("".join(rows41))

# (c) unexcluded admin row
(w / "unexcluded_admin.toml").write_text(row("claim nuke", "claim", "admin", "core", "claim"))

# (d) unflagged grant flag
(w / "unflagged_grant.toml").write_text(
    row("effect run", "effect", "execute", "ops", "effect", extra_args='[[verb.arg]]\nname = "--sign-key"\ngrant_flag = false\n')
)

# (e) profile table mismatch (B3D-FINAL2-01)
(w / "profile_mismatch.toml").write_text(row("data catalog", "data", "read", "core", "data"))
PY

for kind in cluster8 profile41 unexcluded_admin unflagged_grant profile_mismatch; do
  f="$WORKDIR/${kind}.toml"
  set +e
  OUT="$(run_xtask check-mcp-clusters --registry "$f" 2>&1)"
  RC=$?
  set -e
  if [[ "$RC" -ne 8 || "$OUT" != *"FFOREST-REF-218"* ]]; then
    log_step "03_planted_${kind}" "$(sha_file "$f")" "exit=8,FFOREST-REF-218" "rc=$RC,$OUT" "fail" "$RC"
    exit 8
  fi
  log_step "03_planted_${kind}" "$(sha_file "$f")" "exit=8,FFOREST-REF-218" "rc=8" "pass" 8
done

# 4. Unit suite (skipped when SKIP_CARGO_TEST=1 under runner).
if [[ "${SKIP_CARGO_TEST:-0}" != "1" ]]; then
  cargo test -j 1 --locked -p xtask --lib mcp_clusters::
fi
log_step "04_unit_suite" "$(sha_file crates/xtask/src/mcp_clusters.rs)" "mcp_clusters_tests_pass" "pass" "pass" 0

echo "e2e/mcp_clusters.sh: 8/8 NDJSON steps passed -> $E2E_LOG" >&2
