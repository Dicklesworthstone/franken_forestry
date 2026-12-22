"""Grade the ordered BD-021 fixture in one saved pair of console streams."""
import json
from pathlib import Path
import re
import shlex
import sys


# A passing refusal has a nonzero exit. None denotes a check performed in
# the test process. Keep this order independent of the fixture's emitter.
STEPS = (
    ("ci_local_host_exit_0_note_written", 0),
    ("canonical_xtask_is_path_independent", None),
    ("plain_dev_build_embeds_its_path", None),
    ("ci_build_host_exit_0_second_receipt", 0),
    ("receipts_agree_except_host_and_timings", 0),
    ("unregistered_host_refuses_240", 8),
    ("dirty_tree_refuses_240", 8),
    ("verify_receipt_passing_chain_0", 0),
    ("forged_xtask_digest_refuses_240", 8),
    ("verify_receipt_missing_note_240", 8),
    ("github_workflows_planted_fails_523", 8),
    ("planted_retired-crate-prefix", 8),
    ("planted_unreachable-pin", 8),
    ("planted_runtime-import-in-growth", 8),
    ("planted_env-var-in-growth-families", 8),
    ("planted_two-asupersync-ids-in-closure", 8),
    ("planted_feature-in-growth", 8),
    ("planted_run_exits_first_failing_steps_exit", 8),
    ("verify_receipt_failing_receipt_240", 8),
    ("repository_has_no_github_workflows", None),
)
MARKER = b"XTASK-CI-E2E "


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate JSON key")
    return obj


def records(lines):
    for line in lines:
        if MARKER in line:
            row = json.loads(line.split(MARKER, 1)[1], object_pairs_hook=unique)
            if not isinstance(row, dict):
                raise ValueError("step is not an object")
            yield row


def verify(rows):
    if len(rows) != len(STEPS):
        raise ValueError(f"received {len(rows)} of {len(STEPS)} steps")
    for i, (row, (name, code)) in enumerate(zip(rows, STEPS), 1):
        if row.get("step") != name or row.get("bead") != "BD-021":
            raise ValueError(f"expected {name} at step {i}")
        if row.get("verdict") != "pass":
            raise ValueError(f"{name} failed")
        if "exit_code" not in row or type(row["exit_code"]) is not type(code) or row["exit_code"] != code:
            raise ValueError(f"invalid exit for {name}")
        if not all(isinstance(row.get(k), str) and row[k] for k in ("ts", "expected", "observed")):
            raise ValueError(f"incomplete record for {name}")
        digest = row.get("input_sha256")
        if not isinstance(digest, str) or not re.fullmatch(r"[0-9a-f]{64}", digest):
            raise ValueError(f"invalid input digest for {name}")
    # The canonical and plain builds use the same bound binary. The refusal
    # checks share the unchanged note. All planted checks share one receipt.
    for group in (rows[1:3], rows[4:8], rows[10:19]):
        if len({row["input_sha256"] for row in group}) != 1:
            raise ValueError(f"different inputs within {group[0]['step']} group")


def check_remote(lines, base):
    # Require a terminal RCH result even if all step lines reached the client.
    receipts = [line for line in lines if line.startswith(b"[RCH] clean-overlay receipt:")]
    if len(receipts) != 1 or not receipts[0].startswith(f"[RCH] clean-overlay receipt: base={base} ".encode()):
        raise ValueError("missing or different source receipt")
    results = [json.loads(line, object_pairs_hook=unique) for line in lines
               if line.startswith(b"{") and b'"api_version"' in line]
    if len(results) != 1:
        raise ValueError("expected one RCH result")
    result = results[0]
    cmd = result.get("command")
    argv = shlex.split(cmd) if isinstance(cmd, str) else []
    if (argv[:2] != ["cargo", "test"] or argv[-5:] != ["--", "--ignored", "--exact", "xtask_ci_e2e", "--nocapture"]
            or ("--test", "ci_e2e") not in zip(argv, argv[1:]) or ("-p", "xtask") not in zip(argv, argv[1:])):
        raise ValueError("RCH ran a different command")
    ack = result.get("admission")
    if (result.get("location") != "remote" or result.get("outcome") != "completed"
            or type(result.get("remote_exit_code")) is not int or result["remote_exit_code"] != 0
            or not isinstance(ack, dict)
            or ack.get("terminal_acknowledged") is not True or ack.get("strict_remote") is not True
            or not ack.get("local_wrapper_id") or not ack.get("remote_build_id")
            or not result.get("worker_id") or result["worker_id"] != ack.get("worker_id")):
        raise ValueError("RCH did not confirm a successful remote command")
    print("RCH", ack["remote_build_id"], result["worker_id"], ack["local_wrapper_id"])


def main(rc, run, base):
    # RCH can put the complete program output on stderr. Only use this run.
    lines = [line for ext in ("stdout", "stderr")
             for line in (run / ("xtask_ci." + ext)).read_bytes().splitlines()]
    rows = []
    try:
        with (run.parent / "xtask_ci.ndjson").open("a", encoding="utf-8") as f:
            for row in records(lines):
                rows.append(row)
                line = json.dumps(dict(row, attempts=1), ensure_ascii=False)
                print(line)
                f.write(line + "\n")
        if rc:
            raise ValueError(f"command exited {rc}, inspect {run} before retrying")
        if base:
            check_remote(lines, base)
        verify(rows)
    except (ValueError, KeyError) as error:
        print(f"xtask ci e2e: FAIL ({len(rows)}/{len(STEPS)} steps received), {error}", file=sys.stderr)
        return 8
    print(f"xtask ci e2e: {len(rows)}/{len(STEPS)} steps pass, cargo exit 0, attempts 1: pass")
    return 0


if __name__ == "__main__":
    sys.exit(main(int(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]))
