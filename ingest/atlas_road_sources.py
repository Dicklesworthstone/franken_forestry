"""Re-read the archived EPA ECHO source behind the two-state destination screen."""
import argparse
from collections import Counter
import csv
import io
from pathlib import Path
import re
import sys
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_verify import checked, require, sha
from atlas_verify_inspect import ROADS

INVENTORY = "ebd11d727deb9dbf2cd3c1986b76e952f0ca916628ed776603293d67aa34e9d1"
CODES = {"LA": "22", "TX": "48"}
ECHO = "raw/echo_exporter.zip"
WOOD = re.compile(r"\b(?:321113|322110|321211|321212|321219)\b")


def sources(base):
    national = base/"national"
    manifest = checked(national/"sources.json", INVENTORY)["captures"]
    files = {k: checked(national/"results"/(k+".json"), v) for k, v in ROADS.items()}
    src = {}
    for name in [ECHO, *(f"raw/tl_2025_{c}_prisecroads.zip" for c in CODES.values())]:
        path = national/name
        item = manifest[name]
        require(path.stat().st_size == item["bytes"] and sha(path) == item["sha256"], "Changed "+name)
        src[name] = item
    return files, src


def candidates(facilities):
    return {k: (v[0], v[1], v[2]) for k, v in facilities.items()
            if v[0] in CODES and v[4] == "Y" and "321113" in v[3]}


def echo(rows):
    header = next(rows)
    fields = ["REGISTRY_ID", "FAC_STATE", "FAC_LONG", "FAC_LAT", "FAC_NAICS_CODES", "FAC_ACTIVE_FLAG"]
    require(all(header.count(f) == 1 for f in fields), "Unexpected ECHO fields")
    registry, state, lon, lat, naics, active = [header.index(f) for f in fields]
    sites, seen = {}, set()
    # Repeat IDs are excluded across all wood-related rows, including other
    # states, flags and codes. Retain only public IDs and coordinates.
    n = 0
    for row in rows:
        n += 1
        if not row or not WOOD.search(row[naics]):
            continue
        k = row[registry]
        if not k.isdecimal():
            continue
        if k in seen:
            sites.pop(k, None)
            continue
        seen.add(k)
        if row[state] not in CODES or row[active] != "Y" or "321113" not in WOOD.findall(row[naics]):
            continue
        try:
            x, y = float(row[lon]), float(row[lat])
        except ValueError:
            continue
        if -180 <= x <= -64 and 17 <= y <= 72:
            sites[k] = (row[state], x, y)
    return sites, n


def verify(base):
    files, inputs = sources(base)
    with zipfile.ZipFile(base/"national"/ECHO) as z, z.open("ECHO_EXPORTER.csv") as raw:
        with io.TextIOWrapper(raw, newline="", encoding="latin1") as f:
            sites, n = echo(csv.reader(f))
    counts = Counter(s for s, _, _ in sites.values())
    require(sites == candidates(files["facilities"]) and counts == {"LA": 31, "TX": 21},
            "Candidate registry differs from the archived source")
    print("EPA rows", n, "matching registry candidates", len(sites), dict(sorted(counts.items())))
    for name, r in inputs.items():
        print(name, r["bytes"], r["sha256"])
    print("Active flag and industry code only. No operational mill survey.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    verify(cli.parse_args().base)
