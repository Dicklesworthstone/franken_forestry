#!/usr/bin/env bash
# BD-061: exercise the real CAS backend through its direct-library probe.
# Usage: bash e2e/cas.sh
# stdout and E2E_LOG_DIR/cas.ndjson contain the same evidence (default target/e2e).
# Exit 0 = all pass; 8 = failed verification; 2 = invalid harness usage.
set -euo pipefail
if [[ $# -ne 0 ]]; then
  echo "usage: bash e2e/cas.sh" >&2
  exit 2
fi
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LOG_DIR"
BUILD_LOG="$LOG_DIR/cas-build.json"
set +e
cargo build --locked -p fforest-ledger --example cas_probe --message-format=json >"$BUILD_LOG"
BUILD_EXIT=$?
set -e
python3 -I - "$ROOT" "$LOG_DIR" "$BUILD_LOG" "$BUILD_EXIT" <<'PY'
import datetime
import hashlib
import json
import pathlib
import runpy
import struct
import subprocess
import sys
import tempfile

repo, log_dir, build_log = map(pathlib.Path, sys.argv[1:4])
build_exit = int(sys.argv[4])
log_path = log_dir / "cas.ndjson"
failed = False

with log_path.open("w", encoding="utf-8") as log:
    def emit(step, input_sha, expected, observed, exit_code, probe=None):
        global failed
        ok = expected == observed
        failed |= not ok
        row = dict(probe or {})
        row.update({
            "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="microseconds").replace("+00:00", "Z"),
            "bead": "BD-061", "step": step, "input_sha256": input_sha,
            "expected": expected, "observed": observed,
            "verdict": "pass" if ok else "fail", "exit_code": exit_code,
        })
        line = json.dumps(row, sort_keys=True, separators=(",", ":"))
        print(line, flush=True)
        log.write(line + "\n")
        log.flush()

    executable = None
    for line in build_log.read_text(encoding="utf-8").splitlines():
        try:
            item = json.loads(line)
        except ValueError:
            continue
        if item.get("reason") == "compiler-artifact" and item.get("target", {}).get("name") == "cas_probe" and item.get("executable"):
            executable = item["executable"]
    build_ok = build_exit == 0 and executable is not None
    emit("build", hashlib.sha256((repo / "Cargo.lock").read_bytes()).hexdigest(), True, build_ok, build_exit)
    if not build_ok:
        sys.exit(8)

    def sha_file(path):
        digest = hashlib.sha256()
        with path.open("rb") as source:
            for part in iter(lambda: source.read(1024 * 1024), b""):
                digest.update(part)
        return digest.hexdigest()

    def zero_sha(size):
        digest = hashlib.sha256()
        block = bytes(1024 * 1024)
        while size:
            count = min(size, len(block))
            digest.update(block[:count])
            size -= count
        return digest.hexdigest()

    def probe(step, args, input_sha, root, refused=False, output=None, payload_sha=None):
        process = subprocess.run([executable, *map(str, args)], capture_output=True, text=True)
        if process.stderr:
            print(process.stderr, file=sys.stderr, end="")
        try:
            lines = process.stdout.splitlines()
            result = json.loads(lines[0]) if len(lines) == 1 else {"invalid_stdout": process.stdout}
        except (ValueError, IndexError):
            result = {"invalid_stdout": process.stdout}
        expected = {"op": "put" if args[0] == "put-zero" else args[0], "root": root,
                    "status": "Refused" if refused else "Ok",
                    "code": 218 if refused else None, "exit": 8 if refused else 0}
        observed = dict(result)
        expected["process_exit"] = expected["exit"]
        observed["process_exit"] = process.returncode
        if output is not None:
            expected["output_sha256"] = payload_sha
            observed["output_sha256"] = sha_file(output) if output.is_file() else None
        emit(step, input_sha, expected, observed, process.returncode, result)
        return result

    golden = [
        (0, "299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d"),
        (1, "a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b"),
        (4194304, "b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097"),
        (4194305, "0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b"),
        (104857600, "d37aa69ac31ed3512003c7b9a385e43f2303095020ef2d96aca246e5928c9e7f"),
    ]
    with tempfile.TemporaryDirectory(prefix="cas-", dir=log_dir) as temporary:
        work = pathlib.Path(temporary)
        store = work / "store"
        output = work / "payload"
        for size, root in golden:
            input_sha = zero_sha(size)
            probe(f"golden/{size}/put", ["put-zero", store, size], input_sha, root)
            probe(f"golden/{size}/verify", ["verify", store, root, size], input_sha, root)
            probe(f"golden/{size}/get", ["get", store, root, output, size], input_sha, root, output=output, payload_sha=input_sha)
            output.unlink(missing_ok=True)

        def object_path(root):
            return store / "cas" / root[:2] / root

        sentinel = b"do not replace on an unverified read"
        sentinel_sha = hashlib.sha256(sentinel).hexdigest()
        one_root = golden[1][1]
        one_body = object_path(one_root).read_bytes()
        leaf = one_body[9:41].hex()
        leaf_path = object_path(leaf)
        original_leaf = leaf_path.read_bytes()
        leaf_path.write_bytes(bytes([original_leaf[0] ^ 1]))
        output.write_bytes(sentinel)
        probe("corrupt/leaf/get", ["get", store, one_root, output, 1], hashlib.sha256(leaf_path.read_bytes()).hexdigest(),
              one_root, refused=True, output=output, payload_sha=sentinel_sha)
        probe("corrupt/leaf/verify", ["verify", store, one_root, 1], hashlib.sha256(leaf_path.read_bytes()).hexdigest(), one_root, refused=True)
        leaf_path.write_bytes(original_leaf)  # explicit fixture reset, never a store repair

        large_root = golden[-1][1]
        root_body = object_path(large_root).read_bytes()
        child = root_body[9:41].hex()
        child_path = object_path(child)
        original_node = child_path.read_bytes()
        damaged = bytearray(original_node)
        damaged[-1] ^= 1
        child_path.write_bytes(damaged)
        output.write_bytes(sentinel)
        probe("corrupt/node/get", ["get", store, large_root, output, golden[-1][0]],
              hashlib.sha256(damaged).hexdigest(), large_root, refused=True, output=output, payload_sha=sentinel_sha)
        child_path.write_bytes(original_node)

        # Correct hash, invalid structure: the level-3 root directly cites
        # level-1 nodes. Hashing uses the plan's independent Python reference.
        reference = runpy.run_path(str(repo / "planning/repro/r4_p2_checks.py"), run_name="cas_reference")
        malformed = struct.pack("<BQ", 3, 4194304 * 256 + 1) + bytes.fromhex(child) * 2
        malformed_root = reference["derive"]("FMT-CAS-1/node", malformed).hex()
        malformed_path = object_path(malformed_root)
        malformed_path.parent.mkdir(parents=True, exist_ok=True)
        malformed_path.write_bytes(malformed)
        output.write_bytes(sentinel)
        probe("corrupt/level/get", ["get", store, malformed_root, output, 2**64 - 1],
              hashlib.sha256(malformed).hexdigest(), malformed_root, refused=True, output=output, payload_sha=sentinel_sha)
        probe("corrupt/level/verify", ["verify", store, malformed_root, 2**64 - 1],
              hashlib.sha256(malformed).hexdigest(), malformed_root, refused=True)

sys.exit(8 if failed else 0)
PY
