#!/usr/bin/env bash
# BD-040 e2e: §11.4 / §29.7 refusal catalogue (`xtask check-refusals` + `fforest-core` `refusal_probe`).
# Run from the repository root: bash e2e/wp01_refusals.sh
# `check-refusals` passes on this tree and exits 8 on six planted ones, naming the code; then the probe builds 14
# refusals. Writes 21 NDJSON lines to ${E2E_LOG:-target/e2e/wp01_refusals.ndjson} and stdout.
# Exit 0 iff all 21 steps pass, 8 otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 5
LOG_PATH="${E2E_LOG:-target/e2e/wp01_refusals.ndjson}"
mkdir -p "$(dirname "$LOG_PATH")"
CHECKS="${LOG_PATH}.checks"
RAW_OUT="${LOG_PATH}.stdout"
RAW_ERR="${LOG_PATH}.stderr"
# Planted trees live under the gitignored .scratch/ and are named relative to the repository root: under rch,
# `cargo run` may execute on a worker, which receives the working tree but not target/.
PLANT_DIR=.scratch/e2e/wp01_refusals
: >"$CHECKS"

python3 -I - "$PLANT_DIR" <<'PY'
import pathlib, re, shutil, sys
out = pathlib.Path(sys.argv[1])
REG = "registries/refusals.toml"
FILES = [REG, "registries/verbs.toml", "crates/fforest-core/src/refusal/rows.rs",
         "crates/xtask/tests/fixtures/refusals/appendix_i.tsv"]
head, *rows = pathlib.Path(REG).read_text(encoding="utf-8").split("[[refusal]]\n")

def plant(name, code, pattern, new):
    """Copy the four files, then change one row; pattern None drops the row."""
    for f in FILES:
        (out / name / f).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(f, out / name / f)
    changed = []
    for r in rows:
        if r.startswith(f'code = "FFOREST-REF-{code}"\n'):
            if pattern is None:
                continue
            r, n = re.subn(pattern, lambda _: new, r, count=1, flags=re.M)
            assert n == 1, (code, pattern)
        changed.append(r)
    (out / name / REG).write_text(head + "".join("[[refusal]]\n" + r for r in changed), encoding="utf-8")

FIX = r"^fix_cmd = .*$"
plant("planted_missing_row", 238, None, None)
plant("planted_wrong_exit", 218, r"^exit = 8$", "exit = 3")
plant("planted_mutating_fix", 105, FIX, 'fix_cmd = "fforest landbase amend <id>"')
plant("planted_malformed_template", 105, FIX, 'fix_cmd = "fforest units cards --from <from"')
plant("planted_placeholder_without_flag", 221, FIX, 'fix_cmd = "fforest forecast register {question}"')
plant("planted_stale_generated", 218, r"^fix_hint = .*$", 'fix_hint = "Planted hint."')
PY

# check STEP TREE EXPECTED_EXIT FINDING ("-" for the clean tree; else "<code>: <Rule>", which must start a line)
check() {
  local attempt=0 rc
  # check-refusals exits only 0, 2, 5 or 8. Any other code is the build runner's, so retry it, at most 3 attempts.
  while :; do
    attempt=$((attempt + 1))
    set +e
    CARGO_PROFILE_DEV_DEBUG=line-tables-only RCH_ALLOW_FOREIGN_ARTIFACTS=1 \
      cargo run --locked --offline -q -j 2 -p xtask -- check-refusals --root "$2" >"$RAW_OUT" 2>"$RAW_ERR"
    rc=$?
    set -e
    case "$rc" in 0|2|5|8) break ;; esac
    [ "$attempt" -lt 3 ] || break
    sleep 30
  done
  python3 -I - "$1" "$2" "$3" "$4" "$rc" "$RAW_OUT" "$RAW_ERR" >>"$CHECKS" <<'PY'
import datetime, hashlib, json, pathlib, sys
step, tree, want, named, rc, out, err = sys.argv[1:8]
# Read both streams: under rch the program's stdout reaches this host on stderr.
lines = [l for f in (out, err) for l in open(f, encoding="utf-8", errors="replace").read().splitlines()]
shown = [l for l in lines if l.startswith("check-refusals: ok" if named == "-" else named + ":")]
print(json.dumps({
    "bead": "BD-040",
    "exit_code": int(rc),
    "expected": f"exit {want}" + ("" if named == "-" else f", {named}"),
    "input_sha256": hashlib.sha256((pathlib.Path(tree) / "registries/refusals.toml").read_bytes()).hexdigest(),
    "observed": shown[0] if shown else "\n".join(lines)[-400:],
    "step": step,
    "ts": datetime.datetime.now(datetime.timezone.utc).isoformat().replace("+00:00", "Z"),
    "verdict": "pass" if shown and rc == want else "fail",
}, ensure_ascii=False))
PY
}

check check_refusals_tree . 0 -
check planted_missing_row "$PLANT_DIR/planted_missing_row" 8 "FFOREST-REF-238: Appendix"
check planted_wrong_exit "$PLANT_DIR/planted_wrong_exit" 8 "FFOREST-REF-218: Appendix"
check planted_mutating_fix "$PLANT_DIR/planted_mutating_fix" 8 "FFOREST-REF-105: Template"
check planted_malformed_template "$PLANT_DIR/planted_malformed_template" 8 "FFOREST-REF-105: Template"
check planted_placeholder_without_flag "$PLANT_DIR/planted_placeholder_without_flag" 8 "FFOREST-REF-221: Template"
check planted_stale_generated "$PLANT_DIR/planted_stale_generated" 8 "FFOREST-REF-218: Generated"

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

python3 -I - "$CHECKS" "$rc" "$LOG_PATH" "$RAW_OUT" "$RAW_ERR" <<'PY'
import datetime, json, sys
checks, rc, log_path, out_path, err_path = sys.argv[1], int(sys.argv[2]), *sys.argv[3:6]
ts = datetime.datetime.now(datetime.timezone.utc).isoformat().replace("+00:00", "Z")
records = [json.loads(l) for l in open(checks, encoding="utf-8")]
for path in (out_path, err_path):
    for l in open(path, encoding="utf-8", errors="replace"):
        if '"bead":"BD-040"' in l:
            rec = json.loads(l[l.index("{"):])
            rec.setdefault("ts", ts)
            records.append(rec)
with open(log_path, "w", encoding="utf-8") as f:
    for rec in records:
        s = json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        print(s)
        f.write(s + "\n")
want = 21
passed = sum(r["verdict"] == "pass" for r in records)
ok = rc == 0 and passed == len(records) == want == len({r["step"] for r in records})
print(f"wp01_refusals e2e: {passed}/{len(records)} steps pass (want {want}), probe exit {rc}: {'pass' if ok else 'FAIL'}",
      file=sys.stderr)
sys.exit(0 if ok else 8)
PY
