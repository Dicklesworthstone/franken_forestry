"""BD-331 synthetic diagnostic. No network, role, live input or gate writer.

Run python3 -BI e2e/wedge_rehearsal.py --case half. An exit of zero means that
the fixture produced a determinate answer, which can include a failed threshold.
"""
import argparse
from collections import Counter
from contextlib import closing
from datetime import datetime, timedelta, timezone
from hashlib import sha256
import json
import sqlite3
import sys
from time import perf_counter_ns

STEPS = (
    "verify_bd114_digests", "run_pinned_sqlite3_query", "quarantine_ttpt_issues",
    "compute_verdict", "register_and_record_gate", "write_bet5_adr", "dry_rerun_determinism",
)
CLOSE = datetime(2026, 1, 1, tzinfo=timezone.utc)
WINDOW = timedelta(days=14)
# Synthetic keys for the 19/20/21-county grid and the Louisiana control.
# The real gate needs the county roster for its admitted release.
FIXTURE_COUNTIES = {48: range(1, 22), 22: (85,)}
BAD_COUNTIES = {"missing-county": None, "county-alias": "001", "unlisted-county": 85}
CASES = (
    "half", "pending", "high-pending", "both-high", "both-pending", "suspended",
    "short-county", "short-pair", "duplicate", "conflict", "wrong-state",
    "wrong-edition", "stale-evalid", "missing-receipt", "bad-digest", "changed-vintage",
    "backfill", "la-short", *BAD_COUNTIES,
)
# Validate before deduplicating visits. SQL DISTINCT can hide a malformed
# REAL county when an otherwise identical INTEGER row is read first.
SCOPE = """
FROM conditions WHERE evalid = ? AND state IN (48,22) AND planted = 1 AND kind = 161
AND year BETWEEN 2015 AND 2025 AND trim(plot) <> '' AND trim(prev) <> ''
"""
# Quarantine consumes exactly these eight columns. Keep the interval check
# on the database side so that both consumers see the same visit population.
QUERY = """
SELECT state, trim(plot), trim(prev), county, year, east, west, label
""" + SCOPE + """
AND typeof(remper) = 'integer' AND remper > 0
ORDER BY 1, 2, 3, 4, 5, 6, 7, 8
"""


class Block(Exception):
    """Only constant, public reason codes may leave this driver."""


def digest(value):
    if not isinstance(value, bytes):
        value = json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
    return sha256(value).hexdigest()


def conditions(counties=20, pairs=200):
    for i in range(pairs):
        county = i % counties + 1
        yield (48, f"plot-{i}", f"prior-{i}", county, 2015 + i % 11, county <= 15,
               False, "TX", "fixture-grow", 1, 161, 5000)
    yield (22, "plot-0", "prior-0", 85, 2020, False, True, "LA", "fixture-grow", 1, 161, 5000)


def snapshot(rows):
    with closing(sqlite3.connect(":memory:")) as db:
        db.execute("CREATE TABLE conditions(state,plot,prev,county,year,east,west,label,"
                   "evalid,planted,kind,remper)")
        db.executemany("INSERT INTO conditions VALUES (?,?,?,?,?,?,?,?,?,?,?,?)", rows)
        db.commit()
        return db.serialize()


def query_rows(db, evalid):
    # SQLite ranks text and binary cells above numeric zero, even the string "0".
    invalid = "SELECT 1 " + SCOPE + "AND typeof(remper) NOT IN ('integer','null') LIMIT 1"
    if db.execute(invalid, (evalid,)).fetchone():
        raise Block("invalid_interval")
    return db.execute(QUERY, (evalid,))


def eligible(raw, evalid):
    """Private visit identities stay inside the computation and its test oracle."""
    visits = {}
    regions = {}
    with closing(sqlite3.connect(":memory:")) as db:
        db.deserialize(raw)
        for state, plot, prev, county, year, east, west, label in query_rows(db, evalid):
            plot, prev = plot.strip(), prev.strip()
            if not plot or not prev:
                continue
            if plot == prev:
                raise Block("self_link")
            if label != {48: "TX", 22: "LA"}[state] or (east and state != 48) or (west and state != 22):
                raise Block("inconsistent_state")
            if type(county) is not int or county not in FIXTURE_COUNTIES[state]:
                raise Block("invalid_county")
            if (east not in (0, 1) or west not in (0, 1)
                    or regions.setdefault((state, county), (east, west)) != (east, west)):
                raise Block("conflicting_region")
            visit = prev, county, year, east, west
            if visits.setdefault((state, plot), visit) != visit:
                raise Block("conflicting_visit")
    return visits


def summarize(visits):
    result = {}
    for name in ("tx", "east_tx", "west_la"):
        counties = []
        for (state, _), (_, county, _, east, west) in visits.items():
            if {"tx": state == 48, "east_tx": east, "west_la": west}[name]:
                counties.append(county)
        result[name] = [len(set(counties)), len(counties)]
    return result


def classify(tokens):
    if tokens in ("pending", "suspended"):
        return tokens, None
    if not isinstance(tokens, str) or set(tokens) - set("ER*N"):
        raise Block("unknown_quantity_token")
    cells = Counter(tokens)
    redacted = cells["R"] + cells["*"]
    if not cells:
        return "unknown", 0
    return ("high" if 2 * redacted > len(tokens) else "usable"), len(tokens)


def prices(expected, history, cut):
    if len(expected) < 2 or len(set(expected)) != len(expected) or any(not k.strip() for k in expected):
        raise Block("invalid_calendar")
    selected = []
    for issue in expected[-2:]:
        visible = [r for r in history if r["issue"] == issue and r["published"] <= cut]
        if not visible:
            raise Block("missing_expected_issue")
        latest = max(r["published"] for r in visible)
        matches = [r for r in visible if r["published"] == latest]
        if len(matches) != 1:
            raise Block("ambiguous_revision")
        row = matches[0]
        if digest(row["tokens"]) != row["sha256"]:
            raise Block("issue_digest")
        selected.append(classify(row["tokens"]))
    return selected


def decision(counts, issues, la_floor):
    def short(name, floor):
        return any(n < need for n, need in zip(counts[name], floor, strict=True))

    tx_fail = short("tx", (20, 200))
    la_fail = la_floor is not None and short("west_la", la_floor)
    states = [s for s, _ in issues]
    freeze = "suspended" in states or states == ["high", "high"]
    result = "fail" if tx_fail or la_fail or freeze else "pass" if "usable" in states else "pending"
    return dict(result=result, la="untested" if la_floor is None else "short" if la_fail else "met",
                geography_fallback="pool" if tx_fail else "east_tx" if la_fail else None,
                freeze_replay=freeze)


def fixture(case):
    short = case in ("short-county", "conflict") or case in BAD_COUNTIES
    rows = list(conditions(19 if short else 20,
                           199 if case == "short-pair" else 200))
    if case in BAD_COUNTIES:
        rows[0] = (*rows[0][:3], BAD_COUNTIES[case], *rows[0][4:])
    if case == "duplicate":
        rows.append(rows[0])
    if case == "conflict":
        rows.append((*rows[0][:3], 20, *rows[0][4:]))
    if case == "wrong-state":
        rows[0] = (*rows[0][:7], "LA", *rows[0][8:])
    raw = snapshot(rows)
    pin = dict(snapshot=digest(raw), vintage="fixture-v1", cut=0, evalid="fixture-grow",
               sql=digest(QUERY.encode()), sqlite=sqlite3.sqlite_version)
    receipt = dict(pin, edition="NSVB-2023-09")
    for name, key, value in (("wrong-edition", "edition", "prior"),
                             ("stale-evalid", "evalid", "other"),
                             ("bad-digest", "snapshot", "0" * 64),
                             ("changed-vintage", "vintage", "fixture-v2")):
        if case == name:
            receipt[key] = value
    tokens = {"pending": ("*N", "pending"), "high-pending": ("****E", "pending"),
              "both-high": ("RRE", "**N"), "both-pending": ("pending", "pending"),
              "suspended": ("EE", "suspended")}.get(case, ("*N", "RRE"))
    expected = ["nov", "jan"]
    history = [dict(issue=k, published=0, tokens=t, sha256=digest(t))
               for k, t in zip(expected, tokens, strict=True)]
    if case == "backfill":
        history.append(dict(issue="nov", published=1, tokens="RR", sha256=digest("RR")))
    return raw, dict(pin=pin, receipt=None if case == "missing-receipt" else receipt,
                     expected=expected, history=history, la=[2, 2] if case == "la-short" else None)


def rehearse(case, elapsed, expect=None, *, witness=None):
    raw, data = fixture(case)
    pin = data["pin"]
    origin = CLOSE if witness is None else datetime.fromtimestamp(witness["origin"][0], timezone.utc)
    now = origin + timedelta(seconds=elapsed)
    remaining = int(WINDOW.total_seconds()) - elapsed
    input_hash = digest([data, origin.isoformat() if witness is None else witness, elapsed])
    blocked = None
    diagnostic = {}
    for index, step in enumerate(STEPS):
        start = perf_counter_ns()
        observed = {}
        wanted = ("matching_receipts", "unique_visits", "expected_window",
                  expect or "determinate", "disabled", "disabled", "identical")[index]
        status = "checked"
        if blocked:
            status = "skipped"
        else:
            try:
                if index == 0:
                    if witness is not None and witness["identity"]["mirror"] != digest(raw):
                        raise Block("wrong_subexit")
                    receipt = data["receipt"]
                    if receipt is None:
                        raise Block("missing_bd179_receipt")
                    if pin["snapshot"] != digest(raw) or pin["sql"] != digest(QUERY.encode()):
                        raise Block("snapshot_or_query_digest")
                    for key, value in dict(pin, edition="NSVB-2023-09").items():
                        if receipt.get(key) != value:
                            raise Block("receipt_" + key)
                    observed = pin
                elif index == 1:
                    counts = summarize(eligible(raw, pin["evalid"]))
                    observed = counts
                elif index == 2:
                    issues = prices(data["expected"], data["history"], pin["cut"])
                    observed = dict(states=[x[0] for x in issues], denominators=[x[1] for x in issues])
                elif index == 3:
                    diagnostic = decision(counts, issues, data["la"])
                    observed = diagnostic
                    if witness is None and remaining < 0:
                        raise Block("past_fixture_deadline")
                    if expect and diagnostic["result"] != expect:
                        raise Block("oracle_mismatch")
                    if diagnostic["result"] == "pending":
                        raise Block("insufficient_ttpt")
                elif index in (4, 5):
                    status = "disabled"
                    observed = dict(writes=0)
                else:
                    again = summarize(eligible(raw, pin["evalid"]))
                    window = prices(data["expected"], data["history"], pin["cut"])
                    original = digest([counts, issues, diagnostic])
                    replay = digest([again, window, decision(again, window, data["la"])])
                    if original != replay:
                        raise Block("changed_replay")
                    observed = dict(diagnostic_sha256=original)
            except Block as exc:
                blocked = str(exc)
                status = "blocked"
        yield dict(ts=now.isoformat(), fixture=True, case=case, bead="BD-331", step=step,
                   input_sha256=input_hash, expected=wanted, observed=observed, verdict=status,
                   elapsed_s=elapsed, remaining_s=remaining, duration_ns=perf_counter_ns() - start,
                   first_block=blocked, exit_code=8 if blocked else 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--case", choices=CASES, default="half")
    parser.add_argument("--elapsed-seconds", type=int, default=0)
    parser.add_argument("--expect", choices=("pass", "fail", "pending"))
    args = parser.parse_args()
    if not 0 <= args.elapsed_seconds <= 2**31 - 1:
        parser.error("elapsed seconds outside the fixture range")
    for row in rehearse(args.case, args.elapsed_seconds, args.expect):
        print(json.dumps(row, sort_keys=True), flush=True)
    return row["exit_code"]


if __name__ == "__main__":
    sys.exit(main())
