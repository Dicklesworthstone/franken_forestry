#!/usr/bin/env python3
"""Read-only M0 inventory, Python 3.11+. A successful read does not certify a gate.

The exit roster includes work that is invisible to "xtask gate closure" until
a run slot is registered. Only xtask can verify the records and assess closure.
"""
import csv
import json
import sys
import tomllib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Registry kind describes the operation, not all files it can touch. Keep
# these exceptions visible even on a machine without a configured CAS.
INGEST_LEAVES = (
    "data corpus audit", "data corpus build", "data license-check", "data mirror",
    "data notice", "data quarantine", "data resolver snapshot", "data verify",
)
OUTPUT_FILES = {
    "data notice": ["<out>/NOTICE.txt", "<out>/attribution.json"],
    "data corpus build": ["<out>"],
}


def index(rows, key):
    result = {}
    for row in rows:
        name = row[key]
        if not isinstance(name, str) or not name.strip() or name in result:
            raise ValueError(f"missing or duplicate {key} {name!r}")
        result[name] = row
    return result


def table(path, key):
    with path.open("rb") as stream:
        return tomllib.load(stream).get(key, [])


def m0(rows):
    return (row for row in rows if row["milestone"] == "M0")


def commands(root):
    registry = index(m0(table(root / "registries/verbs.toml", "verb")), "name")
    placement_path = root / "crates/fforest-cli/src/verbs/placement.toml"
    placements = index(m0(table(placement_path, "verb")), "name")
    if not registry or registry.keys() != placements.keys():
        raise ValueError(f"M0 verb placement mismatch {sorted(registry.keys() ^ placements.keys())}")
    dispatch = {}
    locked = []
    for name, row in registry.items():
        built = placements[name]["built"]
        if not isinstance(built, list) or len(set(built)) != len(built):
            raise ValueError(f"invalid placement for {name!r}")
        if built == ["locked-name"]:
            locked.append(name)
        elif "dispatch" in built and "locked-name" not in built:
            dispatch[name] = row["kind"]
        else:
            raise ValueError(f"unexpected placement for {name!r}: {built}")
    return {
        "registered": len(registry),
        "dispatch": len(dispatch),
        "families": Counter(name.split()[0] for name in dispatch),
        "kinds": Counter(dispatch.values()),
        "review_before_use": {k: v for k, v in dispatch.items() if v not in ("read", "explain")},
        "known_ingest_effects": {
            "output_files": {k: v for k, v in OUTPUT_FILES.items() if k in dispatch},
            "may_retain_result_in_FFOREST_STORE": [k for k in INGEST_LEAVES if k in dispatch],
        },
        "locked": sorted(locked),
    }


def gate_rows(root):
    with (root / "planning/beads/gate_beads.tsv").open(encoding="utf-8", newline="") as stream:
        roster = index(m0(csv.DictReader(stream, delimiter="\t")), "gate")
    if not roster:
        raise ValueError("empty M0 exit roster")
    definitions = index(table(root / "registries/gates.toml", "gate"), "id")
    result = {}
    for gate, row in roster.items():
        definition = definitions.get(gate)
        slots = index(m0(definition.get("runs", [])), "scope") if definition else {}
        runs = {scope: {} for scope in slots}
        for path in sorted((root / "docs/delivery/gates" / gate).glob("*.json")):
            record = json.loads(path.read_bytes())
            if record["milestone"] != "M0":
                continue
            if (record["gate"], record["bead"]) != (gate, row["bead"]) or record["scope"] not in runs:
                raise ValueError(f"record outside its M0 slot: {path}")
            history = runs[record["scope"]]
            n = record["run"]
            if type(n) is not int or n < 1 or n in history:
                raise ValueError(f"invalid or duplicate run {n!r}: {path}")
            history[n] = {key: record[key] for key in ("run", "commit", "verdict")}
            history[n]["file"] = path.name
        result[gate] = {
            "bead": row["bead"],
            "defined": definition is not None,
            "latest_export_by_scope": {
                scope: history[max(history)] if history else None for scope, history in runs.items()
            },
        }
    return result


def inventory(root):
    gates = gate_rows(root)
    slots = [record for row in gates.values() for record in row["latest_export_by_scope"].values()]
    return {
        "scope": "M0 inventory only. Exports are unverified. Dispatch is static placement.",
        "counts": {
            "planned_gates": len(gates),
            "defined_gates": sum(row["defined"] for row in gates.values()),
            "gates_with_slots": sum(bool(row["latest_export_by_scope"]) for row in gates.values()),
            "registered_slots": len(slots),
            "slots_with_exports": sum(record is not None for record in slots),
        },
        "gates": gates,
        "commands": commands(root),
    }


if __name__ == "__main__":
    try:
        print(json.dumps(inventory(ROOT), sort_keys=True, indent=2))
    except (OSError, KeyError, TypeError, ValueError, csv.Error) as error:
        sys.exit(f"cannot read M0 inventory: {error}")
