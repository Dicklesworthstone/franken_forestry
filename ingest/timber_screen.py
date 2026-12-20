"""Join county evidence from external GIS processing to an FIA priority list."""

import argparse
import csv
import json
import math
from pathlib import Path
import re
import sys


YEARS = (2023, 2024, 2025)
LAYERS = ("cells-FORTYPCD", "cells-STANDHT", "cells-VOLCFNET_L", "cells-own",
          "wesm", "PADUS-matches", "ME-matches", "roads", "destinations", "routes",
          *(f"cells-{y}" for y in YEARS))
SQ_M_PER_ACRE = 4046.8564224
FIA_MEASURES = ("all_acres", "all_volume_ft3", "all_growth_ft3_yr", "all_removals_ft3_yr")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def number(value):
    require(type(value) in (int, float) and math.isfinite(value) and value >= 0,
            "Expected a finite nonnegative measurement")
    return value


def count(value):
    require(type(value) is int and value >= 0, "Expected a nonnegative count")
    return value


def unique(pairs):
    row = dict(pairs)
    require(len(row) == len(pairs), "Duplicate JSON field")
    return row


def cells(layer, entry):
    n = count(entry["pixels"])
    require(0 < n <= count(entry["within"]), "Impossible raster support")
    require(math.isclose(number(entry["cell_m2"]), 900), "Expected a 30 m grid")
    if layer in ("cells-STANDHT", "cells-VOLCFNET_L"):
        return n, number(entry["mean"])
    hist = entry["counts"]
    require(isinstance(hist, dict), "Expected a histogram")
    require(sum(count(v) for v in hist.values()) == n, "Histogram does not reconcile")
    if layer == "cells-FORTYPCD":
        require(all(re.fullmatch("[1-9][0-9]{0,2}", k) for k in hist), "Invalid forest type")
        return n, max(hist, key=lambda k: (hist[k], -int(k)))
    limit = 8 if layer == "cells-own" else 15
    require(set(hist) <= {str(k) for k in range(1, limit + 1)}, "Unrecognized raster class")
    return n, hist


def observations(row, layers):
    code = row["fia_fips"]
    result = {k: row[k] for k in ("fia_fips", "state", "county", "evaluation")}
    # Preserve sampling errors and denominators alongside the FIA estimates.
    # Growth can be negative. Missing flow estimates must remain blank.
    for measure in FIA_MEASURES:
        for suffix in ("", "_se_pct", "_plots"):
            key = measure + suffix
            value = row.get(key, "")
            if key == "all_acres":
                require(value != "", "Missing timberland acreage")
            if value != "":
                if suffix == "_plots":
                    require(re.fullmatch("[0-9]+", value) and int(value) > 0, "Invalid plot count")
                elif key == "all_growth_ft3_yr":
                    require(math.isfinite(float(value)), "Invalid growth estimate")
                else:
                    number(float(value))
                if suffix:
                    require(row.get(measure), "Inventory support without an estimate")
            result[key] = value
    matched = row["matches_2024_code"]
    require(matched in ("True", "False"), "Missing 2024 boundary decision")
    result["matches_2024_code"] = matched
    for layer, entries in layers.items():
        if code not in entries:
            continue
        require(matched == "True", "Evidence attached to an unresolved county")
        data = entries[code]
        if layer.startswith("cells-"):
            require(code[:2] not in ("02", "15"), "CONUS raster outside its domain")
            n, value = cells(layer, data)
            if layer == "cells-FORTYPCD":
                result.update(treemap_type_pixels=n, treemap_modal_type=value)
            elif layer == "cells-STANDHT":
                result.update(treemap_height_pixels=n, treemap_mean_height_ft=value)
            elif layer == "cells-VOLCFNET_L":
                result.update(treemap_volume_pixels=n, treemap_mean_live_ft3_ac=value)
            elif layer == "cells-own":
                result["ownership_pixels"] = n
                for i, category in enumerate(("family", "corporate", "timo_reit", "other_private",
                                              "federal", "state", "local", "tribal"), 1):
                    result["modeled_" + category + "_pct"] = round(100 * value.get(str(i), 0) / n, 5)
            else:
                year = layer.split("-")[1]
                result[f"lcms_{year}_pixels"] = n
                for category, label in (("9", "tree_removal"), ("7", "wildfire"), ("14", "gain")):
                    # Labelled pixels on the landscape, not harvested timberland acres.
                    acres = value.get(category, 0) * data["cell_m2"] / SQ_M_PER_ACRE
                    result[f"lcms_{year}_{label}_ac"] = round(acres, 2)
        elif layer == "wesm":
            nodes, hits, high = (count(data[k]) for k in ("nodes", "covered", "ql012"))
            require(nodes and high <= hits <= nodes, "Impossible 3DEP sample counts")
            result.update(wesm_nodes=nodes, wesm_lidar_nodes=hits, wesm_ql012_nodes=high,
                          wesm_latest_collection_year=data["latest"])
        elif layer.endswith("-matches"):
            require(isinstance(data, list) and all(count(v) > 0 for v in data)
                    and len(set(data)) == len(data), "Invalid or repeated polygon ID")
            if layer == "ME-matches":
                require(code[:2] == "23", "Maine parcel evidence outside Maine")
                result["maine_parcels_ge250ac"] = len(data)
            else:
                result["padus_easements_ge1000ac"] = len(data)
        elif layer == "roads":
            result["primary_secondary_km"] = number(data["primary_secondary_km"])
            result["reference_to_road_km"] = number(data["to_state_network_km"])
        elif layer == "destinations":
            saws = count(data["sawmill_candidates"])
            total = count(data["active_registry_candidates"])
            require(saws <= total, "More sawmills than facilities")
            require(re.fullmatch("[0-9]+", data["nearest_sawmill_id"]), "Invalid nearest destination")
            result.update(echo_wood_candidates=total, echo_sawmill_candidates=saws,
                          nearest_sawmill_registry_id=data["nearest_sawmill_id"],
                          reference_to_sawmill_direct_km=number(data["direct_km"]))
        elif layer == "routes":
            km = number(data["network_km"])
            start = number(data["origin_gap_km"])
            end = number(data["mill_gap_km"])
            require(km > 0 and start <= 25 and end <= 10 and count(data["vertices"]) >= 2,
                    "Unsupported road path or excessive connector gap")
            require(re.fullmatch("[0-9]+", data["registry_id"]), "Invalid route destination")
            result.update(routed_sawmill_registry_id=data["registry_id"],
                          in_state_network_km=km, origin_gap_km=start, mill_gap_km=end)
    return result


def estimate_costs(rows, cost_per_mile, payload_tons):
    require(number(cost_per_mile) > 0 and number(payload_tons) > 0,
            "Supply positive truck cost and payload together")
    for row in rows:
        if "in_state_network_km" in row:
            # Same path back, one loaded leg. Never price straight-line gaps as roads.
            cost = 2 * row["in_state_network_km"] / 1.609344 * cost_per_mile / payload_tons
            row.update(assumed_usd_per_mile=cost_per_mile, assumed_payload_tons=payload_tons,
                       network_only_round_trip_usd_per_ton=round(number(cost), 2))


def join(areas, layers):
    require(layers and set(layers) <= set(LAYERS), "Missing or unknown layers")
    selected = {}
    for row in areas:
        code = row["fia_fips"]
        require(re.fullmatch("[0-9]{5}", code) and code not in selected, "Invalid or repeated FIA area")
        require(re.fullmatch(code[:2] + "[0-9]{4}", row["evaluation"]), "Inventory state mismatch")
        selected[code] = row
    for layer, entries in layers.items():
        require(isinstance(entries, dict) and entries.keys() <= selected.keys(),
                f"Unexpected county in {layer}")
    return [observations(row, layers) for row in selected.values()]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("areas", type=Path)
    parser.add_argument("evidence", type=Path)
    parser.add_argument("--usd-per-mile", type=float, help="Assumed cost per truck mile on both legs")
    parser.add_argument("--payload-tons", type=float, help="Assumed short tons on the loaded leg")
    args = parser.parse_args()
    try:
        layers = {}
        for layer in LAYERS:
            path = args.evidence / (layer + ".json")
            if path.is_file():
                layers[layer] = json.loads(path.read_bytes(), object_pairs_hook=unique)
        with args.areas.open(newline="", encoding="utf-8") as stream:
            reader = csv.DictReader(stream)
            require(reader.fieldnames and len(set(reader.fieldnames)) == len(reader.fieldnames),
                    "Missing or duplicate header")
            rows = join(reader, layers)
        require(rows, "No county rows")
        if args.usd_per_mile is not None or args.payload_tons is not None:
            require(layers.get("routes"), "Missing road paths for cost estimate")
            estimate_costs(rows, args.usd_per_mile, args.payload_tons)
    except (OSError, KeyError, ValueError, TypeError, AttributeError, OverflowError) as exc:
        parser.error(str(exc))
    fields = list(dict.fromkeys(k for row in rows for k in row))
    writer = csv.DictWriter(sys.stdout, fieldnames=fields, lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)


if __name__ == "__main__":
    main()
