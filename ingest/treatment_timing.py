"""Compare LCMS observations around the recorded completion of FACTS activities.

One observation per activity ID per year. Repeated signals describe the same
record, without implying that the same pixels changed or that work caused it.
"""
import argparse
from collections import defaultdict
import csv
from dataclasses import dataclass
from datetime import date
import hashlib
import io
from pathlib import Path
import re
import sys


CLEARCUTS = {"Stand Clearcut (EA/RH/FH)", "Stand Clearcut (w/ leave trees) (EA/RH/FH)"}
WINDOW = ("before", "completion", "after")


@dataclass(frozen=True)
class Sample:
    pixels: int
    removal: int

    @property
    def half(self):
        return 2 * self.removal >= self.pixels


@dataclass(frozen=True)
class Event:
    key: str
    activity: str
    completed: date
    samples: tuple

    @property
    def group(self):
        return "Stand clearcut" if self.activity in CLEARCUTS else self.activity


def count(text):
    if not re.fullmatch("[0-9]+", text):
        raise ValueError("Expected an unsigned pixel count")
    return int(text)


def observation(row, year):
    total = row.get(f"{year}_pixels", "")
    removed = row.get(f"{year}_removal_pixels", "")
    if total == removed == "":
        return None
    n = count(total)
    if n == 0 and removed in ("", "0"):
        return None
    k = count(removed)
    if n == 0 or k > n:
        raise ValueError("Removal inconsistent with pixel support")
    return Sample(n, k)


def read(data, expected=None):
    """Validate the entire CSV before selecting calendar completion cohorts."""
    if expected is not None and hashlib.sha256(data).hexdigest() != expected:
        raise ValueError("Treatment CSV SHA-256 mismatch")
    rows = csv.DictReader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True)
    fields = rows.fieldnames or []
    if not {"activity_cn", "activity", "completed"} <= set(fields):
        raise ValueError("Missing activity ID, name or date")
    if len(set(fields)) != len(fields) or "" in fields:
        raise ValueError("Duplicate or empty header")
    years = {int(k[:4]) for k in fields if re.fullmatch("[1-9][0-9]{3}_pixels", k)}
    removed = {int(k[:4]) for k in fields if re.fullmatch("[1-9][0-9]{3}_removal_pixels", k)}
    if not years or years != removed:
        raise ValueError("Expected paired LCMS support and removal columns")
    events = []
    seen = set()
    for row in rows:
        try:
            if None in row or None in row.values():
                raise ValueError("Wrong column count")
            key, name = row["activity_cn"], row["activity"]
            if not re.fullmatch(r"(?:AC)?[0-9]+", key) or key in seen:
                raise ValueError("Invalid or duplicate activity ID")
            seen.add(key)
            if not re.fullmatch(r"[A-Za-z][\x20-\x7e]*", name) or name != name.strip():
                raise ValueError("Invalid activity name")
            completed = date.fromisoformat(row["completed"])
            if completed.isoformat() != row["completed"]:
                raise ValueError("Expected YYYY-MM-DD")
            annual = {y: observation(row, y) for y in sorted(years)}
            if completed.year in years:
                samples = tuple(annual.get(completed.year + offset) for offset in (-1, 0, 1))
                events.append(Event(key, name, completed, samples))
        except ValueError as exc:
            raise ValueError(f"Line {rows.line_num}, {exc}") from exc
    if not events:
        raise ValueError("No completions in the supplied observation years")
    return sorted(events, key=lambda x: x.key)


def details(events):
    for event in events:
        row = dict(activity_cn=event.key, activity=event.activity, completed=event.completed)
        for label, sample in zip(WINDOW, event.samples):
            row[label + "_pixels"] = sample.pixels if sample else None
            row[label + "_removal_pixels"] = sample.removal if sample else None
            row[label + "_half"] = int(sample.half) if sample else None
        yield row


def summary(events, pooled=False):
    groups = defaultdict(list)
    for event in events:
        year = "All" if pooled else event.completed.year
        groups[year, event.group].append(event.samples)
    for (year, name), group in sorted(groups.items()):
        row = dict(completion_year=year, activity_group=name, records=len(group))
        for i, label in enumerate(WINDOW):
            supported = [s[i] for s in group if s[i]]
            row[label + "_supported"] = len(supported)
            row[label + "_any"] = sum(s.removal > 0 for s in supported) if supported else None
            row[label + "_half"] = sum(s.half for s in supported) if supported else None

        # A late signal is new only relative to the completion-year signal.
        # Compare the same records on both sides, even in pooled cohorts.
        for i, label in ((0, "before"), (2, "after")):
            pairs = [(s[1].half, s[i].half) for s in group if s[1] and s[i]]
            row[label + "_pairs"] = len(pairs)
            for a, b, outcome in ((1, 0, "completion_only"), (0, 1, "adjacent_only"),
                                  (1, 1, "both"), (0, 0, "neither")):
                row[f"{label}_{outcome}"] = pairs.count((a, b)) if pairs else None
        complete = [s for s in group if all(s)]
        row["three_year_support"] = len(complete)
        for n in range(4):
            row[f"half_in_{n}_years"] = (
                sum(sum(v.half for v in s) == n for s in complete) if complete else None
            )
        yield row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("treatments", type=Path)
    parser.add_argument("--sha256", help="Require this exact input digest before producing output")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--records", action="store_true", help="One row per in-window activity")
    mode.add_argument("--pooled", action="store_true", help="Pool completion years by activity")
    args = parser.parse_args()
    try:
        events = read(args.treatments.read_bytes(), args.sha256)
    except (OSError, ValueError, csv.Error) as exc:
        parser.error(str(exc))
    rows = list(details(events) if args.records else summary(events, args.pooled))
    writer = csv.DictWriter(sys.stdout, fieldnames=list(rows[0]), lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)


if __name__ == "__main__":
    main()
