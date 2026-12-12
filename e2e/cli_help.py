"""Check every public command with the built binary. Requires Python 3.11+."""

from datetime import datetime, timezone
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]
INGEST = {
    "data corpus audit", "data corpus build", "data license-check", "data mirror",
    "data notice", "data quarantine", "data resolver snapshot", "data verify",
}


def index(rows):
    result = {row["name"]: row for row in rows}
    if len(rows) != len(result):
        raise ValueError("duplicate name")
    return result


def children(public, group):
    return {name: row["kind"] for name, row in public.items()
            if not group or name.startswith(group + " ")}


def check_list(text, expected):
    if "read-only" in text.lower():
        raise ValueError("stale read-only banner")
    lines = text.split("Commands in this build:\n", 1)[1].split("\n\n", 1)[0].splitlines()
    observed = []
    for line in lines:
        match = re.fullmatch(r"  (.+)  \[(read|explain|prepare|commit|admin)\]", line)
        if not match:
            raise ValueError(f"malformed command line {line!r}")
        observed.append(match.groups())
    if observed != sorted(expected.items()):
        raise ValueError(f"command list mismatch {observed!r}")
    writes = any(kind in {"prepare", "commit", "admin"} for kind in expected.values())
    if ("can write" in text) != (writes or bool(INGEST.intersection(expected))):
        raise ValueError("incorrect write warning")
    return dict(observed)


def check_effects(text, names):
    if ("writes NOTICE.txt and attribution.json under --out" in text) != ("data notice" in names):
        raise ValueError("notice file warning")
    if ("CAS of a writable FFOREST_STORE" in text) != bool(INGEST.intersection(names)):
        raise ValueError("ingest retention warning")


def controls():
    table = {"fixture show": {"kind": "read", "cluster": "unrelated"}}
    base = "Commands in this build:\n  fixture show  [read]\n\n"
    check_list(base, children(table, "fixture"))
    table["fixture add"] = {"kind": "prepare", "cluster": "unrelated"}
    mixed = "Some commands can write.\n" + base.replace("  fixture show", "  fixture add  [prepare]\n  fixture show")
    check_list(mixed, children(table, "fixture"))
    for label, bad in (
        ("stale", "M0 read-only command surface\n" + mixed),
        ("omitted", base),
        ("duplicate", mixed.replace("  fixture show", "  fixture show  [read]\n  fixture show")),
        ("locked", mixed.replace("fixture add", "fixture add hidden")),
        ("mislabel", mixed.replace("[prepare]", "[read]")),
        ("warning", mixed.split("\n", 1)[1]),
    ):
        try:
            check_list(bad, children(table, "fixture"))
        except ValueError:
            yield label, bad
        else:
            raise AssertionError(f"accepted {label}")
    del table["fixture add"]
    check_list(base, children(table, "fixture"))


def main(binary):
    registry = (ROOT / "registries/verbs.toml").read_bytes()
    placement = (ROOT / "crates/fforest-cli/src/verbs/placement.toml").read_bytes()
    rows = index(tomllib.loads(registry.decode())["verb"])
    built = index(tomllib.loads(placement.decode())["verb"])
    if set(built) != set(rows):
        raise ValueError("registry/placement mismatch")
    public = {name: rows[name] for name, row in built.items() if "dispatch" in row["built"]}
    if not {"ledger replay", "data notice", "data exchange promote"} <= public.keys():
        raise ValueError("missing audit examples")
    groups = {""}
    for name in public:
        words = name.split()
        groups.update(" ".join(words[:i]) for i in range(1, len(words)))
    cases = [(name, flag) for name in sorted(groups | public.keys()) for flag in ("-h", "--help")]
    negatives = list(controls())
    total = len(cases) + len(negatives) + 1
    count = 0

    def log(step, expected, observed, code, raw):
        nonlocal count
        count += 1
        digest = sha256(registry + placement + raw.encode()).hexdigest()
        row = dict(ts=datetime.now(timezone.utc).isoformat(), bead="ff-wp-09-zki.2",
                   step=step, input_sha256=digest, expected=expected, observed=observed,
                   exit_code=code, denominator=total, verdict="pass" if observed == expected else "fail")
        print(json.dumps(row, sort_keys=True), flush=True)
        if observed != expected:
            raise AssertionError(step)

    for label, text in negatives:
        log("negative_" + label, "rejected", "rejected", None, text)
    with tempfile.TemporaryDirectory(prefix="ff-help-") as tmp:
        store = Path(tmp) / "absent"
        env = dict(os.environ, FFOREST_STORE=str(store), FFOREST_WORLD="invalid inherited world")
        env.pop("FFOREST_PRINCIPAL", None)
        for name, flag in cases + [("unknown-command", "--help")]:
            p = subprocess.run([binary, *name.split(), flag], text=True, capture_output=True,
                               env=env, cwd=tmp, timeout=15)
            step = " ".join(["fforest", *name.split(), flag])
            if list(Path(tmp).iterdir()):
                raise AssertionError(f"{step} wrote under {tmp}")
            if name == "unknown-command":
                log(step, 2, p.returncode, p.returncode, step)
                continue
            if p.returncode != 0 or p.stderr:
                raise AssertionError((step, p.returncode, p.stderr))
            if name in public:
                lines = p.stdout.splitlines()
                if lines[0] != "fforest " + name:
                    raise AssertionError((step, lines[0]))
                expected = {name: public[name]["kind"]}
                observed = {name: lines[1].split(" | ")[0]}
            else:
                expected = children(public, name)
                observed = check_list(p.stdout, expected)
            check_effects(p.stdout, expected)
            log(step, expected, observed, p.returncode, step)
    if count != total:
        raise AssertionError((count, total))


if __name__ == "__main__":
    main(str(Path(sys.argv[1]).resolve()))
