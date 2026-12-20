"""Count unique LCMS locations across the 2023–25 treatment snapshot.

The input comes from the USB grid_history.py replay. A row-major cell ID is
meaningful only within that exact grid. Class 0 denotes absent support.
Annual hits are class 9. The three bits in a history run from 2023 to 2025.
"""
import argparse
from collections import Counter, defaultdict
import csv
import hashlib
import io
import json
from pathlib import Path
import sys

# -I deliberately excludes the script directory from the initial search path.
if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parent))
import treatment_timing as timing


YEARS = (2023, 2024, 2025)
GRID_PIN = "8c9d2549b36688a73b75060a595bceebd2f634788a2b12c67181d47f45f118b9"
TREATMENT_PIN = "fdecf837a0e10d663839d43e8189bd280ff1d3aac7bb650d3186e82e912d6254"


def unique(items):
    result = dict(items)
    if len(result) != len(items):
        raise ValueError("Duplicate grid field or activity")
    return result


def load(data, treatments, grid_pin=GRID_PIN, table_pin=TREATMENT_PIN):
    if hashlib.sha256(data).hexdigest() != grid_pin:
        raise ValueError("Unexpected grid digest")
    dated = timing.read(treatments, table_pin)
    table = {r["activity_cn"]: r for r in
             csv.DictReader(io.StringIO(treatments.decode("utf-8-sig"), newline=""))}
    payload = json.loads(data, object_pairs_hook=unique)
    if not isinstance(payload, dict) or payload.get("years") != list(YEARS):
        raise ValueError("Expected 2023, 2024 and 2025 in order")
    grid = payload.get("grid")
    records = payload.get("records")
    if not isinstance(records, dict) or records.keys() != table.keys():
        raise ValueError("Activity rosters disagree")
    if not isinstance(grid, dict) or not all(type(grid.get(k)) is int and grid[k] > 0
                                             for k in ("width", "height")):
        raise ValueError("Expected positive grid dimensions")
    size = grid["width"] * grid["height"]
    cells = {}
    for key, rows in records.items():
        if not isinstance(rows, list) or not rows:
            raise ValueError("Missing cell locations")
        previous = -1
        for row in rows:
            if (not isinstance(row, list) or len(row) != 4 or not all(type(x) is int for x in row)
                    or not previous < row[0] < size or any(not 0 <= x <= 15 for x in row[1:])):
                raise ValueError("Invalid or unordered location or class")
            previous = row[0]
            history = tuple(row[1:])
            if cells.setdefault(previous, history) != history:
                raise ValueError("Conflicting LCMS classes at one location")
        for i, year in enumerate(YEARS, 1):
            n = sum(r[i] != 0 for r in rows)
            k = sum(r[i] == 9 for r in rows)
            if timing.observation(table[key], year) != (timing.Sample(n, k) if n else None):
                raise ValueError(f"Annual marginal differs for {year} at {key}")
    return records, dated


def counts(records, keys):
    """Deduplicate across activity IDs before measuring the intersection."""
    locations = {}
    shared = set()
    observations = 0
    for key in keys:
        for row in records[key]:
            observations += 1
            if row[0] in locations:
                shared.add(row[0])
            locations[row[0]] = row
    out = dict(records=len(keys), observations=observations, distinct=len(locations),
               shared=len(shared))
    histories = Counter()
    for _, a, b, c in locations.values():
        if a and b and c:
            histories[4 * (a == 9) + 2 * (b == 9) + (c == 9)] += 1
    out["all_year_support"] = sum(histories.values())
    for i in range(8):
        out[f"cells_{i:03b}"] = histories[i] if histories else None
    for i, j in ((1, 2), (2, 3)):
        pair = f"{YEARS[i-1]}_{YEARS[j-1]}"
        supported = first = second = both = 0
        for row in locations.values():
            if row[i] and row[j]:
                supported += 1
                first += row[i] == 9
                second += row[j] == 9
                both += row[i] == row[j] == 9
        out[pair + "_support"] = supported
        out[pair + "_first_only"] = first - both if supported else None
        out[pair + "_second_only"] = second - both if supported else None
        out[pair + "_both"] = both if supported else None
        out[pair + "_either"] = first + second - both if supported else None
    return out


def groups(records, dated):
    yield "All recorded activities", sorted(records)
    yield "Completed 2023-25", [r.key for r in dated]
    cohorts = defaultdict(list)
    for r in dated:
        cohorts[r.completed.year].append(r)
    for year, events in sorted(cohorts.items()):
        yield f"{year} all", [e.key for e in events]
        for group in sorted({e.group for e in events}):
            sample = [e for e in events if e.group == group]
            yield f"{year} {group}", [e.key for e in sample]
            repeated = [e.key for e in sample if all(s and s.half for s in e.samples[1:])]
            if repeated:
                yield f"{year} {group} half in completion and following year", repeated


def report(records, dated, by_record=False):
    if by_record:
        for key in sorted(records):
            yield dict(activity_cn=key, **counts(records, [key]))
    else:
        for label, keys in groups(records, dated):
            yield dict(cohort=label, **counts(records, keys))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="Mounted national snapshot directory")
    parser.add_argument("--records", action="store_true", help="One row per FACTS activity")
    args = parser.parse_args()
    try:
        records, dated = load((args.directory / "results/annual-cells.json").read_bytes(),
                              (args.directory / "treatments.csv").read_bytes())
    except (OSError, ValueError, csv.Error) as exc:
        parser.error(str(exc))
    rows = list(report(records, dated, args.records))
    writer = csv.DictWriter(sys.stdout, fieldnames=list(rows[0]), lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)


if __name__ == "__main__":
    main()
