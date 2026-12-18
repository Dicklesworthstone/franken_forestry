"""Reconcile retained Week-1 FMT-SNAP-1 with the real registry resolution test."""
from collections import Counter
import contextlib
from hashlib import sha256
import json
from pathlib import Path
import re
import sys
import tempfile
from time import perf_counter_ns

from data_week1_handoff import check_log, exercise, inputs, POPULATION, require
from testsupport import Env, FixtureServer
from fixture_steps import emit, step

CAPTURE = Path("docs/delivery/artifacts/550b913089551b7fb5480148c9e60a514b90eb44200aad9486e158c233bf12c4")
KEYS = {"tx.tfs.ttpt": ("2026-01", "2026-03"), "ldaf.quarterly": ("2026-Q1", "2026-Q2"),
        "bls.ppi": ("2026-02",), "bc.bcts": ("auction1",), "wa.dnr.sales": ("sale1", "sale2"),
        "fia.fiadb.ga": ("GA-2026",)}
STEPS = ("roster", "loopback", "reverse", "drop-binding", "receipt_source", "receipt_digest",
         "missing_hold", "wrong_state", "wrong_reason", "same_bytes_missing_release", "original", "later",
         "shared-original", "shared-later", "early-wrong-witness", "payload", "terms", "restart")


def reconcile(snaps):
    expected = Counter((key, release, release + "-first") for key in KEYS for release in KEYS[key])
    actual = Counter((s["source"], s["release"], s["vintage"]["tag"]) for s in snaps)
    require(actual == expected and len({s["sha256"] for s in snaps}) == 8, "membership")
    return len(actual)


def run(log):
    rows = []
    capture = CAPTURE.read_bytes()
    source = capture.decode()
    start = perf_counter_ns()

    def record(name, cut, expected, observed, code, raw=capture):
        nonlocal start
        row = step("ff-wp-03-bmd.11", name, sha256(raw).hexdigest(), expected, observed, code)
        row.update(cut=cut, duration_ns=perf_counter_ns()-start)
        rows.append(row)
        start = perf_counter_ns()

    retained = check_log(source)
    record("roster", "staged", 9, reconcile(retained["snapshots"]), 0)
    for reverse in (False, True):
        path = Path(tempfile.mkdtemp(prefix="release-cut-"))
        with (path / "capture.log").open("w") as report, contextlib.redirect_stdout(report):
            exercise(path, settled=True, reverse=reverse)
        boot = (path / "boot.json").read_bytes()
        record("reverse" if reverse else "loopback", "recovered", retained["boot"], json.loads(boot), 0, boot)

    with FixtureServer({}) as server:
        env = Env(server)
        try:
            args = inputs(env, POPULATION)
            path = Path(env.selection)
            path.write_text("".join(line for line in path.read_text().splitlines(True)
                                    if not line.startswith("- wadnr.auction_results sale1 ")))
            code = env.run(*args)[0]
            require(server.requests == 0, "selection contacted publisher")
            record("drop-binding", "selection", 8, code, code)
        finally:
            env.cleanup()
    for name in STEPS[4:10]:
        refusals = re.findall(r"REFUSAL " + name + r" expected=FFOREST-REF-\d+ observed=FFOREST-REF-(\d+)", source)
        expected = "267" if name == "same_bytes_missing_release" else "218"
        record(name, "mirror", [expected]*(1 if name in ("wrong_reason", "missing_hold") else 2), refusals, 8)

    raw = log.read_bytes()
    require(b"test result: ok. 1 passed; 0 failed; 0 ignored;" in raw and b"FAILED" not in raw, "terminal")
    results = [dict(item.split("=") for item in line.split("WEEK1 ", 1)[1].split())
               for line in raw.decode().splitlines() if "WEEK1 reverse=" in line]
    require([r.pop("reverse") for r in results] == ["false", "true"], "replays")
    result = results[0]
    record("original", "registration", ["2026-01","missing"], [result["at_cut"],result["future"]], 0, raw)
    for name, field, expected, cut, rc in [
            ("later","later","2026-03","later",0), ("shared-original","shared","sale1","registration",0),
            ("shared-later","collision","ambiguous","later",0), ("early-wrong-witness","wrong_witness","absent","later",0),
            ("payload","bytes","218","import",8), ("terms","terms","218","import",8)]:
        record(name, cut, expected, result[field], rc, raw)
    record("restart", "both", dict(result, imports="9"), results[1], 0, raw)
    return rows


if __name__ == "__main__":
    emit(run(Path(sys.argv[1])), STEPS)
