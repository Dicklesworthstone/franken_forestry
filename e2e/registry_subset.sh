#!/usr/bin/env bash
# BD-028 e2e: the §30.6 registry subset in both readers over the one fixture corpus.
# Run from the repository root: bash e2e/registry_subset.sh
#
# For each expect.tsv row it runs that row's named test in fforest-core (registry::tests::<test>) and in xtask
# (toml::tests::<test>). Each reader gets one cargo invocation with every row's name as an --exact filter, so a
# missing test shows up as not_run. The observed value is the test's own `OBSERVED <fixture> <result>` line.
# One JSON line per fixture and reader goes to stdout and ${E2E_LOG_DIR:-target/e2e}/registry_subset.ndjson,
# followed by one line per reader for the cargo exit status and one for the dependency graph (cargo metadata).
# Exit 0 when every step passes, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/registry_subset.ndjson"
CORPUS=crates/fforest-core/tests/fixtures/registry
# Under rch the tests compile and run on a remote worker that may not share this host's OS; the private target dir
# keeps those artifacts away from target/. Without rch the variable is ignored.
BUILD_DIR="$ROOT/target/e2e-build"
FAILED=0

filters() {
  while IFS=$'\t' read -r fixture test _; do
    case "$fixture" in ''|'#'*) continue ;; esac
    printf '%s::tests::%s\n' "$1" "$test"
  done < "$CORPUS/expect.tsv"
}

# report READER PREFIX OUTPUT_FILE CARGO_EXIT: one NDJSON line per expect.tsv row, then the cargo exit line.
report() {
  python3 -I - "$1" "$2" "$3" "$4" "$CORPUS" <<'PY'
import datetime, hashlib, json, os, re, sys
reader, prefix, out, code, corpus = sys.argv[1:6]
text = open(out, encoding="utf-8", errors="replace").read()
status = dict(re.findall(r"^test (\S+) \.\.\. (ok|FAILED|ignored)$", text, re.M))
observed = {}
for name, body in re.findall(r"^---- (\S+) stdout ----\n(.*?)(?=^---- |^successes:|^failures:|\Z)", text, re.M | re.S):
    m = re.search(r"^OBSERVED \S+ (.+)$", body, re.M)
    if m:
        observed[name] = m.group(1)
now = lambda: datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
failed = False
for line in open(os.path.join(corpus, "expect.tsv"), encoding="utf-8"):
    line = line.rstrip("\n")
    if not line or line.startswith("#"):
        continue
    fixture, test, expect = line.split("\t")
    name = f"{prefix}::tests::{test}"
    obs = observed.get(name)
    ok = status.get(name) == "ok" and obs == expect
    failed |= not ok
    sha = hashlib.sha256(open(os.path.join(corpus, fixture), "rb").read()).hexdigest()
    print(json.dumps({"ts": now(), "bead": "BD-028", "step": f"{reader}/{fixture}", "input_sha256": sha,
                      "expected": expect, "observed": obs if obs is not None else status.get(name, "not_run"),
                      "verdict": "pass" if ok else "fail", "exit_code": int(code)}))
lock = hashlib.sha256(open("Cargo.lock", "rb").read()).hexdigest()
print(json.dumps({"ts": now(), "bead": "BD-028", "step": f"{reader}/cargo_test", "input_sha256": lock,
                  "expected": 0, "observed": int(code), "verdict": "pass" if code == "0" else "fail",
                  "exit_code": int(code)}))
PY
}

run_reader() { # READER CRATE PREFIX
  local out="$LOG_DIR/registry_subset.$1.log" code
  local names=()
  while IFS= read -r n; do names+=("$n"); done < <(filters "$3")
  set +e
  CARGO_TARGET_DIR="$BUILD_DIR/main" RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
    cargo test -p "$2" --lib --locked -- --exact --show-output "${names[@]}" >"$out" 2>&1
  code=$?
  set -e
  local lines
  lines="$(report "$1" "$3" "$out" "$code")" || FAILED=1
  echo "$lines" | tee -a "$LOG"
  case "$lines" in ''|*'"verdict": "fail"'*) FAILED=1 ;; esac
  return 0
}

run_reader fforest-core fforest-core registry
run_reader xtask xtask toml

# Dependency graph: fforest-core depends on nothing; xtask on no fforest-* crate.
set +e
META="$(cargo metadata --format-version 1 --locked 2>"$LOG_DIR/registry_subset.metadata.err")"; MC=$?
set -e
DEPS="$(echo "$META" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
names = {p["id"]: p["name"] for p in d["packages"]}
deps = {names[n["id"]]: sorted(names[x] for x in n["dependencies"]) for n in d["resolve"]["nodes"]}
print(json.dumps({"fforest-core": deps["fforest-core"], "xtask_fforest": [x for x in deps["xtask"] if x.startswith("fforest-")]}))' 2>/dev/null || echo null)"
LINE="$(python3 -I -c '
import datetime, hashlib, json, sys
obs, code = json.loads(sys.argv[1]), int(sys.argv[2])
exp = {"fforest-core": [], "xtask_fforest": []}
print(json.dumps({"ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), "bead": "BD-028",
                  "step": "dependency_graph", "input_sha256": hashlib.sha256(open("Cargo.lock", "rb").read()).hexdigest(),
                  "expected": exp, "observed": obs, "verdict": "pass" if obs == exp and code == 0 else "fail",
                  "exit_code": code}))' "$DEPS" "$MC")"
echo "$LINE" | tee -a "$LOG"
case "$LINE" in *'"verdict": "fail"'*) FAILED=1 ;; esac

if [ "$FAILED" -ne 0 ]; then exit 8; fi
exit 0
