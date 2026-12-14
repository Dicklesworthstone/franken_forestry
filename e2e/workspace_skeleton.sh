#!/usr/bin/env bash
# BD-001 e2e: the main and ingest workspace skeletons (§31.4, §30.5; B3D-WP-00-28/-29, B3D-WP-00F-g).
# Run from the repository root: bash e2e/workspace_skeleton.sh
# Each step prints one JSON line and appends it to ${E2E_LOG_DIR:-target/e2e}/workspace_skeleton.ndjson.
# Exit 0 when every step passes, 8 (spine §S10 verification failure) otherwise.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
LOG="$LOG_DIR/workspace_skeleton.ndjson"
FAILED=0
MAIN_NAMES='["fforest-claim","fforest-cli","fforest-core","fforest-growth","fforest-gym","fforest-landbase","fforest-ledger","fforest-market","fforest-runtime","fforest-verify","xtask"]'
INGEST_NAMES='["fforest-geo","fforest-ingest"]'

sha() { python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"; }

# log STEP INPUT_FILE EXPECTED_JSON OBSERVED_JSON EXIT_CODE
log() {
  local line
  line="$(python3 -I -c '
import json, sys, datetime
step, sha, exp, obs, code = sys.argv[1:6]
exp, obs = json.loads(exp), json.loads(obs)
ok = exp == obs and code == "0"
print(json.dumps({"ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                  "bead": "BD-001", "step": step, "input_sha256": sha, "expected": exp, "observed": obs,
                  "verdict": "pass" if ok else "fail", "exit_code": int(code)}))
' "$1" "$(sha "$2")" "$3" "$4" "$5")"
  echo "$line" | tee -a "$LOG"
  case "$line" in *'"verdict": "fail"'*) FAILED=1 ;; esac
}

metadata() { (cd "$1" && cargo metadata --no-deps --format-version 1 2>/dev/null); }
count_members() { python3 -I -c 'import json,sys; print(len(json.load(sys.stdin)["workspace_members"]))'; }
member_names() { python3 -I -c 'import json,sys; print(json.dumps(sorted(p["name"] for p in json.load(sys.stdin)["packages"])))'; }

# 1-3: member counts and names
set +e
M_MAIN="$(metadata .)"; C1=$?
M_ING="$(metadata ingest)"; C2=$?
set -e
log members_main Cargo.toml 11 "$(echo "$M_MAIN" | count_members 2>/dev/null || echo null)" "$C1"
log members_ingest ingest/Cargo.toml 2 "$(echo "$M_ING" | count_members 2>/dev/null || echo null)" "$C2"
log member_names_main Cargo.toml "$MAIN_NAMES" "$(echo "$M_MAIN" | member_names 2>/dev/null || echo null)" "$C1"

# 4: toolchain channel in both workspaces
channel() { python3 -I -c '
import sys
for l in open(sys.argv[1], encoding="utf-8"):
    if l.strip().startswith("channel"): print(l.split("=", 1)[1].strip()); break
else: print("null")' "$1"; }
log toolchain_main rust-toolchain.toml '"nightly-2026-08-31"' "$(channel rust-toolchain.toml)" 0
log toolchain_ingest ingest/rust-toolchain.toml '"nightly-2026-08-31"' "$(channel ingest/rust-toolchain.toml)" 0

# 5: root exclude list
log exclude_list Cargo.toml '["ingest","worker-fsim","mcp","experimental"]' "$(python3 -I -c '
import json, sys
for l in open("Cargo.toml", encoding="utf-8"):
    if l.strip().startswith("exclude"): print(json.dumps(l.split("=", 1)[1].strip().strip("[]").replace(chr(34), "").replace(" ", "").split(","))); break
else: print("null")')" 0

# 6: locked builds, into a private target dir that nothing executes from. Under rch the compile runs on a remote
# worker that may not share this host's OS; RCH_ALLOW_FOREIGN_ARTIFACTS lets those artifacts land in that private
# dir. The check is still the build's own exit status. Without rch the variable is ignored: an ordinary native build.
BUILD_DIR="$ROOT/target/e2e-build"
MAIN_TARGET="${CARGO_TARGET_DIR:-$BUILD_DIR/main}"
INGEST_TARGET="${FF_INGEST_TARGET_DIR:-$BUILD_DIR/ingest}"
set +e
CARGO_TARGET_DIR="$MAIN_TARGET" RCH_ALLOW_FOREIGN_ARTIFACTS=1 cargo build -j 2 --workspace --locked >"$LOG_DIR/build_main.log" 2>&1; B1=$?
(cd ingest && CARGO_TARGET_DIR="$INGEST_TARGET" RCH_ALLOW_FOREIGN_ARTIFACTS=1 cargo build -j 2 --workspace --locked) >"$LOG_DIR/build_ingest.log" 2>&1; B2=$?
set -e
log build_main Cargo.lock 0 "$B1" "$B1"
log build_ingest ingest/Cargo.lock 0 "$B2" "$B2"

# 7: every external or cross-workspace dependency must be admitted by franken-stack.lock (matching xtask/tests/skeleton.rs)
UNADMITTED="$(python3 -I - "$ROOT" <<'PY'
import json, os, subprocess, sys, tomllib
root = sys.argv[1]
lock = tomllib.loads(open(os.path.join(root, "franken-stack.lock"), encoding="utf-8").read())
rows = lock.get("foundation", [])
S0_K0 = {"fforest-core", "fforest-claim", "fforest-landbase"}

def pat_match(pat, dep):
    return dep.startswith(pat[:-1]) if pat.endswith("*") else dep == pat

def admitted_ext(closure, member, dep):
    name, req = dep.get("name"), dep.get("req")
    if dep.get("uses_default_features") is not False:
        return False
    feats = dep.get("features") or []
    for r in rows:
        if r.get("posture") != "Consume" or r.get("closure") != closure:
            continue
        if not any(pat_match(p, name) for p in r.get("crates", [])):
            continue
        if not any(c == member or c.startswith(member + "::") for c in r.get("confined_to", [])):
            continue
        pin = r.get("pin", {})
        if pin.get("kind") != "CratesIo" or pin.get("exact") != req:
            continue
        allowed_feats = set(r.get("features", []))
        if all(f in allowed_feats for f in feats):
            return True
    return False

viols = []
for ws, closure, sealed in ((".", "Main", False), ("ingest", "Ingest", True)):
    out = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline", "--locked"],
        cwd=os.path.join(root, ws),
    )
    meta = json.loads(out)
    member_dirs = {os.path.realpath(os.path.dirname(p["manifest_path"])) for p in meta["packages"]}
    for p in meta["packages"]:
        pname = p["name"]
        for d in p.get("dependencies", []):
            if d.get("source") is not None:
                if not admitted_ext(closure, pname, d):
                    viols.append(f"{ws}/{pname}: unadmitted external dep {d.get('name')} {d.get('req')}")
            else:
                dpath = os.path.realpath(d["path"])
                dname = d["name"]
                main_dir = os.path.realpath(os.path.join(root, "crates", dname))
                ok_cross = sealed and dname in S0_K0 and dpath == main_dir
                if dpath not in member_dirs and not ok_cross:
                    viols.append(f"{ws}/{pname}: disallowed path dep {dname} -> {dpath}")
print(json.dumps(viols))
PY
)"
log no_deps Cargo.lock '[]' "$UNADMITTED" 0

# 8-10: manifest values, toolchain components, placeholders (one checker; prints the list of violations)
VIOL="$(python3 -I - "$ROOT" <<'PY'
import json, os, sys
root = sys.argv[1]
MAIN = ["xtask", "fforest-core", "fforest-claim", "fforest-ledger", "fforest-runtime", "fforest-landbase",
        "fforest-growth", "fforest-market", "fforest-gym", "fforest-verify", "fforest-cli"]
ING = ["fforest-geo", "fforest-ingest"]
FORBID = "#![forbid(unsafe_code)]\n"
v = {"manifest_values": [], "toolchain_components": [], "placeholders": []}
def lines(p): return [l.strip() for l in open(os.path.join(root, p), encoding="utf-8")]
for ws in (".", "ingest"):
    m = lines(os.path.join(ws, "Cargo.toml"))
    for want in ['resolver = "3"', "[workspace.package]", 'edition = "2024"', 'version = "0.0.0"', "publish = false"]:
        if want not in m: v["manifest_values"].append(f"{ws}: missing {want}")
    t = lines(os.path.join(ws, "rust-toolchain.toml"))
    for want in ['components = ["rustfmt", "clippy"]', 'profile = "minimal"']:
        if want not in t: v["toolchain_components"].append(f"{ws}: missing {want}")
members = [(os.path.join("crates", n), n) for n in MAIN] + [(os.path.join("ingest", "crates", n), n) for n in ING]
for d, n in members:
    m = lines(os.path.join(d, "Cargo.toml"))
    for want in ["edition.workspace = true", "version.workspace = true", "publish.workspace = true"]:
        if want not in m: v["manifest_values"].append(f"{n}: does not inherit {want}")
    for l in m:
        if l.startswith("license"): v["manifest_values"].append(f"{n}: has {l}")
        if l.startswith("[[bin]]") and n not in ("xtask", "fforest-cli", "fforest-gym", "fforest-ingest"):
            v["placeholders"].append(f"{n}: declares unallowlisted [[bin]]")
    # BD-001 left exact placeholders; content beads replace the bodies, so the lasting check is that each crate
    # root exists and starts with the forbid line.
    src = os.listdir(os.path.join(root, d, "src"))
    want_file = "main.rs" if n == "xtask" else "lib.rs"
    if want_file not in src: v["placeholders"].append(f"{n}: src/ lacks {want_file}")
    for f in ("main.rs", "lib.rs"):
        if f in src and not open(os.path.join(root, d, "src", f), encoding="utf-8").read().startswith(FORBID):
            v["placeholders"].append(f"{n}: {f} does not start with the forbid line")
    if n == "fforest-gym":
        sealer_src = os.path.join(root, d, "src", "bin", "fforest-sealer.rs")
        if not os.path.isfile(sealer_src) or not open(sealer_src, encoding="utf-8").read().startswith(FORBID):
            v["placeholders"].append("fforest-gym: src/bin/fforest-sealer.rs missing or lacks forbid line")
print(json.dumps(v))
PY
)"
pick() { echo "$VIOL" | python3 -I -c 'import json,sys; print(json.dumps(json.load(sys.stdin)[sys.argv[1]]))' "$1"; }
log manifest_values Cargo.toml '[]' "$(pick manifest_values)" 0
log toolchain_components rust-toolchain.toml '[]' "$(pick toolchain_components)" 0
BINS="$(echo "$M_MAIN" | python3 -I -c '
import json, sys
d = json.load(sys.stdin)
print(json.dumps(sorted(p["name"] + "/" + t["name"] for p in d["packages"] for t in p["targets"] if "bin" in t["kind"])))' 2>/dev/null || echo null)"
INGEST_BINS="$(echo "$M_ING" | python3 -I -c '
import json, os, sys
d = json.load(sys.stdin)
print(json.dumps(sorted([p["name"], t["name"], os.path.relpath(t["src_path"], os.path.dirname(p["manifest_path"]))]
                        for p in d["packages"] for t in p["targets"] if "bin" in t["kind"])))' 2>/dev/null || echo null)"
log placeholders crates/xtask/src/main.rs '{"violations":[],"bins":["fforest-cli/fforest","fforest-gym/fforest-sealer","xtask/xtask"],"ingest_bins":[["fforest-ingest","fforest-ingest","src/main.rs"]]}' \
  "{\"violations\":$(pick placeholders),\"bins\":$BINS,\"ingest_bins\":$INGEST_BINS}" 0

if [ "$FAILED" -ne 0 ]; then exit 8; fi
exit 0
