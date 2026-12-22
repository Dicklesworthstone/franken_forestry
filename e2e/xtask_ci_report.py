"""Grade a single BD-021 or BD-029 fixture from its own two console streams."""
from datetime import datetime
import hashlib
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

WP00_STEPS = (
    ("five_gate_exports_verify", 0),
    ("gate_closure_m0_five_closed", 0),
    ("xtask_ci_clean_exit_0", 0),
    ("ci_steps_include_check_artifacts_and_cargo_tests", 0),
    ("schedule_runs", 0),
    ("pre_receive_no_receipt_refused_240", 1),
    ("pre_receive_dirty_receipt_refused_240", 1),
    ("pre_receive_wrong_tree_refused_240", 1),
    ("pre_receive_unregistered_host_refused_240", 1),
    ("pre_receive_passing_receipt_lands", 0),
    ("close_reasons_pass_over_wp00", 0),
    ("close_reason_uppercase_hex_fails_8", 8),
    ("close_reason_wrong_bead_gate_refuses_240", 8),
    ("no_github_workflows", 0),
)
WP00_MARKER = b"WP00-EXIT-E2E "
GATES = ("GATE-SCOPE-01", "GATE-LAYER-01", "GATE-CONTRACT-01", "GATE-REG-01", "GATE-SUB-02")
HOOK_REFUSALS = (
    "has no FMT-CIRECEIPT-1 receipt under",
    "malformed receipt note",
    "receipt 1 binds tree " + "0" * 40,
    "host ghost-unregistered-host exit 0: not registered",
)
FIXTURES = {
    "xtask_ci": (MARKER, "BD-021", STEPS, "ci_e2e"),
    "wp00_exit": (WP00_MARKER, "BD-029", WP00_STEPS, "wp00_exit_e2e"),
}


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate JSON key")
    return obj


def records(lines, marker=MARKER):
    for line in lines:
        if marker in line:
            row = json.loads(line.split(marker, 1)[1], object_pairs_hook=unique)
            if not isinstance(row, dict):
                raise ValueError("step is not an object")
            yield row
        elif MARKER in line or WP00_MARKER in line:
            raise ValueError("mixed fixture logs")


def verify(rows, fixture="xtask_ci"):
    _, bead, steps, _ = FIXTURES[fixture]
    if len(rows) != len(steps):
        raise ValueError(f"received {len(rows)} of {len(steps)} steps")
    for i, (row, (name, code)) in enumerate(zip(rows, steps), 1):
        if row.get("step") != name or row.get("bead") != bead:
            raise ValueError(f"expected {name} at step {i}")
        if row.get("verdict") != "pass":
            raise ValueError(f"{name} failed")
        if "exit_code" not in row or type(row["exit_code"]) is not type(code) or row["exit_code"] != code:
            raise ValueError(f"invalid exit for {name}")
        if not all(isinstance(row.get(k), str) and row[k].strip() for k in ("ts", "expected", "observed")):
            raise ValueError(f"incomplete record for {name}")
        if len(row["ts"]) != 20:
            raise ValueError(f"invalid time for {name}")
        datetime.strptime(row["ts"], "%Y-%m-%dT%H:%M:%SZ")
        digest = row.get("input_sha256")
        if not isinstance(digest, str) or not re.fullmatch(r"[0-9a-f]{64}", digest):
            raise ValueError(f"invalid input digest for {name}")
    if fixture == "wp00_exit":
        verify_exit(rows)
        return
    # The canonical and plain builds use the same bound binary. The refusal
    # checks share the unchanged note. All planted checks share one receipt.
    for group in (rows[1:3], rows[4:8], rows[10:19]):
        if len({row["input_sha256"] for row in group}) != 1:
            raise ValueError(f"different inputs within {group[0]['step']} group")


def verify_exit(rows):
    # One note is created, inspected and finally admitted by the hook.
    if len({rows[i]["input_sha256"] for i in (2, 3, 9)}) != 1:
        raise ValueError("the receipt admitted by the hook differs from the clean run")
    if rows[2]["input_sha256"] == hashlib.sha256(b"").hexdigest():
        raise ValueError("empty CI receipt")
    if len({rows[i]["input_sha256"] for i in (2, 6, 7, 8)}) != 4:
        raise ValueError("the three altered notes must be distinct from each other and the original")
    for row, reason in zip(rows[5:9], HOOK_REFUSALS):
        if "FFOREST-REF-240" not in row["observed"] or reason not in row["observed"]:
            raise ValueError(f"wrong refusal for {row['step']}")
    if "has uppercase hex" not in rows[11]["observed"] or "FFOREST-REF-240" in rows[11]["observed"]:
        raise ValueError("missing uppercase digest failure")
    if not all(s in rows[12]["observed"] for s in ("FFOREST-REF-240", "record is bead BD-023's evidence", "BD-024")):
        raise ValueError("missing gate ownership refusal")
    gates = re.findall(r"(GATE-[A-Z]+-\d+)=([0-9a-f]{64}) \(bead=(BD-\d+), exit=0\)", rows[0]["observed"])
    owners = [(g, f"BD-{i:03}") for i, g in enumerate(GATES, 23)]
    if [(gate, owner) for gate, _, owner in gates] != owners or len({key for _, key, _ in gates}) != len(GATES):
        raise ValueError("expected five distinct WP-00 gate record IDs with their owning beads")


def check_remote(lines, base, fixture="xtask_ci", tree="", command=()):
    # Require a terminal RCH result even if all step lines reached the client.
    receipts = [line for line in lines if line.startswith(b"[RCH] clean-overlay receipt:")]
    if len(receipts) != 1 or not receipts[0].startswith(f"[RCH] clean-overlay receipt: base={base} ".encode()):
        raise ValueError("missing or different source receipt")
    if tree and not receipts[0].endswith(f" tree={tree}".encode()):
        raise ValueError("RCH transferred a different source tree")
    results = [json.loads(line, object_pairs_hook=unique) for line in lines
               if line.startswith(b"{") and b'"api_version"' in line]
    if len(results) != 1 or not isinstance(results[0], dict):
        raise ValueError("expected one RCH result")
    result = results[0]
    cmd = result.get("command")
    argv = shlex.split(cmd) if isinstance(cmd, str) else []
    target = FIXTURES[fixture][3]
    if (argv[:2] != ["cargo", "test"] or argv[-5:] != ["--", "--ignored", "--exact", fixture+"_e2e", "--nocapture"]
            or ("--test", target) not in zip(argv, argv[1:]) or ("-p", "xtask") not in zip(argv, argv[1:])
            or (command and argv != list(command))):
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


def main(rc, run, base, fixture="xtask_ci", tree="", *command):
    marker, _, steps, _ = FIXTURES[fixture]
    title = "xtask ci" if fixture == "xtask_ci" else fixture
    rows = []
    try:
        # RCH can put the complete program output on stderr. Only use this run.
        lines = [line for ext in ("stdout", "stderr")
                 for line in (run / (fixture + "." + ext)).read_bytes().splitlines()]
        # The parent log is a running history. Only the per-run copy is
        # suitable for retaining as evidence for this particular command.
        name = fixture + ".ndjson"
        with (run / name).open("w", encoding="utf-8") as saved, (run.parent / name).open("a", encoding="utf-8") as f:
            for row in records(lines, marker):
                rows.append(row)
                line = json.dumps(dict(row, attempts=1), ensure_ascii=False)
                print(line)
                saved.write(line + "\n")
                f.write(line + "\n")
        if rc:
            raise ValueError(f"command exited {rc}, inspect {run} before retrying")
        if base:
            check_remote(lines, base, fixture, tree, command)
        verify(rows, fixture)
    except (ValueError, KeyError, OSError) as error:
        print(f"{title} e2e: FAIL ({len(rows)}/{len(steps)} steps received), {error}", file=sys.stderr)
        return 8
    print(f"{title} e2e: {len(rows)}/{len(steps)} steps pass, cargo exit 0, attempts 1: pass")
    return 0


if __name__ == "__main__":
    sys.exit(main(int(sys.argv[1]), Path(sys.argv[2]), *sys.argv[3:]))
