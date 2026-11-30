#!/usr/bin/env python3
"""Check the CLI's real process boundary with a non-UTF-8 inherited world.

Usage: python3 tests/cli_world_environment.py /path/to/fforest
Process creation belongs in this external harness, outside product crates.
"""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("usage: cli_world_environment.py /path/to/fforest")
    if not hasattr(os, "environb"):
        print("cli world environment: skipped (byte environment requires POSIX)")
        return

    binary = Path(sys.argv[1]).resolve(strict=True)
    environment = dict(os.environb)
    environment[b"FFOREST_WORLD"] = b"\xff"

    def invoke(*arguments: str) -> subprocess.CompletedProcess:
        return subprocess.run(
            [os.fsencode(binary), *(os.fsencode(arg) for arg in arguments)],
            env=environment,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=False,
        )

    with tempfile.TemporaryDirectory(prefix="fforest-cli-world-") as directory:
        help_result = invoke("--help")
        assert help_result.returncode == 0, help_result.stderr
        assert b"ledger head" in help_result.stdout

        explicit = invoke(
            "ledger", "head", "--store", directory,
            "--world", "shadow:syn-cli-test",
        )
        assert explicit.returncode == 0, explicit.stderr
        assert json.loads(explicit.stdout)["world"] == {
            "Shadow": {"tenant": "syn-cli-test"}
        }

        fallback = invoke("ledger", "head", "--store", directory)
        assert fallback.returncode == 2, fallback.stderr
        assert json.loads(fallback.stdout)["code"] == "FFOREST-REF-110"
        assert b"FFOREST_WORLD must be valid UTF-8" in fallback.stderr
        assert not list(Path(directory).iterdir()), "inspection changed the store"

    print("cli world environment: 3 process-boundary cases passed")


if __name__ == "__main__":
    main()
