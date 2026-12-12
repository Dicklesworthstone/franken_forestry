"""Private Git-output controls for the original R6 P5 reader.

Run with python3 -I planning/repro/test_r6_pins.py. Capture real read-only
answers once. Vary one fact per replay. Always run verify_all separately.
"""

import contextlib
import hashlib
import io
import json
import os
from pathlib import Path
import runpy
import subprocess
from unittest.mock import patch


READER = Path(__file__).with_name("r6_P5_checks.py")
SIM = "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
FA = "b91345bc593669140b3b748cac98781b3ece8c92"
HEAD = "58eff1e4e9cd88c640a7c821b13465309de62a34"
FA_HEAD = "f32c64a610fc1a3ab19f950d4f98057927ee29f9"
# The 50 original observation names in order, excluding values and verdicts.
ROSTER = "427f68574fc1e2ca881afa6a79bf4c8799c86a3d91ebd0ae4f44e262ab9971b7"


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def run(git, absent=False):
    output = io.StringIO()
    isdir = os.path.isdir

    def present(path):
        return False if absent and str(path).endswith("/frankensim/.git") else isdir(path)

    with contextlib.redirect_stdout(output), patch.object(subprocess, "run", git), patch.object(os.path, "isdir", present):
        try:
            runpy.run_path(str(READER), run_name="__main__")
        except SystemExit as result:
            code = result.code
        else:
            raise AssertionError("reader did not report an exit")
    lines = output.getvalue().splitlines()
    names = [line[6:].split(": got ", 1)[0] for line in lines if line.startswith(("ok   ", "DRIFT"))]
    complete = hashlib.sha256("\n".join(names).encode()).hexdigest() == ROSTER
    drift = [line[6:].split(": got ", 1)[0] for line in lines if line.startswith("DRIFT")]
    skipped = [line for line in lines if line.startswith("SKIP")]
    if not lines or lines[-1] != f"drift={len(drift)}":
        raise AssertionError("missing or inconsistent summary")
    return code, complete and not skipped, drift, skipped


def main():
    records = {}
    execute = subprocess.run

    def capture(args, **options):
        if args[:2] != ["git", "-C"]:
            raise AssertionError("unexpected command")
        key = (Path(args[2]).name, *args[3:])
        if key not in records:
            result = execute(args, **options)
            if result.returncode:
                raise RuntimeError((key, result.returncode, result.stderr))
            records[key] = result.stdout
        return subprocess.CompletedProcess(args, 0, records[key], "")

    _, complete, _, skipped = run(capture)
    if not complete:
        raise AssertionError(("cannot start controls without every original observation", skipped))
    for repo, pin, head in (("frankensim", SIM, HEAD), ("franken_accounting", FA, FA_HEAD)):
        if (repo, "merge-base", pin, head) not in records:
            raise AssertionError("changed comparison revision")
        records[repo, "branch", "-r", "--contains", pin] = ""
        records[repo, "tag", "--contains", pin] = ""
    # Packing in these controls is synthetic. Check just inside and just
    # outside the old [0.06, 0.10] GiB band without changing the real check.
    size = ("franken_accounting", "count-objects", "-v")
    records[size] = "size-pack: 62915\nsize: 0\n"
    identity = digest(sorted(records.items()))
    cases = [
        ("fixed_inputs", None, None, []),
        ("absent_repository", None, None, []),
        ("git_failure", ("frankensim", "rev-parse", "--verify", SIM + "^{commit}"), None,
         ["FF-SIM-00 full id resolves"]),
        ("wrong_tree", ("frankensim", "rev-parse", SIM + "^{tree}"), "0" * 40, ["FF-SIM-00 tree"]),
        ("missing_lift", ("frankensim", "rev-parse", HEAD + ":crates/fs-blake3/src/lib.rs"), None,
         ["§31.7 lift origin blobs identical at origin head (of 15)"]),
        ("packing_low", size, "size-pack: 62914\nsize: 0\n", ["FA repository GiB (packed + loose; volatile)"]),
        ("packing_high", size, "size-pack: 104858\nsize: 0\n", ["FA repository GiB (packed + loose; volatile)"]),
        ("new_branch", ("frankensim", "branch", "-r", "--contains", SIM), "origin/main",
         ["FF-SIM-00 on no remote branch"]),
        ("new_tag", ("franken_accounting", "tag", "--contains", FA), "fixture", ["FF-FA-00 in no tag"]),
    ]
    for name, key, value, expected in cases:
        if key and key not in records:
            raise AssertionError(("missing observation", key))

        def replay(args, **options):
            query = (Path(args[2]).name, *args[3:])
            answer = value if query == key else records[query]
            return subprocess.CompletedProcess(args, 128 if answer is None else 0, answer or "", "")

        absent = name == "absent_repository"
        code, complete, findings, skips = run(replay, absent)
        want = [8 if expected else 0, not absent, expected, ["SKIP  A03 frankensim: repo absent", "SKIP  frankensim d7cae69f9c: repo absent"] if absent else []]
        actual = [code, complete, findings, skips]
        print(json.dumps(dict(step=name, input_sha256=digest([identity, name, key, value]),
                              expected=want, observed=actual, exit_code=code, denominator=len(cases),
                              verdict="pass" if actual == want else "fail"), sort_keys=True))
        if actual != want:
            raise AssertionError(name)


if __name__ == "__main__":
    main()
