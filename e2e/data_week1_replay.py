"""Run offline Week-1 regressions with RCH, or check a completed run's combined log.

python3 -I e2e/data_week1_replay.py
python3 -I e2e/data_week1_replay.py --check-log LOG

Log verification checks libtest and the disk transitions. Keep the independent RCH exit
status as well. No operator identities, live downloads or gate records are involved.
"""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

SUITE = "mirror::subexit::tests::"
TEST = SUITE + "replay_week1_record_on_disk"
CASES = [
    ("invalid_first", 218),
    ("clean", 0),
    ("unlisted", 218),
    ("pending_with_snapshot", 218),
    ("missing", 267),
    ("restart_reversed", 0),
]


def check(log):
    counts = re.findall(r"^running (\d+) tests?$", log, re.M)
    passed = re.findall(r"^test result: ok\. (\d+) passed; 0 failed; 0 ignored;", log, re.M)
    if (len(counts) != 1 or counts != passed or int(counts[0]) == 0
            or log.count("test " + TEST + " ...") != 1 or "FAILED" in log):
        raise ValueError("expected a complete passing suite with exactly one disk replay")
    rows = []
    for line in log.splitlines():
        start = line.find('{"case":')
        if start != -1:
            rows.append(json.loads(line[start:]))
    if len(rows) != len(CASES):
        raise ValueError(f"expected {len(CASES)} disk transitions, received {len(rows)}")
    previous = "absent"
    for (name, code), row in zip(CASES, rows):
        after = previous
        if name == "clean":
            after = row["after"]
            if not re.fullmatch("[0-9a-f]{64}", after):
                raise ValueError("missing SHA-256 of clean record")
        if row != dict(case=name, expected=code, observed=code,
                       before=previous, after=after, verdict="pass"):
            raise ValueError(f"unexpected refusal or record transition at {name}")
        previous = after
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check-log", type=Path)
    args = parser.parse_args()
    if args.check_log:
        log = args.check_log.read_text()
    else:
        command = [
            "rch", "exec", "--require-remote", "--", "cargo", "test", "-j", "2",
            "--locked", "--manifest-path", "ingest/Cargo.toml", "-p", "fforest-ingest",
            "--lib", SUITE, "--", "--nocapture", "--test-threads=1",
        ]
        result = subprocess.run(command, cwd=Path(__file__).resolve().parents[1],
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if result.returncode:
            sys.stderr.write(result.stdout)
            return result.returncode
        log = result.stdout
    for row in check(log):
        print(json.dumps(row, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    sys.exit(main())
