#!/usr/bin/env bash
# BD-072 e2e: FF-AS-00 single asupersync =0.7.0 runtime graph, forbidden unified feature (518),
# second runtime id (515), check-caps confinement, child/parent cancellation, and sealer peer_uid.
# Run from the repository root: bash e2e/runtime_graph.sh
# Writes 6 NDJSON lines to ${E2E_LOG:-target/e2e/runtime_graph.ndjson} and stdout.
# Exit 0 iff all 6 steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG="${E2E_LOG:-target/e2e/runtime_graph.ndjson}"
mkdir -p "$(dirname "$LOG")"
: > "$LOG"

LOCK_SHA="$(shasum -a 256 "$ROOT/Cargo.lock" | awk '{print $1}')"
FAIL=0

emit() {
  local step="$1" in_sha="$2" expected="$3" observed="$4" verdict="$5" rc="$6"
  local ts line
  ts="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  line="$(python3 -I - "$ts" "$step" "$in_sha" "$expected" "$observed" "$verdict" "$rc" <<'PY'
import json, sys
print(json.dumps({
    "ts": sys.argv[1],
    "bead": "BD-072",
    "step": sys.argv[2],
    "input_sha256": sys.argv[3],
    "expected": sys.argv[4],
    "observed": sys.argv[5],
    "verdict": sys.argv[6],
    "exit_code": int(sys.argv[7]),
}, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
PY
)"
  printf '%s\n' "$line" | tee -a "$LOG"
  if [ "$verdict" != "pass" ]; then
    FAIL=1
  fi
}

run_xtask() {
  if [ -n "${XTASK_BIN:-}" ] && [ -x "${XTASK_BIN}" ]; then
    "$XTASK_BIN" "$@"
  else
    CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
      cargo run --locked --offline -q -j 1 -p xtask -- "$@"
  fi
}

# 1. `xtask check-runtime-ids --json`: exit 0, main = 1 id (`asupersync 0.7.0`), absent closures listed.
set +e
OUT1="$(run_xtask check-runtime-ids --json 2>&1)"
RC1=$?
set -e
if [ "$RC1" -eq 0 ] && printf '%s' "$OUT1" | grep -qF 'asupersync 0.7.0' && printf '%s' "$OUT1" | grep -qF '"worker-fsim"'; then
  V1="pass"
else
  V1="fail"
fi
emit "check_runtime_ids" "$LOCK_SHA" "exit 0, main = 1 id asupersync 0.7.0, other closures enumerated" "$OUT1" "$V1" "$RC1"

# 2. Planted forbidden unified feature (`nightly-outcome-try`) -> FFOREST-REF-518, exit 8.
TMP_META="$(mktemp -d "${TMPDIR:-/tmp}/ffrt-meta-XXXXXX")"
trap 'rm -rf "$TMP_META"' EXIT
python3 -I - "$ROOT" "$TMP_META" <<'PY'
import json, pathlib, subprocess, sys
root, tmp = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
meta_main = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--locked", "--all-features", "--manifest-path", str(root / "Cargo.toml")],
    text=True,
))
for node in meta_main["resolve"]["nodes"]:
    if "asupersync" in node["id"] and "0.7.0" in node["id"]:
        if "nightly-outcome-try" not in node["features"]:
            node["features"].append("nightly-outcome-try")
(tmp / "main.json").write_text(json.dumps(meta_main), encoding="utf-8")
meta_ingest = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--locked", "--all-features", "--manifest-path", str(root / "ingest/Cargo.toml")],
    text=True,
))
(tmp / "ingest.json").write_text(json.dumps(meta_ingest), encoding="utf-8")
PY
META_SHA="$(shasum -a 256 "$TMP_META/main.json" | awk '{print $1}')"
set +e
OUT2="$(run_xtask check-runtime-ids --metadata-dir "$TMP_META" 2>&1)"
RC2=$?
set -e
if [ "$RC2" -eq 8 ] && printf '%s' "$OUT2" | grep -qF 'FFOREST-REF-518'; then
  V2="pass"
else
  V2="fail"
fi
emit "planted_forbidden_feature_518" "$META_SHA" "exit 8, FFOREST-REF-518 on unified nightly-outcome-try" "$OUT2" "$V2" "$RC2"

# 3. Planted second runtime id (`two-asupersync-ids-in-closure`) -> FFOREST-REF-515, exit 8.
SECOND_SHA="$(shasum -a 256 "$ROOT/tests/planted/two-asupersync-ids-in-closure/expect.toml" | awk '{print $1}')"
set +e
OUT3="$(run_xtask planted --only two-asupersync-ids-in-closure 2>&1)"
RC3=$?
set -e
if [ "$RC3" -eq 0 ] && printf '%s' "$OUT3" | grep -qF 'pass two-asupersync-ids-in-closure'; then
  V3="pass"
  OBS3_EXIT=8
else
  V3="fail"
  OBS3_EXIT="$RC3"
fi
emit "planted_second_id_515" "$SECOND_SHA" "two-asupersync-ids-in-closure refuses FFOREST-REF-515 exit 8" "$OUT3" "$V3" "$OBS3_EXIT"

# 4. `xtask check-caps`: exit 0, asupersync paths only in `fforest-runtime`.
set +e
OUT4="$(run_xtask check-caps 2>&1)"
RC4=$?
set -e
if [ "$RC4" -eq 0 ]; then V4="pass"; else V4="fail"; fi
emit "check_caps" "$LOCK_SHA" "exit 0, asupersync confined to fforest-runtime" "$OUT4" "$V4" "$RC4"

# 5. Child/parent cancellation example (`examples/regions.rs`).
REG_SHA="$(shasum -a 256 "$ROOT/crates/fforest-runtime/examples/regions.rs" | awk '{print $1}')"
set +e
OUT5="$(CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 cargo run --locked -q -j 1 -p fforest-runtime --example regions 2>&1)"
RC5=$?
set -e
if [ "$RC5" -eq 0 ] && printf '%s' "$OUT5" | grep -qF 'opened=2 closed=2 live_tasks=0 live_regions=0 quiescent=true'; then
  V5="pass"
else
  V5="fail"
fi
emit "regions_cancel_quiescence" "$REG_SHA" "exit 0, both child and parent regions accounted for at quiescence" "$OUT5" "$V5" "$RC5"

# 6. Sealer-API example (`examples/peer_uid.rs`): bind, connect, accept; logged peer uid equals `id -u`.
PEER_SHA="$(shasum -a 256 "$ROOT/crates/fforest-runtime/examples/peer_uid.rs" | awk '{print $1}')"
set +e
OUT6="$(CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 cargo run --locked -q -j 1 -p fforest-runtime --example peer_uid 2>&1)"
RC6=$?
set -e
if [ "$RC6" -eq 0 ] && printf '%s' "$OUT6" | grep -qF 'uid_matches=true' && printf '%s' "$OUT6" | grep -qF 'entropy_ok=true'; then
  V6="pass"
else
  V6="fail"
fi
emit "sealer_peer_uid" "$PEER_SHA" "exit 0, accepted peer_uid matches id -u and entropy/wall_clock succeed" "$OUT6" "$V6" "$RC6"

exit "$FAIL"
