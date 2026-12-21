"""Compile and verify the single current file:// atlas. No network access."""
import argparse
import base64
import csv
from hashlib import sha256
from html import escape
import json
import math
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_capture import digest
from atlas_audit_packets import LIMIT, inflate
from atlas_guide import Anchors, HERE, render, supporting_files
import atlas_source
from atlas_verify_aerial import CAMPAIGNS, Study, audit
from atlas_verify_area import FILES as AREA_FILES, RELEASE as AREA_RELEASE, regions
from atlas_verify_grids import RELEASE as GRID_RELEASE, inventory as grid_inventory, totals as grid_totals
from atlas_verify_pairs import (RELEASE as PAIRS_RELEASE, SAMPLES as SAMPLES_RELEASE,
                                inventory as pairs_inventory, sampled, view as pair_view)
from atlas_verify_repeated import RELEASE_PIN as REPEATED_RELEASE, view as overlap_view
from atlas_verify_structure import comparison_inventory
from atlas_verify_roads import view as trip_view
from atlas_verify import checked, grouped, index as table_by_id, inventories, products, table

PARTS = ("record", "map", "transect", "section", "history", "evidence", "comparison",
         "flights", "photo_map", "photos", "surveys", "selection", "change_plot", "exports", "site", "overlap",
         "trips", "national", "screen")
ASSETS = ("atlas_index.html.in", "atlas_style.css", *("atlas_"+k+".js" for k in PARTS))
SOURCES = (*ASSETS, "atlas_catalog.py", "atlas_guide.py", "atlas_source.py", "atlas_locator.py", "atlas_payload.py",
           "atlas_area.py", "atlas_area_geometry.py", "atlas_structure.py",
           "atlas_grid_membership.py", "atlas_verify_grids.py",
           "atlas_second_survey.py", "atlas_survey_pairs.py", "atlas_pair_sections.py", "atlas_verify_pairs.py",
           "atlas_naip.py", "atlas_naip_calendar.py", "atlas_naip_change.py", "atlas_naip_dates.py",
           "atlas_naip_images.py", "atlas_naip_plan.py", "atlas_naip_publish.py", "atlas_naip_summary.py",
           "atlas_naip_tiles.py", "atlas_naip_zones.py", "atlas_repeated.py", "atlas_audit_packets.py",
           "atlas_audit_comparisons.py", "atlas_naip_alignment.py", "atlas_audit_alignment.py",
           "atlas_verify_aerial.py", "atlas_verify_area.py", "atlas_verify_repeated.py",
           "atlas_verify_catalog.py", "atlas_verify_history.py", "atlas_verify_inspect.py",
           "atlas_verify_sections.py", "atlas_road_sources.py", "atlas_road_graph.py",
           "atlas_road_choices.py", "atlas_verify_roads.py",
           "atlas_verify_structure.py", "atlas_verify_terrain.py", "atlas_verify.py",
           "atlas_browser.mjs", "atlas_capture.py", "lidar_capture.py", "lidar_compare.py",
           "lidar_footprints.py", "lidar_points.py", "lidar_report.py", "lidar_sections.py",
           "lidar_sources.py", "lidar_surfaces.py", "lidar_terrain.py", "lidar_tiles.py",
           "treatment_history.py", "treatment_history_report.py", "treatment_overlap.py",
           "treatment_timing.py")
LOCATOR = "5aec94e7c1410893e24726cb8580b42236712929f3cfc21600319d7b38e1469c"
ACTIVITIES = "fdecf837a0e10d663839d43e8189bd280ff1d3aac7bb650d3186e82e912d6254"
ACTIVITY_CATALOG = "895f0831c9068f2145721ffd7398c6a516c13736fee8a52313fa315da9bcb3b0"
TRIP_RELEASE = "6a9dd3a7abc26f4e669bac60e28c3d8947918f951ad181230ecd42f852a5c979"
IMAGE_RELEASE = "47af65ca31419f049cdca53fc31d0d90d4daa798db75483c3469046366e16b55"
VIEW_RELEASE = "d19ae67ef3b2cfbff9babc08fe854d964fe9e74535cc1969e33e1525715bffe0"
ALIGNMENT_RELEASE = "55ea659c0a95a53ec2aa017190e54463800da282754ac1bc413e9b7a5370b2d2"
HOME = "4524870010602"
AERIAL = "structure/aerial/"
PHOTO_OUTPUTS = {"photos.csv", "aerial-contrasts.csv", "date-matches.csv", "aerial-summary.csv",
                 "alignment.csv", "alignment-summary.csv", "alignment.json",
                 "views.json", "images.json", "repeated.csv", "repeated.json"}
FILES = {
    "Field measurements": {
        "structure/field/structure.csv": "Activity summaries and uncertainty",
        "structure/field/native-grid.csv.gz": "3 m to 30 m crosswalk",
        "structure/field/height-profiles.csv": "Return classes and height bins",
        "structure/field/quality.csv": "Withheld terrain and DEM differences",
        "structure/field/surveys.csv": "Support by survey"
    },
    "Aerial photography · USDA NAIP": {
        AERIAL+"photos.csv": "Image dates, digital values and coverage",
        AERIAL+"flight-calendar.csv": "Acquisition days across each footprint",
        AERIAL+"aerial-contrasts.csv": "Interior and exterior changes by activity",
        AERIAL+"date-matches.csv": "Included and excluded date pairs",
        AERIAL+"aerial-summary.csv": "Equal-activity comparisons and district sensitivity",
        AERIAL+"alignment.csv": "Four 3 m offsets and common support",
        AERIAL+"alignment-summary.csv": "Sensitivity to image displacement by activity type",
        AERIAL+"alignment.json": "Displacement test receipt",
        AERIAL+"repeated.csv": "Same-day pixels in overlapping activity exports",
        AERIAL+"repeated.json": "Overlap counts and source digests",
        AERIAL+"views.json": "Photo and comparison file digests",
        AERIAL+"images.json": "Source GeoTIFF receipts",
        AERIAL+"windows.json": "Image objects and request windows",
        AERIAL+"calendar.json": "Date regions and acquisition metadata",
        AERIAL+"calendar.bin": "Compressed date and footprint masks",
        AERIAL+"zones.json": "Comparison regions and selected flights",
        AERIAL+"zones.bin": "Compressed comparison masks"
    },
    "Two survey work units": {
        "structure/second-survey/surveys.csv": "Both acquisitions and measured support",
        "structure/second-survey/comparisons.csv": "Counts and differences on common centers",
        "structure/second-survey/centers.csv.gz": "Both sets of 3 m measurements by location",
        "structure/second-survey/projects.csv": "Second work units and source totals",
        "structure/second-survey/selection.json": "Supplementary point tile traversal",
        "structure/second-survey/objects.csv.gz": "Public survey source receipts",
        "structure/second-survey/clips.csv.gz": "Clip memberships in the second surveys",
        "structure/second-survey/manifest.json": "Second survey file digests",
        "structure/second-survey/height-profiles.csv": "Second survey returns by height and class",
        "structure/second-survey/samples.json": "Second survey point sample digests"
    },
    "Area and overlap": {
        "structure/grid-membership.json": "Survey and image grid boundaries by activity",
        "structure/area/activities.csv": "Planned, reported, mapped and sampled acres",
        "structure/area/overlap.csv": "Intersecting activities and dates",
        "structure/area/multiplicity.csv": "Repeated ground by count of records",
        "structure/area/regions.csv.gz": "Regions with the same activity IDs",
        "structure/area/reporting-units.csv": "Administrative units and distinct ground",
        "structure/area/manifest.json": "Area inventory"
    },
    "Canopy and annual change": {
        "structure/field/structure-contrasts.csv": "Activity contrasts for six comparisons",
        "structure/field/structure-membership.csv.gz": "Location eligibility for each comparison",
        "structure/field/structure-bins.csv": "Matched terrain groups",
        "structure/field/structure-groups.csv": "Equal-activity results by type and survey timing",
        "structure/field/structure-comparison.json": "Comparison inventory"
    },
    "Annual change · 1985–2025": {
        "structure/history/activities.csv": "Completion and survey gaps",
        "structure/history/annual.csv": "Four zones by year",
        "structure/history/cohorts.csv": "Activity, year and district",
        "structure/history/profiles.csv": "Fixed follow-up panels",
        "structure/history/locations.csv": "Overlapping locations",
        "structure/history/subsequent.csv": "First subsequent classifications",
        "structure/history/cell-years.csv.gz": "Raw classes at 899,614 locations",
        "structure/history/membership.csv.gz": "Spatial membership and interior flags"
    },
    "National inventory and market screen": {
        "national/index.html": "Map of 629 reporting areas",
        "national/landscapes.csv": "Inventory and public layers",
        "national/state-coverage.csv": "Coverage by state",
        "us-timberland/atlas/index.html": "Supporting FIA inventory snapshot"
    },
    "Supporting comparisons · 2023–25 only": {
        "national/treatments.html": "Regional treatment map",
        "national/treatments.csv": "Activities, TreeMap and routes",
        "national/completion-cohorts.csv": "Completion cohorts",
        "national/overlap.html": "Repeated observations",
        "national/overlap-records.csv": "Record overlap counts",
        "national/overlap-cohorts.csv": "Overlap by activity",
        "national/timing-records.csv": "Timing by record",
        "national/timing-cohorts.csv": "Timing by activity",
        "national/timing-pooled.csv": "Pooled timing"
    },
    "Roads and candidate mills": {
        "structure/access/choices.csv": "Four trip choices by activity, with both gaps",
        "structure/access/sensitivity.csv": "Changes by state and district",
        "structure/access/distances.csv.gz": "Distances to every candidate, in metres",
        "structure/access/endpoints.csv": "Original positions and road vertices",
        "structure/access/separation.csv": "Distances between registry sites",
        "structure/access/paths.jsonl.gz": "Full path coordinates and display vertices",
        "structure/access/network.json": "Road inventory and verified distance counts",
        "structure/access/manifest.json": "Trip comparison digests"
    },
    "Sources and integrity": {
        "structure/field/measurements.json": "Measurement file digests",
        "structure/field/acquisition.json": "Point cloud inventory",
        "structure/field/objects.csv.gz": "Original 3DEP file receipts",
        "structure/field/projects.csv": "Survey source lists",
        "structure/field/clips.csv.gz": "Return ordinals by source tile",
        "structure/history/manifest.json": "Change tables and digests",
        "structure/change-sources.json": "LCMS archive receipts",
        "structure/elevation-sources.json": "DEM receipts",
        "national/sources.json": "National capture manifest",
        "us-timberland/atlas/sources.json": "FIA source manifest",
        "us-timberland/harvest/sources.json": "Activity polygons and sources"
    }
}


def sha(data):
    return sha256(data).hexdigest()


def json_bytes(obj):
    return json.dumps(obj, ensure_ascii=False, sort_keys=True, allow_nan=False,
                      separators=(",", ":")).encode()


def embed(obj):
    return json_bytes(obj).decode().replace("<", r"\u003c").replace(">", r"\u003e").replace("&", r"\u0026")


def validate(row, event, box):
    k = row["id"]
    if not isinstance(k, str) or not re.fullmatch(r"(?:AC)?[0-9]{1,24}", k):
        raise ValueError("Invalid activity ID")
    if (event["activity_cn"] != k or any(row[name] != event[name] for name in
                                        ("state", "completed", "activity", "district"))
            or row["routed"] != bool(event["registry_id"])
            or row["acres"] != float(event["reported_acres"])):
        raise ValueError(f"Different dated activity {k}")
    if not (box[0] < row["x"] < box[2] and box[1] < row["y"] < box[3]
            and row["phase"] in ("before", "after", "overlap")
            and all(re.fullmatch("[0-9a-f]{64}", row[name]) for name in ("script_sha256", "sha256"))):
        raise ValueError(f"Invalid locator or phase {k}")
    if (any(type(row[name]) is not int or row[name] < 0 for name in
            ("samples", "returns", "centers", "supported", "shared", "observed", "nearby"))
            or row["samples"] != min(row["returns"], 120000)
            or row["supported"] > row["centers"]
            or (row["height"] is None) != (row["supported"] == 0)
            or (row["removal"] is None) != (row["observed"] == 0)
            or (row["observed"] and (type(row["removal"]) is not int
                                     or not 0 <= row["removal"] <= row["observed"]))
            or (int(row["completed"][:4]) > 2025 and row["observed"])):
        raise ValueError(f"Inconsistent support {k}")


def check_script(path, row):
    data = path.read_bytes()
    start = b'window.fieldRecord("'+row["id"].encode()+b'","'
    if (len(data) != row["bytes"] or sha(data) != row["script_sha256"] or not data.startswith(start)
            or not data.endswith(b'");' + b'\n')):
        raise ValueError(f"Invalid script for {row['id']}")
    compressed = base64.b64decode(data[len(start):-4], validate=True)
    if sha(compressed) != row["sha256"]:
        raise ValueError(f"Changed packet for {row['id']}")
    return compressed


def selection_context(compressed, row, tif):
    """Expose the same primary comparison used in a record, without loading it in the finder."""
    data = inflate(compressed, LIMIT, 31)
    n = int.from_bytes(data[:4], "little")
    if n % 4 or not 0 < n < len(data)-4:
        raise ValueError("Invalid activity header")
    meta = json.loads(data[4:4+n])
    s, history = meta["summary"], meta["chronology"]
    p = meta["structure"]["variants"][0]
    key = row["id"]
    if (meta["version"] != 1 or not (meta["id"] == s["activity_cn"] == p["activity_cn"]
                                    == history["activity_cn"] == key)
            or p["method"] != "primary" or p["reason"] != row["comparison"]
            or p["survey_position"] != row["survey_position"] or s["geotiff_sha256"] != tif
            or s["median_cell_p95_m"] != row["height"] or s["supported"] != row["supported"]
            or int(history["footprint_completed_observed"] or 0) != row["observed"]
            or (not row["observed"] and history["footprint_completed_removal"] not in (None, "", 0, "0"))
            or (int(history["footprint_completed_removal"]) if row["observed"] else None) != row["removal"]):
        raise ValueError(f"Different measurement in the selection for {key}")
    row["contrast"] = [p["difference_height_m"], p["difference_cover_pp"]]
    row["surface_sha256"] = s["surfaces_sha256"]
    row["interior"] = s["core_centers"]
    for v in row["contrast"]:
        if ((v is None) != (p["reason"] != "ok")
                or (v is not None and (type(v) not in (int, float) or not math.isfinite(v)))):
            raise ValueError("Invalid primary canopy comparison")


def area_context(base, rows):
    folder = base/"structure/area"
    products(folder, checked(folder/"manifest.json", AREA_RELEASE), AREA_FILES)
    areas = table_by_id(folder/"activities.csv")
    grids = grid_inventory(base/"structure")["activities"]
    if areas.keys() != grids.keys():
        raise ValueError("Different grid and area rosters")
    parts = list(grouped(folder/"regions.csv.gz"))
    _, totals, _, _ = regions(parts, areas)
    links = {r["id"]: [] for r in rows}
    for pair in table(folder/"overlap.csv"):
        a, b = pair["activity_a"], pair["activity_b"]
        for k, peer in ((a, b), (b, a)):
            if k in links:
                links[k].append([peer, float(pair["overlap_ac"])])
    for row in rows:
        key = row["id"]
        a = areas[key]
        grid = grids[key]
        grid_totals(grid, row["centers"], row["interior"], int(a["centers_3m"]), row["surface_sha256"])
        if (a["completed"] != row["completed"] or a["activity"] != row["activity"]
                or float(a["reported_ac"]) != row["acres"]
                or len(links[key]) != int(a["overlap_records"])
                or not math.isclose(totals[key]["mapped_ac"], float(a["mapped_ac"]), abs_tol=1.e-7)):
            raise ValueError(f"Inconsistent polygon evidence for {key}")
        row["area"] = {k: a[k] for k in ("activity_unit_cn", "facts_id", "layer", "objectid",
                                          "fy_completed", "planned", "method", "activity_code")}
        for k in ("planned_ac", "mapped_ac", "shared_ac", "exclusive_ac", "unit_records", "parts", "holes",
                  "shared_earlier_ac", "shared_same_day_ac", "shared_later_ac", "mapped_over_reported",
                  "grid_1m_ac", "grid_3m_ac", "grid_30m_ac", "centers_1m", "centers_30m"):
            row["area"][k] = float(a[k])
        row["area"]["links"] = sorted(links[key], key=lambda r: (-r[1], r[0]))
        row["area"].update(centers_3m=grid["aerial"], aerial_interior=grid["aerial_interior"],
                           edits=grid["edits"], zone_sha256=grid["zone_sha256"])
    # One row per set of members. Retain all its ground when a filter
    # removes one member, but count it as repeated only within the filter.
    blocks = []
    for part in parts:
        keys = [key for key in part["members"].split("|") if key in links]
        if keys:
            blocks.append([float(part["mapped_ac"]), keys])
    return blocks


def pair_context(base, rows):
    root = base/"structure"
    registry = pairs_inventory(root, PAIRS_RELEASE)
    out = root/"second-survey"
    samples = sampled(out, table_by_id(out/"surveys.csv"), SAMPLES_RELEASE)
    if samples.keys() != registry["views"].keys():
        raise ValueError("Different second point roster")
    for row in rows:
        key = row["id"]
        if key not in registry["views"]:
            continue
        entry = registry["views"][key]
        meta, _ = pair_view(root/"second-survey/views"/(key+".js"), key, entry)
        left = meta["record"]
        full, core = meta["comparisons"]
        if (row["surface_sha256"] != left["primary_sha256"] or row["survey"] != left["primary_name"]
                or row["completed"] != left["completed"] or row["phase"] != left["primary_phase"]
                or row["supported"] != full["structure_primary_only"]+full["structure_both"]
                or row["centers"] != full["centers"] or row["interior"] != core["centers"]):
            raise ValueError(f"Different primary survey in work-unit comparison for {key}")
        points = samples[key]
        row["pair"] = dict(sha256=entry["packet_sha256"], extra=full["structure_second_only"],
                           both=full["structure_both"], point_sha256=points["packet_sha256"],
                           section_sha256=points["section_sha256"], samples=points["sampled"],
                           eligible=points["eligible"])


def flight_context(base, folder, rows, sample):
    """Bind every frame through its index. Only isolated tests may omit flights."""
    if sample and not (folder/"aerial").exists():
        return None
    study = Study(base, folder if sample else None,
                  alignment=not sample or (folder/"aerial/alignment.json").is_file())
    registry = study.registry
    if not sample and (registry["images"], study.pin, study.alignment_pin) != (
            IMAGE_RELEASE, VIEW_RELEASE, ALIGNMENT_RELEASE):
        raise ValueError("Different source images, display frames or displacement comparison")
    keys = registry["records"].keys()
    roster = {r["id"] for r in rows}
    if not keys <= roster or (not sample and keys != roster):
        raise ValueError("Flight and survey inventories differ")
    audit(study, files=True, verbose=not sample)
    for row in rows:
        key = row["id"]
        if key not in keys:
            continue
        cal = study.cal["records"][key]
        counts = study.zones["entries"][key]["counts"]
        if (cal["pixels"] != row["area"]["centers_1m"] or counts["inside"] != row["area"]["centers_3m"]
                or study.zones["entries"][key]["raster"]["sha256"] != row["area"]["zone_sha256"]):
            raise ValueError(f"Different aerial and survey support for {key}")
        days = [cal["campaigns"][str(y) if y < 2024 else "current"]["counts"]
                for y in CAMPAIGNS[row["state"]]]
        result, prior = (study.results[key][k] for k in ("primary", "prior"))
        item = registry["records"][key]
        row["flight"] = dict(sha256=item["packet_sha256"], reason=result["reason"], days=days,
                             contrast=float(result["contrast"]) if result["contrast"] else None,
                             inside=float(result["change_in"]) if result["change_in"] else None,
                             outside=float(result["change_out"]) if result["change_out"] else None,
                             matched=int(result["matched"]) if result["matched"] else None,
                             weight=int(result["weight"]) if result["weight"] else None,
                             prior=float(prior["contrast"]) if prior["contrast"] else None,
                             prior_reason=prior["reason"],
                             mixed=any(len(d) > 1 for d in days),
                             partial=any(int(p["valid"]) < cal["pixels"] for p in study.photos[key].values()))
        row["flight"]["alternatives"] = {
            method: dict(reason=r["reason"], value=float(r["contrast"]) if r["contrast"] else None)
            for method, r in study.results[key].items() if method not in ("primary", "prior")
        }
        if study.alignment:
            a = study.alignment[key]
            row["flight"]["shift"] = dict(
                reason=a["reason"],
                weight=int(a["weight"]) if a["weight"] else None,
                values=[float(a[k]) for k in ("center", "north", "east", "south", "west")]
                if a["reason"] == "ok" else None,
                maximum=float(a["max_change"]) if a["max_change"] else None,
                spans=None if not a["spans_zero"] else a["spans_zero"] == "True")
    return dict(assets=("aerial/" if sample else AERIAL)+"views/", records=len(keys),
                frames=8*len(keys), bytes=registry["frame_bytes"], views=study.pin,
                calendar=registry["calendar"], images=registry["images"], zones=registry["zones"],
                alignment=study.alignment_pin)


def inventory(base, folder, sample):
    catalog = (folder/"catalog.json").read_bytes()
    if not sample and sha(catalog) != ACTIVITY_CATALOG:
        raise ValueError("Different full survey catalog")
    fields = base/"structure/field"
    inventories(fields)
    comparison_inventory(fields)
    obj = json.loads(catalog)
    locator = (base/"structure/locator.json").read_bytes()
    events = base/"national/treatments.csv"
    if sha(locator) != LOCATOR or digest(events) != ACTIVITIES:
        raise ValueError("Different base inventory")
    geo = json.loads(locator)
    if obj["version"] != 1 or geo["grid"] != obj["grid"] or obj["change_sha256"] != digest(base/"structure/change.npz"):
        raise ValueError("Different grid or annual surface")
    with events.open(encoding="utf-8", newline="") as stream:
        rows = {r["activity_cn"]: r for r in csv.DictReader(stream)}
    keys = [r["id"] for r in obj["rows"]]
    if (not keys or keys != sorted(set(keys)) or not set(keys) <= rows.keys()
            or (not sample and (set(keys) != rows.keys() or len(keys) != 1357))):
        raise ValueError("Partial, duplicated or unknown activities")
    if {p.stem for p in folder.glob("*.js") if not p.name.startswith("._")} != set(keys):
        raise ValueError("Stale or missing activity scripts")
    geo.pop("grid")
    tiffs = {}
    for row in obj["rows"]:
        k = row["id"]
        validate(row, rows[k], geo["extent"])
        compressed = check_script(folder/(k+".js"), row)
        path = "structure/geotiff/"+k+".tif"
        if not (base/path).is_file():
            raise ValueError(f"Missing elevation raster {k}")
        tiffs[path] = digest(base/path)
        selection_context(compressed, row, tiffs[path])
    blocks = area_context(base, obj["rows"])
    pair_context(base, obj["rows"])
    aerial = flight_context(base, folder, obj["rows"], sample)
    repeated = None
    if not sample:
        repeated = overlap_view(base, REPEATED_RELEASE, aerial["images"], set(keys))
        aerial["repeated"] = repeated["sha256"]
        expected = {"structure-contrasts.csv", "structure-bins.csv", "structure-membership.csv.gz"}
        if obj["study_sha256"].keys() != expected:
            raise ValueError("Incomplete comparison tables")
        import gzip
        import hashlib
        for name, pin in obj["study_sha256"].items():
            opener = gzip.open if name.endswith(".gz") else open
            with opener(fields/name, "rb") as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != pin:
                    raise ValueError("Different rendered comparison table")
    return dict(obj, locator=geo, aerial=aerial, repeated=repeated, blocks=blocks,
                locator_sha256=LOCATOR, grid_sha256=GRID_RELEASE,
                catalog_sha256=sha(catalog), area_sha256=AREA_RELEASE, pairs_sha256=PAIRS_RELEASE,
                samples_sha256=SAMPLES_RELEASE, trips=trip_view(base/"structure/access", TRIP_RELEASE, set(keys)),
                home=HOME if HOME in keys else keys[0]), tiffs


def resources(base, folder, sample, prefix):
    def link(path, label):
        size = "CSV.GZ" if path.endswith(".csv.gz") else path.split(".")[-1].upper()
        return f'<a href="{escape(path)}">{escape(label)}<small>{size}</small></a>'

    items = [link("check-guide.html" if prefix else "guide.html", "Read the field guide")]
    items.append(link("check-source.zip" if prefix else "atlas-source.zip", "Atlas source, tests and cited files"))
    if not sample:
        items.append(link("check-replay.json" if prefix else "atlas.json",
                          "Test manifest" if prefix else "Current atlas manifest"))
    receipts = {}
    for title, paths in FILES.items():
        group = []
        for rel, name in paths.items():
            url, path = prefix+rel, base/rel
            if sample and rel.startswith(AERIAL) and path.name in PHOTO_OUTPUTS:
                url = "aerial/"+path.name
                path = folder/url
            if sample and not path.is_file():
                continue
            if not path.is_file() or not path.resolve().is_relative_to(base.resolve()) or not path.stat().st_size:
                raise ValueError(f"Unavailable supporting file {rel}")
            receipts[url] = dict(bytes=path.stat().st_size, sha256=digest(path))
            group.append(link(url, name))
        if group:
            items.append(f"<h3>{escape(title)}</h3>")
            items.extend(group)
    return "".join(items), receipts


def generate(base, folder, *, sample=False, review=False):
    """A review has the same coverage and checks as publication, with links from tmp."""
    if sample and review:
        raise ValueError("A full review cannot use a sample")
    if sample:
        if folder.resolve().parent != (base/"tmp").resolve():
            raise ValueError("Use a data drive tmp subdirectory for isolated test records")
    elif folder.resolve() != (base/"structure/inspect").resolve():
        raise ValueError("Unexpected package location")
    isolated = sample or review
    prefix = "../../" if isolated else ""
    catalog, tiffs = inventory(base, folder, sample)
    links, files = resources(base, folder, sample, prefix)
    supporting = supporting_files(base, {name.removeprefix(prefix) for name in files})
    # Preserve text codes, full precision and blanks until the reader chooses a threshold.
    areas = list(table(base/"national/landscapes.csv"))
    if len(areas) != 629 or len({row["fia_fips"] for row in areas}) != len(areas):
        raise ValueError("Incomplete national inventory")
    catalog["national"] = dict(rows=areas, pins=dict(
        areas=files[prefix+"national/landscapes.csv"]["sha256"],
        states=files[prefix+"national/state-coverage.csv"]["sha256"],
        inventory=supporting["files"]["us-timberland/atlas/counties.csv"]["sha256"]))
    sources = {name: digest(HERE/name) for name in SOURCES}
    guide, info = render(isolated, examples=not sample)
    archive, package = atlas_source.build(sources, info["inputs"])
    if review:
        catalog["aerial"]["assets"] = prefix+catalog["aerial"]["assets"]
    catalog.update(root=prefix, sample=sample, review=review, assets="" if sample else prefix+"structure/inspect/",
                   code_sha256=sha(json_bytes(sources)))
    template = (HERE/ASSETS[0]).read_text(encoding="utf-8")
    code = "\n".join((HERE/name).read_text(encoding="utf-8") for name in ASSETS[2:])
    if "</script" in code.lower():
        raise ValueError("Unescaped script boundary")
    values = dict(CSS=(HERE/ASSETS[1]).read_text(encoding="utf-8"), ROOT=prefix, LINKS=links,
                  CATALOG=embed(catalog), JS=code)
    if set(re.findall("@@([A-Z]+)@@", template)) != set(values):
        raise ValueError("Template and source code differ")
    page = re.sub("@@([A-Z]+)@@", lambda m: values[m[1]], template)
    index = "check-atlas.html" if isolated else "index.html"
    methods = "check-guide.html" if isolated else "guide.html"
    receipt = "check-replay.json" if isolated else "atlas.json"
    zip_name = "check-source.zip" if isolated else "atlas-source.zip"
    parsed = Anchors()
    parsed.feed(page)
    expected = set(files) | {methods, zip_name} | (set() if sample else {receipt})
    parsed.check(expected)
    if parsed.external or not expected <= parsed.links:
        raise ValueError("Unexpected network link or missing download on the field page")
    manifest = dict(current=index, guide=methods, test_selection=sample, review=review, supporting=supporting,
                    from_year=1985, through_year=2025,
                    activities=len(catalog["rows"]), pages={index: sha(page.encode()), methods: sha(guide)},
                    inputs=files, geotiffs=tiffs, code=sources, guide_build=info, aerial=catalog["aerial"],
                    source_archive=dict(name=zip_name, **package),
                    activity_catalog=catalog["catalog_sha256"], annual=catalog["change_sha256"],
                    locator=LOCATOR, contents=sum(row["bytes"] for row in catalog["rows"]))
    return {zip_name: archive, methods: guide, receipt: json_bytes(manifest)+b"\n", index: page.encode()}


def install(output, pages, *, sample=False, replay=False):
    for name, data in pages.items():
        path = output/name
        if sample != name.startswith("check-") or path.is_symlink() or Path(name).name != name:
            raise ValueError("Invalid output location")
        if replay and not path.is_file():
            raise ValueError(f"Missing published file {name}")
        if (replay or not sample) and path.exists() and path.read_bytes() != data:
            raise ValueError(f"Refusing to replace a different published file {name}")
    for name, data in pages.items():
        path = output/name
        if not replay and (sample or not path.exists()):
            with path.open("wb" if sample else "xb") as f:
                f.write(data)
        if path.read_bytes() != data:
            raise ValueError(f"Read-back failure {name}")
        print("Checked", name, len(data), "SHA-256", sha(data), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    choice = parser.add_mutually_exclusive_group(required=True)
    choice.add_argument("--sample", type=Path, help="Isolated activity directory directly inside tmp")
    choice.add_argument("--review", type=Path, help="Test all published inputs in a directory inside tmp")
    choice.add_argument("--publish", action="store_true")
    choice.add_argument("--replay", action="store_true")
    args = parser.parse_args()
    sample = args.sample is not None
    folder = args.sample if sample else args.base/"structure/inspect"
    review = args.review is not None
    if review:
        if args.review.is_symlink() or args.review.resolve().parent != (args.base/"tmp").resolve():
            raise ValueError("Use an isolated directory directly inside tmp for the full review")
        args.review.mkdir(exist_ok=True)
    pages = generate(args.base, folder, sample=sample, review=review)
    destination = args.review if review else folder if sample else args.base
    install(destination, pages, sample=sample or review, replay=args.replay)
