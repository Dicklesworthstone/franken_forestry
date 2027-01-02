#!/usr/bin/env bash
# Real process interruption and competing-writer tests for BD-060/062.
# Uses disposable Shadow fixtures on the checkout's filesystem. The fixture
# evidence digest is not a production admission certificate. Process exits do
# not simulate device or kernel power loss; that remains the storage gate.
set -euo pipefail
if [[ $# -ne 0 ]]; then
  echo "usage: bash e2e/ledger.sh" >&2
  exit 2
fi
LEDGER_REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$LEDGER_REPO_ROOT"
LEDGER_LOG_DIR="${E2E_LOG_DIR:-target/e2e}"
mkdir -p "$LEDGER_LOG_DIR"
LEDGER_BUILD_LOG="$LEDGER_LOG_DIR/ledger-build.json"
set +e
cargo build --locked -p fforest-ledger --example ledger_probe --message-format=json >"$LEDGER_BUILD_LOG"
LEDGER_BUILD_EXIT=$?
set -e
python3 -I - "$LEDGER_REPO_ROOT" "$LEDGER_LOG_DIR" "$LEDGER_BUILD_LOG" "$LEDGER_BUILD_EXIT" <<'PY'
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile
import traceback

repo, log_dir, build_log = map(pathlib.Path, sys.argv[1:4])
build_exit = int(sys.argv[4])
fixture_evidence = hashlib.sha256(b"ledger process fixture; not a production gate").hexdigest()
zero = "00" * 32
executable = None
for line in build_log.read_text().splitlines():
    try:
        row = json.loads(line)
    except ValueError:
        continue
    if row.get("reason") == "compiler-artifact" and row.get("target", {}).get("name") == "ledger_probe" and row.get("executable"):
        executable = row["executable"]

with (log_dir / "ledger.ndjson").open("w") as evidence:
    def emit(step, **details):
        row = {"bead": "BD-060/062", "step": step, "verdict": "pass", **details}
        line = json.dumps(row, sort_keys=True, separators=(",", ":"))
        print(line, flush=True)
        evidence.write(line + "\n")
        evidence.flush()

    if build_exit or not executable:
        emit("build", verdict="fail", exit_code=build_exit)
        sys.exit(8)
    emit("build", exit_code=0)

    def decode(process, expected_exit=0, expected_code=None):
        assert process.returncode == expected_exit, (process.args, process.returncode, process.stderr, process.stdout)
        lines = process.stdout.splitlines()
        assert len(lines) == 1, lines
        row = json.loads(lines[0])
        assert row["exit"] == expected_exit and row["code"] == expected_code, row
        assert row["status"] == ("Ok" if expected_exit == 0 else "Refused"), row
        return row["data"]

    def run(operation, base, *args, expected_exit=0, expected_code=None):
        process = subprocess.run([executable, operation, str(base), *map(str, args)], capture_output=True, text=True, timeout=30)
        return decode(process, expected_exit, expected_code)

    def prefix(head):
        return [head["epoch"], head["seq"], head["digest"]]

    fixture_parent = repo / "target" / "ledger-e2e"
    fixture_parent.mkdir(parents=True, exist_ok=True)
    try:
        with tempfile.TemporaryDirectory(prefix="run-", dir=fixture_parent) as temporary:
            root = pathlib.Path(temporary)
            payload = root / "input.bin"
            payload.write_bytes(b"immutable fixture payload\n")

            readonly = root / "readonly"
            readonly.mkdir()
            assert run("head", readonly) is None
            assert run("records", readonly) == []
            run("init", readonly, zero, expected_exit=5, expected_code=245)
            run("append", readonly, zero, 1, 0, zero, payload, 1, expected_exit=5, expected_code=245)
            assert not list(readonly.iterdir())
            emit("unadmitted-read-only", code=245, exit_code=5)

            admitted = root / "admission"
            admitted.mkdir()
            admission = subprocess.run([executable, "init", str(admitted), fixture_evidence], capture_output=True, text=True, timeout=30)
            if admission.returncode == 5:
                decode(admission, 5, 245)
                emit("storage-admission", verdict="skip", reason="write cases require ext4 on Linux x86_64 or APFS on Apple silicon macOS", code=245, exit_code=5)
                sys.exit(5)
            head = decode(admission)
            assert int(head["epoch"]) == 1 and int(head["seq"]) == 0 and head["digest"] == zero
            model = "apfs-darwin-aarch64" if sys.platform == "darwin" else "ext4-linux-x86_64"
            emit("storage-admission", model=f"{model}-fixture", exit_code=0)

            boundaries = [
                ("cas-durable", 0), ("frame-appended", 0), ("segment-synced", 0),
                ("temporary-head-synced", 0), ("head-renamed", 2),
                ("head-directory-synced", 2), ("acknowledged", 2),
            ]
            for boundary, visible in boundaries:
                base = root / boundary
                base.mkdir()
                initial = run("init", base, fixture_evidence)
                killed = subprocess.run([executable, "append", str(base), fixture_evidence, *map(str, prefix(initial)), str(payload), "2", boundary], capture_output=True, text=True, timeout=30)
                assert killed.returncode == 86, (boundary, killed.returncode, killed.stderr)
                assert killed.stdout == "", killed.stdout
                observed = run("head", base)
                assert int(observed["seq"]) == visible, (boundary, observed)
                assert len(run("records", base)) == visible
                tails = [path.read_bytes() for path in (base / "ledger/1/segments").glob("*.seg")] if visible == 0 else []
                assert run("recover", base, fixture_evidence) == observed
                archived = list((base / "ledger/1/orphans").glob("*.tail"))
                for tail in tails:
                    assert any(path.read_bytes() == tail and path.stat().st_mode & 0o777 == 0o400 for path in archived), boundary
                receipt = run("append", base, fixture_evidence, *prefix(initial), payload, 2)
                assert receipt["replayed"] == (visible == 2), (boundary, receipt)
                assert int(receipt["head"]["seq"]) == 2
                retry = run("append", base, fixture_evidence, *prefix(initial), payload, 2)
                assert retry["replayed"] and retry["batch"] == receipt["batch"]
                assert len(run("records", base)) == 2
                emit("process-exit-" + boundary, exit_code=86, visible_before_recovery=visible, committed_after_retry=2, orphan_tails=len(archived), duplicate_records=0)

            # Also crash while extending an existing committed segment. Recovery
            # must keep its prefix and archive exactly the suffix, not the whole file.
            base = root / "existing-segment-tail"
            base.mkdir()
            initial = run("init", base, fixture_evidence)
            committed = run("append", base, fixture_evidence, *prefix(initial), payload, 1)["head"]
            segment = next((base / "ledger/1/segments").glob("*.seg"))
            saved_prefix = segment.read_bytes()
            killed = subprocess.run([executable, "append", str(base), fixture_evidence, *map(str, prefix(committed)), str(payload), "2", "frame-appended"], capture_output=True, text=True, timeout=30)
            assert killed.returncode == 86 and killed.stdout == ""
            with_tail = segment.read_bytes()
            assert with_tail.startswith(saved_prefix) and len(with_tail) > len(saved_prefix)
            tail = with_tail[len(saved_prefix):]
            assert run("head", base) == committed and len(run("records", base)) == 1
            assert run("recover", base, fixture_evidence) == committed
            assert segment.read_bytes() == saved_prefix
            archived = list((base / "ledger/1/orphans").glob("*.tail"))
            assert len(archived) == 1 and archived[0].read_bytes() == tail
            assert archived[0].stat().st_mode & 0o777 == 0o400
            receipt = run("append", base, fixture_evidence, *prefix(committed), payload, 2)
            assert not receipt["replayed"] and int(receipt["head"]["seq"]) == 3
            assert len(run("records", base)) == 3 and segment.read_bytes().startswith(saved_prefix)
            emit("existing-segment-tail-recovery", exit_code=86, visible_before_recovery=1, committed_after_retry=3, committed_prefix_unchanged=True, exact_tail_sha256=hashlib.sha256(tail).hexdigest())

            # Hold the actual stable lock inode in this process; both independent
            # writer processes must wait. Different payloads prevent accidental
            # classification of the losing writer as an immutable retry.
            import fcntl
            base = root / "competing-writers"
            base.mkdir()
            initial = run("init", base, fixture_evidence)
            second_payload = root / "other.bin"
            second_payload.write_bytes(b"different immutable fixture payload\n")
            lock_path = base / "ledger/1/writer.lock"
            inode = lock_path.stat().st_ino
            processes = []
            try:
                with lock_path.open("rb+") as lock:
                    fcntl.flock(lock, fcntl.LOCK_EX)
                    try:
                        for source in [payload, second_payload]:
                            processes.append(subprocess.Popen([executable, "append", str(base), fixture_evidence, *map(str, prefix(initial)), str(source), "1"], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True))
                        for process in processes:
                            try:
                                process.communicate(timeout=0.2)
                            except subprocess.TimeoutExpired:
                                pass
                            else:
                                raise AssertionError("writer completed while the stable inode was locked")
                    finally:
                        fcntl.flock(lock, fcntl.LOCK_UN)
                results = []
                for process in processes:
                    stdout, stderr = process.communicate(timeout=30)
                    results.append(subprocess.CompletedProcess(process.args, process.returncode, stdout, stderr))
            finally:
                for process in processes:
                    if process.poll() is None:
                        process.terminate()
                        try:
                            process.communicate(timeout=3)
                        except subprocess.TimeoutExpired:
                            process.kill()
                            process.communicate(timeout=3)
            assert sorted(result.returncode for result in results) == [0, 6]
            for result in results:
                decode(result, result.returncode, 238 if result.returncode == 6 else None)
            current = run("head", base)
            assert int(current["seq"]) == 1 and len(run("records", base)) == 1
            assert lock_path.stat().st_ino == inode
            emit("competing-writers", winner_count=1, fenced_count=1, code=238, committed_records=1, stable_lock_inode=True)

            old_segment = next((base / "ledger/1/segments").glob("*.seg"))
            original = old_segment.read_bytes()
            successor = run("takeover", base, fixture_evidence, *prefix(current))
            assert int(successor["epoch"]) == 2 and successor["seq"] == current["seq"] and successor["digest"] == current["digest"]
            run("append", base, fixture_evidence, *prefix(current), payload, 1, expected_exit=6, expected_code=238)
            receipt = run("append", base, fixture_evidence, *prefix(successor), payload, 1)
            assert int(receipt["head"]["seq"]) == 2 and int(receipt["head"]["epoch"]) == 2
            assert old_segment.read_bytes() == original
            assert len(list((base / "ledger/1/segments").glob("*.seg"))) == 2
            assert lock_path.stat().st_ino == inode
            emit("takeover-fences-old-writer", code=238, epoch=2, committed_records=2, old_segment_unchanged=True, stable_lock_inode=True)

            base = root / "committed-corruption"
            base.mkdir()
            initial = run("init", base, fixture_evidence)
            run("append", base, fixture_evidence, *prefix(initial), payload, 2)
            head_path = base / "ledger/1/head"
            committed_head = head_path.read_bytes()
            segment = next((base / "ledger/1/segments").glob("*.seg"))
            broken = bytearray(segment.read_bytes())
            broken[-1] ^= 1
            segment.write_bytes(broken)
            run("head", base, expected_exit=8, expected_code=218)
            run("records", base, expected_exit=8, expected_code=218)
            run("recover", base, fixture_evidence, expected_exit=8, expected_code=218)
            assert head_path.read_bytes() == committed_head and segment.read_bytes() == broken
            emit("committed-corruption-never-rewinds", code=218, exit_code=8, head_unchanged=True, segment_unchanged=True)

            base = root / "malformed-head"
            base.mkdir()
            run("init", base, fixture_evidence)
            head_path = base / "ledger/1/head"
            broken = bytearray(head_path.read_bytes()); broken[-1] ^= 1
            head_path.write_bytes(broken)
            run("init", base, fixture_evidence, expected_exit=8, expected_code=218)
            assert head_path.read_bytes() == broken
            emit("malformed-head-never-becomes-genesis", code=218, exit_code=8)
    except Exception as error:
        emit("failure", verdict="fail", detail=repr(error), exit_code=8)
        traceback.print_exc()
        sys.exit(8)
PY
