"""TEST AND E2E FIXTURE HARNESS ONLY. Never run this for the real capture.

The real command (`python3 -I tools/week1/capture.py ...`) holds the mirror role only when the effective uid equals the
`fforest-mirror` account's uid, and nothing on its command line or in its environment can say otherwise. Fixture runs
against a local server need a stand-in account, so this wrapper calls `capture.main` with the expected uid injected as
the uid of the user running it. It is the in-process equivalent of the unit tests' `expected_uid=` argument.
"""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import capture  # noqa: E402

if __name__ == "__main__":
    sys.exit(capture.main(sys.argv[1:], expected_uid=os.geteuid()))
