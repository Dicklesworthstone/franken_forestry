"""One restart of the synthetic BD-114 consumer. No tracker or live data access."""
import json
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools/week1"))
import close_witness as clock
import wedge_rehearsal as wedge


def run(root, history, authority, completion, crash):
    def checkpoint(at):
        if crash == at:
            os._exit(75)

    # This process exercises the BD-179 fact check and BD-331 gate rehearsal
    # against the very same validated snapshot and first-close witness.
    try:
        raw, data = wedge.fixture("half")
        receipt = data["receipt"]
        def validate(candidate):
            clock.require(wedge.digest(raw) == candidate["identity"]["mirror"] == receipt["snapshot"]
                          and receipt["sql"] == wedge.digest(wedge.QUERY.encode()), "wrong_subexit")
            clock.assess(candidate, completion)

        witness = clock.persist(root, history, authority, validate, checkpoint)
        timing = clock.assess(witness, completion)
        steps = list(wedge.rehearse("half", completion[0] - witness["origin"][0], witness=witness))
        clock.require(steps[-1]["exit_code"] == 0, "science")
        return dict(witness=witness, timing=timing, science=steps[3]["observed"]["result"],
                    fact=clock.sha([receipt, witness]), gate=steps[0]["input_sha256"]), 0
    except clock.Unresolved as exc:
        return dict(unresolved=str(exc)), 8
    except FileNotFoundError:
        return dict(unresolved="missing"), 8


if __name__ == "__main__":
    output, code = run(*map(Path, sys.argv[1:4]), json.loads(sys.argv[4]), sys.argv[5])
    print(json.dumps(output, sort_keys=True))
    sys.exit(code)
