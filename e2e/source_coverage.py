"""Verify two physical deliveries against an independent carrier schedule."""
from copy import deepcopy
from datetime import datetime, timezone
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import subprocess
import sys


def canonical(doc):
    return json.dumps(doc, sort_keys=True, separators=(",", ":")).encode()


def digest(doc):
    return sha256(canonical(doc)).hexdigest()


def check(exe, root, log):
    initial = json.loads(Path("crates/fforest-cli/examples/episode_value/haul.json").read_bytes())
    policy = root / "haul.json"
    report = root / "report.json"
    args = [exe, "--source-coverage", policy]
    count = 0

    def state():
        return digest({f.name: sha256(f.read_bytes()).hexdigest() for f in root.iterdir()})

    def replay(command):
        before = state()
        first = subprocess.check_output(command, cwd=root)
        if first != subprocess.check_output(command, cwd=root) or state() != before:
            raise ValueError("replay changed a decision or an input")
        return json.loads(first)

    def freeze(terms):
        policy.write_bytes(canonical(terms))
        record = replay(args)
        if (record["roster_sha256"] != digest(record["roster"])
                or record["roster"]["policy_sha256"] != digest(terms)
                or len(set(record["contract_receipts"])) != 2):
            raise ValueError("custody or settlement evidence missing")
        return record

    original = freeze(initial)
    exits = original["roster"]["exits"]
    if ([e["event"] for e in exits] != ["c8"*32, "d2"*32] or len(set(e["lot"] for e in exits)) != 2
            or sum(e["tonnes"] for e in exits) != 3200 or original["status"] != "roster"):
        raise ValueError("unexpected physical deliveries")
    date = int(datetime(2029, 1, 2, tzinfo=timezone.utc).timestamp())*1_000_000

    def detail(frozen, declared=3, submitted=3):
        # Build from known event IDs, physical lot identities and independent
        # source amounts. The pinned roster is never derived from either mask.
        groups, parts = [], []
        for i, (key, amount) in enumerate([("c8", -100), ("d2", -1)]):
            if declared & (1 << i):
                groups.append(dict(group=key, recipient="carrier", owner="woodlot", unit="USD@v0",
                                   role="haul", at=date, signed_cents=amount))
            if submitted & (1 << i):
                parts.append(dict(source=key*32+"/haul", lot=exits[i]["lot"], group=key,
                                  part=1, of=1, signed_cents=amount))
        return dict(roster_sha256=frozen["roster_sha256"], groups=groups, parts=parts)

    def verify(step, record, doc, expected=None, reason="", circular=None):
        nonlocal count
        if doc is not None:
            report.write_bytes(canonical(doc))
        path = report if doc is not None else root / "absent.json"
        before = state()
        result = replay([*args, path])
        if (result["contract_receipts"] != original["contract_receipts"] or
                result["roster"] != record["roster"] or result["decision"] != "next-haul"):
            raise ValueError("reconciliation changed the frozen facts")
        outputs = ("status", "reserved_cents", "additional_cents", "remaining_cents", "job_funded")
        actual = [result[k] for k in outputs]
        wanted = ["hold", "0", None, None, None] if expected is None else ["covered", *expected]
        if expected is None and (not result["reason"] or reason not in result["reason"]):
            raise ValueError(f"{step} incorrect hold {result['reason']}")
        if doc is not None and digest(doc) != result["report_sha256"]:
            raise ValueError("detail evidence mismatch")
        ok = actual == wanted
        row = dict(ts=datetime.now(timezone.utc).isoformat(), bead="ff-wp-07-i05.10", step=step,
                   input_sha256=before, before=before, after=state(), expected=wanted, observed=actual,
                   source_cut=result["roster_sha256"], workpaper=result["report_sha256"],
                   reason=result["reason"], circular_would_accept=circular, scope=result["scope"],
                   exit_code=0, verdict="pass" if ok else "fail")
        print(json.dumps(row, sort_keys=True), file=log, flush=True)
        count += 1
        if not ok:
            raise ValueError(f"{step} expected {wanted}, observed {actual}")
        return result["status"] == "covered"

    covered = circular = 0
    complete = ["0", "101", "0", False]
    for declared in range(4):
        for submitted in range(4):
            doc = detail(original, declared, submitted)
            # The circular control trusts the declaration as its entire roster.
            labels = {(g["group"], g["signed_cents"]) for g in doc["groups"]}
            billed = {(p["group"], p["signed_cents"]) for p in doc["parts"]}
            circular += labels == billed
            covered += verify(f"mask_{declared}_{submitted}", original, doc,
                              complete if declared == submitted == 3 else None, circular=labels == billed)
    if (covered, circular) != (1, 4):
        raise ValueError("incorrect number of supported reports")
    verify("inaccessible", original, None, reason="unavailable")
    for step, key, bad in [("recipient", "recipient", "buyer"), ("owner", "owner", "other"),
                           ("basis", "unit", "EUR@v0"), ("date", "at", date+1)]:
        doc = detail(original)
        doc["groups"][0][key] = bad
        verify(step, original, doc, reason="wrong")
    doc = detail(original)
    doc["parts"].append(doc["parts"][0])
    verify("duplicate", original, doc, reason="repeated")
    doc = detail(original)
    first = doc["parts"][0]
    first.update(of=2, signed_cents=-60)
    doc["parts"].append(dict(first, part=2, signed_cents=-40))
    verify("split", original, doc, complete)
    doc["parts"].append(dict(first, of=1, signed_cents=-100))
    verify("parent_plus_parts", original, doc, reason="inconsistent")
    doc = detail(original)
    doc["groups"] = [dict(doc["groups"][0], signed_cents=-101)]
    doc["parts"][1]["group"] = "c8"
    verify("aggregate", original, doc, complete)
    for step, field, value in [("expired", "valid_through_day", 0), ("unseen", "visible_day", 2)]:
        frozen = freeze(dict(initial, **{field: value}))
        verify(step, frozen, detail(frozen), reason="expired")
    frozen = freeze(dict(initial, charges=initial["charges"][:1]))
    verify("missing_obligation", frozen, detail(frozen, 1, 1), reason="missing carrier duty")
    frozen = freeze(dict(initial, cutoff_day=2))
    verify("stale", frozen, detail(original), reason="stale")
    reserved = deepcopy(initial)
    reserved["charges"][1]["reserved_cents"] = 1
    frozen = freeze(reserved)
    verify("prior", frozen, detail(frozen), ["1", "100", "0", False])
    with_credit = deepcopy(initial)
    with_credit["charges"][1]["reversal_cents"] = 1
    frozen = freeze(with_credit)
    doc = detail(frozen)
    verify("missing_reversal", frozen, doc, reason="missing detail")
    doc["groups"].append(dict(doc["groups"][1], group="credit", role="reversal", signed_cents=1))
    doc["parts"].append(dict(doc["parts"][1], group="credit", source="d2"*32+"/reversal", signed_cents=1))
    verify("reversal", frozen, doc, complete)
    equal = deepcopy(initial)
    equal["charges"][0]["cents"] = 1
    frozen = freeze(equal)
    doc = detail(frozen)
    doc["parts"][0]["signed_cents"] = doc["groups"][0]["signed_cents"] = -1
    a, b = doc["parts"]
    a["lot"], b["lot"] = b["lot"], a["lot"]
    verify("swapped", frozen, doc, reason="lot")
    zero = deepcopy(initial)
    zero["charges"][1]["cents"] = 0
    frozen = freeze(zero)
    if frozen["roster"]["exits"][1]["disposition"] != "no_charge":
        raise ValueError("zero charge lost its disposition")
    verify("zero", frozen, detail(frozen, 1, 1), ["0", "100", "1", True])
    if freeze(initial) != original or count != 34:
        raise ValueError("missing controls or unstable initial replay")
    return count


if __name__ == "__main__":
    out = Path("e2e/logs/source_coverage.ndjson")
    out.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="source-coverage-") as scratch, out.open("w") as log:
        n = check(Path(sys.argv[1]).resolve(), Path(scratch), log)
    if len(out.read_text().splitlines()) != n:
        raise ValueError("incomplete source coverage log")
    print(f"SOURCE COVERAGE PASS {n}/{n}, 1 independently covered pair, 4 circular matches")
