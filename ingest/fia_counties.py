"""Join public FIA county estimates for screening. No plot data or network access."""

import argparse
import csv
import json
import math
from pathlib import Path
import re
import sys


WOOD = "merchantable bole wood volume of growing-stock trees (at least 5 inches d.b.h.), in cubic feet, on timberland"
MEASURES = {
    "0003 Area of timberland, in acres": "acres",
    "0018 Net " + WOOD: "volume_ft3",
    "0208 Average annual net growth of " + WOOD: "growth_ft3_yr",
    "0232 Average annual removals of " + WOOD: "removals_ft3_yr",
}
OWNERS = {"\x600001 Public": "public", "\x600002 Private": "private",
          "\x600003 Not available": "unavailable", "\x600004 Unknown": "unknown"}
FLOWS = {"growth_ft3_yr", "removals_ft3_yr"}
SUFFIXES = ("", "_se", "_se_pct", "_plots")
GROUPS = [("GRP1", "County code and name"), ("GRP2", "Ownership group - Major")]


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("Duplicate key or estimate")
        result[key] = value
    return result


def metadata(meta):
    groups = [(g["GRPID"], g["LABEL_VAR"]) for g in meta["grpMeta"]]
    if (groups != GROUPS or any(g["GRPTIME"] != "CURRENT" for g in meta["grpMeta"])
            or meta["FIAorRPA"] != "FIADEF" or meta["dataRetrieved"] is not True
            or meta["spatialFilter"] != "" or meta["strFilter"] != ""
            or meta["warnings"] != [] or meta["grmRatioWarning"] is not False
            or not re.fullmatch(r"FIADB_[a-zA-Z0-9._-]+", meta["dbVersion"])):
        raise ValueError("Expected an unfiltered current FIA county/ownership report without warnings")
    by_state = {}
    for label in meta["evalGrps"]:
        name, code = label.rsplit(" ", 1)
        if (not re.fullmatch(r"[0-9]{6}", code) or not name or not name[0].isalpha()
                or code[:2] in by_state):
            raise ValueError("Expected one evaluation per state")
        by_state[code[:2]] = (code, name)
    if not by_state or sorted(by_state) != sorted(meta["stateCd"]):
        raise ValueError("State list does not match evaluations")
    return MEASURES[meta["numEstDesc"]], by_state


def measurement(row, metric):
    value, se, percent, plots = (row[k] for k in ("ESTIMATE", "SE", "SE_PERCENT", "PLOT_COUNT"))
    if (any(type(x) not in (float, int) or not math.isfinite(x) for x in (value, se, percent, plots))
            or se < 0 or percent < 0 or plots != int(plots) or plots < 0
            or (not plots and any((value, se, percent)))
            or (value < 0 and metric != "growth_ft3_yr")
            or not math.isclose(abs(value) * percent, se * 100, abs_tol=1e-7)):
        raise ValueError("Invalid FIA estimate, sampling error or sample size")
    return value, se, percent, int(plots)


def reconcile(parts, total):
    # Only estimates are additive. A plot can contribute to both ownership groups.
    if not math.isclose(math.fsum(parts), total, rel_tol=1e-10, abs_tol=1e-5):
        raise ValueError("FIA estimates do not reconcile with the reported total")


def cells(report, metric):
    def read(row):
        return measurement(row, metric)

    detail = unique(((r["GRP1"], OWNERS[r["GRP2"]]), read(r)) for r in report["estimates"])
    counties = unique((r["GRP1"], read(r)) for r in report["subtotals"]["GRP1"])
    owners = unique((OWNERS[r["GRP2"]], read(r)) for r in report["subtotals"]["GRP2"])
    if (not detail or set(counties) != {c for c, _ in detail}
            or set(owners) != {o for _, o in detail}):
        raise ValueError("Missing or extra FIA subtotal")
    for owner, subtotal in owners.items():
        reconcile((m[0] for (_, o), m in detail.items() if o == owner), subtotal[0])
    total, = report["totals"]
    reconcile((m[0] for m in counties.values()), read(total)[0])
    for county, subtotal in counties.items():
        values = {o: detail[county, o] for o in owners if (county, o) in detail}
        reconcile((m[0] for m in values.values()), subtotal[0])
        # FIA flow reports pad the grid with all-zero cells having zero plots.
        if bool(subtotal[3]) != any(m[3] for m in values.values()):
            raise ValueError("Inconsistent county sample support")
        if subtotal[3]:
            yield county, {"all": subtotal, **values}


def join(reports):
    rows = {}
    covered = set()
    selected = None
    for report in reports:
        meta = report["metadata"]
        metric, groups = metadata(meta)
        if selected is None:
            if metric != "acres":
                raise ValueError("Supply area first")
            selected, version = groups, meta["dbVersion"]
        elif meta["dbVersion"] != version or not groups.items() <= selected.items():
            raise ValueError("Different FIADB versions or inventories")
        # Smaller regional queries may be needed for long-running flow reports.
        # Detect repeated states even if their supported counties are disjoint.
        scope = {(metric, state) for state in groups}
        if covered & scope:
            raise ValueError("Overlapping FIA reports for the same measure")
        covered.update(scope)
        seen = set()
        for label, values in cells(report, metric):
            fips, number, state, name = label.removeprefix("\x60").split(" ", 3)
            if (not re.fullmatch(r"[0-9]{5}", fips) or str(int(fips)) != number
                    or not re.fullmatch("[A-Z]{2}", state) or not name[0].isalpha()
                    or fips in seen or fips[:2] not in groups):
                raise ValueError("Invalid or duplicate FIA county")
            seen.add(fips)
            code, region = groups[fips[:2]]
            identity = dict(fia_fips=fips, state=state, county=name, evaluation=code,
                            region=region, fiadb=version)
            # Remeasured flows can have support even with no current timberland.
            if metric == "acres" or metric in FLOWS:
                rows.setdefault(fips, identity.copy())
            row = rows.get(fips, {})
            if not identity.items() <= row.items():
                raise ValueError("County absent or inconsistent in area report")
            for owner, data in values.items():
                if not data[3]:
                    continue
                if metric == "volume_ft3" and owner + "_acres" not in row:
                    raise ValueError("No area estimate for this ownership group")
                for suffix, value in zip(SUFFIXES, data):
                    row[owner + "_" + metric + suffix] = value
    if not rows:
        raise ValueError("No supported estimates")
    return [rows[k] for k in sorted(rows)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", nargs="+", type=Path, help="FIADB-API NJSON, area first")
    args = parser.parse_args()
    try:
        rows = join(json.loads(p.read_bytes(), object_pairs_hook=unique) for p in args.reports)
    except (OSError, KeyError, ValueError, TypeError, IndexError, AttributeError, OverflowError) as exc:
        parser.error(f"Cannot join FIA reports ({exc})")
    # Empty fields mean no estimate. Never fill them with zero.
    fields = ["fia_fips", "state", "county", "evaluation", "region", "fiadb"]
    available = set().union(*(row.keys() for row in rows))
    for metric in MEASURES.values():
        for owner in ("all", *OWNERS.values()):
            key = owner + "_" + metric
            if key in available:
                fields.extend(key + suffix for suffix in SUFFIXES)
    writer = csv.DictWriter(sys.stdout, fieldnames=fields, lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)


if __name__ == "__main__":
    main()
