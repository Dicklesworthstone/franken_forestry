"""Only generated SQLite and marked token extracts. No live record writer."""
import _sqlite3
import copy
import functools
import json
import os
from pathlib import Path
import sqlite3
import struct
import subprocess
import sys
import tempfile
from contextlib import closing
from fixture_steps import emit, inventory, step
from wedge_rehearsal import QUERY, conditions, digest, query_rows, snapshot


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


@functools.lru_cache(None)
def cas(raw):
    # All the synthetic objects fit in a single FMT-CAS-1 leaf.
    def derive(context, data):
        return subprocess.run(["b3sum", "--derive-key", "FMT-CAS-1/" + context, "--raw"],
                              input=data, stdout=subprocess.PIPE, check=True).stdout
    return derive("node", b"\x01" + struct.pack("<Q", len(raw)) + derive("leaf", raw)).hex()


TERMS = "fixture-only terms"
CALENDAR = ["2026-01", "2026-03"]
BASE = ("R*EN", "RE")
SCENARIOS = {
    "half": BASE, "repeat": BASE, "backfill": ("*REN", "ER"), "short-county": BASE, "short-pair": BASE,
    "high-pending": ("RRE", None), "freeze": ("RRE", "**N"), "notice": ("suspended", "E"),
    "notice-pending": ("suspended", "E"), "la-short": BASE, "la-pass": BASE,
    "empty": ("", None), "both-pending": (None, None), "good-pending": ("RN", None),
    "filtered": BASE,
}
INVALID = {
    "no-pins": "mirror", "rotated": "mirror", "duplicate-release": "issue_key",
    "changed-region": "roster", "county-null": "visit", "county-text": "visit",
    "county-unknown": "roster", "wrong-state": "roster", "conflict": "conflict",
    "sql": "remeasurement", "sqlite": "remeasurement", "edition": "remeasurement",
    "release": "remeasurement", "evalid": "remeasurement", "cut": "remeasurement",
    "calendar": "remeasurement", "roster": "remeasurement", "provisional": "provisional",
    "source": "mirror", "terms": "mirror", "cas": "mirror", "vintage": "mirror",
    "sqlite-bytes": "mirror", "missing-position": "calendar", "changed-row": "remeasurement",
    "bad-token": "quantity", "missing-receipt": "shape",
}
TRANSFER = ("swap-in-transit", "region-in-transit", "drop-support", "missing-anchor", "change-share")


def pin(source, release, raw):
    return dict(source=source, release=release, vintage=release, content=digest(raw),
                terms=digest(TERMS.encode()), cas=cas(raw))


def fixture(case):
    rows = list(conditions(19 if case == "short-county" else 20, 199 if case == "short-pair" else 200))
    if case == "repeat":
        rows.append(rows[0])
    if case == "filtered":
        for idx, val in [(8, "other"), (9, 0), (10, 160), (11, 0), (4, 2014)]:
            row = list(rows[0])
            row[1], row[idx] = "ignored", val
            rows.append(row)
    if case == "conflict":
        rows.append((*rows[0][:2], "other", *rows[0][3:]))
    for name, idx, value in [("changed-region", 5, False), ("county-null", 3, None),
                             ("county-text", 3, "001"), ("county-unknown", 3, 999), ("wrong-state", 3, 85)]:
        if name == case:
            row = list(rows[0])
            row[idx] = value
            rows[0] = row
    raw = snapshot(rows)
    with closing(sqlite3.connect(":memory:")) as db:
        db.deserialize(raw)
        db.execute("PRAGMA query_only = ON")
        tool = dict(version=sqlite3.sqlite_version, binary=digest(Path(_sqlite3.__file__).read_bytes()),
                    source=db.execute("select sqlite_source_id()").fetchone()[0])
        visits = [list(r) for r in query_rows(db, "fixture-grow")]
    issues = [key + "|" + cell if cell is not None else None
              for key, cell in zip(CALENDAR, SCENARIOS.get(case, BASE))]
    pins = [pin("fixture.fia", "2026-02-01", raw)] + [
        pin("fixture.ttpt", key, body.encode()) if body else None for key, body in zip(CALENDAR, issues)]
    provisional = dict(evalid="fixture-grow", provisional=True, snapshot=digest(raw))
    final = dict(calendar=CALENDAR.copy(), cut="2026-03-15", edition="NSVB-2023-09", effective="2026-02-01",
                 evalid="fixture-grow", mirror=digest(pins), provisional=digest(provisional), roster="fixture-counties-v1",
                 rows=digest(visits), sql=digest(QUERY.encode()), tool=digest(tool))
    selected = copy.deepcopy(dict(final=final, pins=pins, tool=tool, pending=case == "notice-pending",
                                  la_floor={"la-short": [2, 1], "la-pass": [1, 1]}.get(case)))
    packet = dict(mirror=pins, db=raw.hex(), terms=TERMS, issues=issues, provisional=provisional,
                  final=final, rows=visits, sql=QUERY, tool=tool)
    if case == "no-pins":
        packet["mirror"] = []
    elif case == "rotated":
        pins[1]["content"], pins[2]["content"] = pins[2]["content"], pins[1]["content"]
    elif case == "duplicate-release":
        issues[1] = issues[0]
    elif case == "missing-position":
        issues.pop()
    elif case == "bad-token":
        issues[0] += "?"
    elif case == "sqlite-bytes":
        packet["db"] += "00"
    elif case == "changed-row":
        visits.pop()
    elif case == "sql":
        packet["sql"] += " "
    elif case == "sqlite":
        tool["binary"] = digest(b"other")
    elif case in ("edition", "release", "evalid", "roster", "calendar", "cut"):
        final["effective" if case == "release" else case] = "changed"
    elif case in ("source", "vintage", "cas"):
        pins[1][case] = pins[2]["cas"] if case == "cas" else "other"
    elif case == "terms":
        packet["terms"] += " "
    elif case == "provisional":
        provisional["provisional"] = False
    elif case == "missing-receipt":
        del packet["final"]
    return [selected, packet]


def remote(root, label, batch, base):
    path = root / (label + ".ndjson")
    path.write_bytes(b"".join(encode(item) + b"\n" for item in batch))
    ingest = label == "quarantine"
    cargo = ["cargo", "run", "-j", "2", "--locked", "-q"]
    cargo += (["--manifest-path", "ingest/Cargo.toml", "-p", "fforest-ingest", "--example", "wedge_quarantine"]
              if ingest else ["-p", "fforest-verify", "--features", "t-layer", "--example", "wedge_join"])
    cmd = ["rch", "exec"]
    if os.environ.get("WEDGE_WORKER"):
        cmd += ["--worker", os.environ["WEDGE_WORKER"]]
    cmd += ["--base", base, "--clean-overlay", "--overlay-path", str(path), "--", *cargo, "--", str(path)]
    env = dict(os.environ, CARGO_TARGET_DIR=str((root / "target").resolve()), RCH_ALLOW_FOREIGN_ARTIFACTS="1",
               RCH_REQUIRE_REMOTE="1", RCH_VISIBILITY="summary")
    result = subprocess.run(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (root / (label + ".log")).write_text(result.stdout)
    if result.returncode:
        raise RuntimeError(f"{label} exit {result.returncode}, diagnostics at {root}")
    answers = [json.loads(line[6:]) for line in result.stdout.splitlines() if line.startswith("WEDGE ")]
    if len(answers) != len(batch):
        raise RuntimeError(f"{label} response count {len(answers)}/{len(batch)}")
    return answers


def transfer(case, selection, aggregate):
    packet = copy.deepcopy(aggregate)
    anchor = [selection, digest(aggregate)]
    if case == "swap-in-transit":
        a, b = packet["issues"]
        a[1], b[1] = b[1], a[1]
    elif case == "region-in-transit":
        packet["counties"][1][1] = "tx"
    elif case == "drop-support":
        packet["counties"].pop()
    elif case == "missing-anchor":
        anchor = []
    elif case == "change-share":
        packet["issues"][0][2][0] = 0
    return [anchor, packet]


def execute():
    base = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    Path("e2e/logs").mkdir(exist_ok=True)
    root = Path(tempfile.mkdtemp(dir="e2e/logs", prefix="wedge-")).relative_to(Path.cwd())
    print(f"Synthetic inputs and diagnostics in {root} at {base}", file=sys.stderr)
    records = root / "records"
    records.mkdir()
    (records / "existing").write_bytes(b"prior fixture record")
    before = inventory(records)
    names = [*SCENARIOS, *INVALID]
    batch = [fixture(name) for name in names]
    answers = remote(root, "quarantine", batch + batch[::-1], base)
    if inventory(records) != before:
        raise ValueError("quarantine changed store")
    if answers != answers[::-1]:
        raise ValueError("quarantine replay")
    packets = dict(zip(names, answers))
    for name in names:
        if packets[name].get("error") != INVALID.get(name):
            raise ValueError((name, packets[name].get("error")))
    joined = [transfer(name, request[0], packets[name]) for name, request in zip(SCENARIOS, batch)]
    joined.extend(transfer(name, batch[0][0], packets["half"]) for name in TRANSFER)
    decisions = remote(root, "join", joined + joined[::-1], base)
    if inventory(records) != before:
        raise ValueError("decision changed store")
    if decisions != decisions[::-1]:
        raise ValueError("decision replay")
    observed = dict(zip([*SCENARIOS, *TRANSFER], decisions))
    observed.update((name, packets[name]) for name in INVALID)
    hashes = dict(zip(names, map(digest, batch)))
    hashes.update(zip(TRANSFER, map(digest, joined[len(SCENARIOS):])))
    return observed, hashes


def validate(observed, hashes):
    if (len(SCENARIOS), len(INVALID), len(TRANSFER)) != (15, 27, 5):
        raise ValueError("case population")
    names = [*SCENARIOS, *INVALID, *TRANSFER]
    if set(observed) != set(names) or set(hashes) != set(names):
        raise ValueError("case coverage")
    rows = []
    for name in names:
        answer = observed[name]
        if name in SCENARIOS:
            status = {"high-pending": "Pending", "both-pending": "Pending", "empty": "Pending",
                      "notice-pending": "Pending", "freeze": "Fail", "notice": "Fail", "la-short": "Fail",
                      "short-pair": "Fail", "short-county": "Fail"}.get(name, "Pass")
            if answer.get("synthetic") is not True or answer.get("verdict") != status:
                raise ValueError((name, status, answer.get("verdict"), answer.get("error")))
            actual = answer["verdict"]
            if any(s in str(answer) for s in ("plot-", "prior-", "latitude", "longitude", "gate_record")):
                raise ValueError("private value or live output")
        else:
            status = INVALID.get(name, "anchor")
            actual = answer.get("error")
            if answer != dict(error=status):
                raise ValueError(name)
        row = step("ff-wp-10-o5t.14", name, hashes[name], status, actual, 8 if "error" in answer else 0)
        row["detail"] = answer
        rows.append(row)
    if len({observed[name]["provenance"] for name in ("half", "repeat", "backfill")}) != 3:
        raise ValueError("lost provenance")
    return rows


if __name__ == "__main__":
    emit(validate(*execute()), [*SCENARIOS, *INVALID, *TRANSFER])
