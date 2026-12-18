"""Black-box restart challenge. Expected times are tabulated independently."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import wedge_rehearsal as wedge
from fixture_steps import emit, inventory, step

DRIVER = Path(__file__).with_name("week1_close_driver.py")
BEAD = "ff-wp-03-bmd.12"
T = 1767225600
DUE = 1768435200
CAL = dict(zone="UTC", precision="second", duration=1209600, due="inclusive",
           bounds="closed", uncertainty="all-possible-times")
STEPS = ("failed", "missing", "before", "recover", "after", "retry", "race", "early",
         "at", "late", "straddle", "predates", "inverted", "exclusive", "uncertain",
         "reclose", "restore", "stale", "rollback", "wrong-binding", "wrong-head",
         "wrong-mirror", "duplicate", "bad-calendar", "replay")


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def sha(value):
    return hashlib.sha256(encode(value)).hexdigest()


def history(identity, calendar=CAL, width=0):
    events = []
    for kind, offset, disposition in (("failed", -1, "rejected"), ("close", 0, "validated"),
                                      ("reopen", 3, None), ("close", 7, "validated"),
                                      ("correction", 9, "upheld")):
        events.append(dict(identity=identity, calendar=calendar, prev=sha(events[-1]) if events else None,
                           kind=kind, disposition=disposition,
                           bounds=[T + offset, T + offset + (width if offset == 0 else 0)]))
    return events


def exercise(root):
    store, authority, records = (root / name for name in ("cache", "authority", "records"))
    for folder in (store, authority, records):
        folder.mkdir()
    (records / "prior").write_bytes(b"preserve")
    raw, data = wedge.fixture("half")
    identity = dict(fixture=True, project="franken_forestry", bead="ff-bd-114-spu",
                    gate=sha("GATE-DATA-01 fixture"), mirror=hashlib.sha256(raw).hexdigest())
    events = history(identity)
    first, failed = sha(events[1]), sha(events[0])
    standard = events[:2]
    answer = []

    def file(value):
        path = authority / sha(value)
        if not path.exists():
            path.write_bytes(encode(value))
            path.chmod(0o444)
        return path

    def call(name, expected, *, hist=standard, pin=None, finish=(DUE, DUE), cache=store,
             crash="-", count=1, width=0, calendar=CAL, early_write=False):
        head = sha(hist[-1])
        anchor = dict(identity=identity, calendar=calendar, head=head) if pin is None else pin
        source, separate = file(hist), file(anchor) if name != "missing" else authority / "absent"
        cache.mkdir(exist_ok=True)
        before = inventory(authority), inventory(records), inventory(cache)
        cmd = [sys.executable, "-B", str(DRIVER), str(cache), str(source), str(separate), json.dumps(finish), crash]

        def invoke(_):
            proc = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=15)
            if proc.stderr:
                (root / (name + ".log")).write_bytes(proc.stderr)
            return (json.loads(proc.stdout) if proc.stdout else None, proc.returncode)

        with ThreadPoolExecutor(max_workers=count) as pool:
            replies = list(pool.map(invoke, range(count)))
        observed, rc = replies[0]
        if any(pair != replies[0] for pair in replies):
            raise ValueError("competing claims")
        if before[:2] != (inventory(authority), inventory(records)):
            raise ValueError("changed read-only inputs or records")
        target = cache / "first-close.json"
        if isinstance(expected, str):
            want, code = dict(unresolved=expected), 8
            if inventory(cache) != before[2]:
                raise ValueError("refusal changed cache")
        else:
            witness = dict(identity=identity, calendar=calendar, event=sha(hist[1]), head=head,
                           origin=[T, T+width], due=[DUE, DUE+width], failures=[sha(hist[0])],
                           corrections=[[head, "upheld"]] if len(hist) == 5 else [])
            if crash != "-":
                want, code = None, 75
                if target.exists() != early_write:
                    raise ValueError("crash boundary")
            else:
                status, elapsed, remaining, late_by = expected
                want = dict(witness=witness, science="pass", fact=sha([data["receipt"], witness]),
                            gate=sha([data, witness, finish[0]-T]),
                            timing=dict(status=status, elapsed=elapsed, remaining=remaining, late_by=late_by))
                code = 0
            if crash != "before" and target.read_bytes() != encode(witness):
                raise ValueError("cache differs from first close")
        if rc != code or observed != want:
            raise ValueError((name, code, rc, observed and observed.get("unresolved")))
        summary = dict(status=(observed or {}).get("unresolved", "interrupt" if rc else expected[0]),
                       output=sha(observed), processes=count, durable=target.exists())
        if rc == 0:
            summary.update(observed["timing"], head=head, event=witness["event"], origin=witness["origin"],
                           due=witness["due"], science=observed["science"])
        answer.append(step(BEAD, name, sha([hist, anchor, finish, crash]), sha(want), sha(observed), rc))
        answer[-1]["detail"] = summary

    timely = ("timely", [1209600]*2, [0, 0], [0, 0])
    call("failed", "missing", hist=events[:1])
    call("missing", "missing")
    call("before", None, crash="before")
    call("recover", timely)
    target = store / "first-close.json"
    old = target.read_bytes()
    call("after", None, cache=root/"second", crash="after", early_write=True)
    call("retry", timely, cache=root/"second")
    call("race", timely, cache=root/"race", count=4)
    call("early", ("timely", [1209599]*2, [1, 1], [0, 0]), finish=(DUE-1, DUE-1))
    call("at", timely)
    call("late", ("late", [1209601]*2, [-1, -1], [1, 1]), finish=(DUE+1, DUE+1))
    call("straddle", ("ambiguous", [1209599, 1209601], [-1, 1], [0, 1]), finish=(DUE-1, DUE+1))
    call("predates", "predates", finish=(T-1, T-1))
    call("inverted", "interval", finish=(DUE+1, DUE))
    exclusive = dict(CAL, due="exclusive")
    call("exclusive", ("late", [1209600]*2, [-1, -1], [1, 1]), cache=root/"exclusive",
         calendar=exclusive, hist=history(identity, exclusive)[:2])
    call("uncertain", ("ambiguous", [1209599,1209601], [-1,1], [0,1]), cache=root/"uncertain",
         width=2, hist=history(identity, width=2)[:2], finish=(DUE+1,DUE+1))
    call("reclose", timely, hist=events)
    target.write_bytes(old)
    call("restore", timely, hist=events)
    call("stale", "conflict")
    call("rollback", "rollback", hist=standard + [dict(events[2], bounds=[T-1,T-1])])
    call("wrong-binding", "binding", hist=[events[0], dict(events[1], identity=dict(identity, gate=sha("other")))])
    call("wrong-head", "head", pin=dict(identity=identity, calendar=CAL, head=failed))
    other = dict(identity, mirror=sha("other"))
    replaced = history(other)[:2]
    call("wrong-mirror", "wrong_subexit", cache=root/"wrong", hist=replaced,
         pin=dict(identity=other, calendar=CAL, head=sha(replaced[-1])))
    call("duplicate", "closure", hist=standard + [dict(events[1], prev=first)])
    call("bad-calendar", "calendar", calendar=dict(CAL, zone="local"))
    call("replay", timely, hist=events)
    return answer


if __name__ == "__main__":
    root = Path(tempfile.mkdtemp(prefix="first-close-"))
    print(f"Fixture diagnostics in {root}", file=sys.stderr)
    rows = exercise(root)
    emit(rows, STEPS)
