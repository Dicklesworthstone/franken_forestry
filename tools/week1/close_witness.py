"""Recover the first BD-114 close from an independently pinned *fixture* history.

The cache is expendable. Neither its time nor its contents confer authority.
The live history source, calendar approval and gate remain owner decisions.
"""
import fcntl
import hashlib
import json
import os
import re
import tempfile
from contextlib import contextmanager
from pathlib import Path

DURATION = 14 * 86400
CALENDAR = dict(zone="UTC", precision="second", duration=DURATION, due="inclusive",
                bounds="closed", uncertainty="all-possible-times")


class Unresolved(ValueError):
    """Only constant public locators may cross this boundary."""


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def sha(value):
    return hashlib.sha256(canonical(value)).hexdigest()


def require(test, reason):
    if not test:
        raise Unresolved(reason)


def interval(value):
    require(isinstance(value, list) and len(value) == 2 and
            all(type(t) is int and 0 <= t <= 253402300799 - DURATION for t in value)
            and value[0] <= value[1], "interval")
    return value


def assess(witness, completion):
    lo, hi = interval(witness["origin"])
    first, last = interval(completion)
    require(last >= lo, "predates")
    elapsed = [first - hi, last - lo]
    limit = DURATION - int(witness["calendar"]["due"] == "exclusive")
    remaining = [limit - elapsed[1], limit - elapsed[0]]
    # A possibly pre-close completion cannot establish timeliness.
    result = ("late" if remaining[1] < 0 else
              "timely" if elapsed[0] >= 0 and remaining[0] >= 0 else "ambiguous")
    return dict(status=result, elapsed=elapsed, remaining=remaining,
                late_by=[max(0, -remaining[1]), max(0, -remaining[0])])


def recover(history, authority):
    require(isinstance(authority, dict) and set(authority) == {"head", "identity", "calendar"}, "authority")
    identity, calendar = authority["identity"], authority["calendar"]
    require(isinstance(identity, dict) and set(identity) == {"project", "bead", "mirror", "gate", "fixture"}
            and identity["project"] == "franken_forestry" and identity["bead"] == "ff-bd-114-spu"
            and identity["fixture"] is True and all(isinstance(identity[k], str) and
            re.fullmatch("[0-9a-f]{64}", identity[k]) for k in ("mirror", "gate")), "identity")
    require(calendar in (CALENDAR, dict(CALENDAR, due="exclusive")), "calendar")
    require(isinstance(history, list) and history, "missing")
    head, first, last_start, closed = None, None, 0, False
    prefixes = {}
    corrections, failures = [], []
    for event in history:
        require(isinstance(event, dict) and set(event) ==
                {"prev", "kind", "bounds", "identity", "calendar", "disposition"}, "event")
        require(event["prev"] == head, "chain")
        require(event["identity"] == identity and event["calendar"] == calendar, "binding")
        start, end = interval(event["bounds"])
        require(start >= last_start, "rollback")
        last_start = start
        head = sha(event)
        kind, disposition = event["kind"], event["disposition"]
        if kind == "failed":
            require(disposition == "rejected", "failure")
            failures.append(head)
        elif kind == "close":
            require(not closed and disposition == "validated", "closure")
            closed = True
            if first is None:
                first = dict(identity=identity, calendar=calendar, event=head, origin=[start, end],
                             due=[start + DURATION, end + DURATION])
        elif kind == "reopen":
            require(closed and disposition is None, "reopen")
            closed = False
        elif kind == "correction":
            require(first and disposition in ("review", "upheld"), "correction")
            corrections.append([head, disposition])
        else:
            raise Unresolved("event")
        if first:
            prefixes[head] = dict(first, head=head, failures=failures.copy(), corrections=corrections.copy())
    require(head == authority["head"], "head")
    require(first, "missing")
    return prefixes[head], prefixes


@contextmanager
def locked_directory(root):
    fd = os.open(root, os.O_RDONLY | os.O_DIRECTORY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX)
        yield fd
    finally:
        os.close(fd)


def load(path):
    data = Path(path).read_bytes()
    try:
        value = json.loads(data)
        require(canonical(value) == data, "encoding")
        return value
    except (ValueError, UnicodeError) as exc:
        raise Unresolved("encoding") from exc


def persist(root, history_path, authority_path, validate, checkpoint=lambda _: None):
    """Recover only a canonical prefix of the independently retained head."""
    with locked_directory(root) as directory:
        witness, prefixes = recover(load(history_path), load(authority_path))
        validate(witness)
        path = Path(root) / "first-close.json"
        if path.exists():
            old = load(path)
            require(isinstance(old, dict) and isinstance(old.get("head"), str) and
                    old == prefixes.get(old["head"]), "conflict")
            if old == witness:
                return witness
        with tempfile.NamedTemporaryFile(dir=root, delete=False) as temp:
            temp.write(canonical(witness))
            temp.flush()
            os.fsync(temp.fileno())
        checkpoint("before")
        os.replace(temp.name, path)
        os.fsync(directory)
        checkpoint("after")
        return witness
