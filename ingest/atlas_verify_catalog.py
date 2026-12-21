"""Read an installed field atlas without running scripts, Pandoc or GIS software.

Supply --sha256 from the retained release receipt to check a specific edition.
Without it, the test establishes consistency with the local atlas manifest only.
The default rehashes all published assets. --quick still verifies both pages,
their links and tables, but checks only the inventory of per-activity files.
"""
import argparse
from collections import Counter
from decimal import Decimal
from hashlib import file_digest, sha256
from html import unescape
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from atlas_guide import Anchors, EXAMPLES, HERE, REPO, supporting_files
import atlas_source

IDENTIFIER = re.compile(r"(?:AC)?[0-9]{1,24}")
FILENAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")
PIN = re.compile(r"[0-9a-f]{64}")
ATTACHMENT = re.compile(
    r'<details id="(ref-[0-9a-f]{16})"><summary>([^<]+)</summary><p>SHA-256 <code>'
    r'([0-9a-f]{64})</code></p><pre tabindex="0">([^<]*)</pre></details>')


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def unique(fields):
    result = dict(fields)
    require(len(result) == len(fields), "Duplicate JSON key")
    return result


def read(data):
    return json.loads(data, object_pairs_hook=unique)


def local(root, name):
    require(all(FILENAME.fullmatch(part) for part in name.split("/")), f"Invalid local name {name}")
    path = root/name
    require(path.resolve() == path and path.is_file(), f"Missing file or unexpected link {name}")
    return path


def verify_file(path, pin, length=None, *, quick=False):
    require(PIN.fullmatch(pin), f"Invalid digest for {path.name}")
    size = path.stat().st_size
    require(size and (length is None or size == length), f"Different size for {path}")
    if not quick:
        with path.open("rb") as stream:
            require(file_digest(stream, "sha256").hexdigest() == pin, f"Different bytes for {path}")
    return size


def parse_page(path, pin, links, *, guide=False):
    data = path.read_bytes()
    require(sha256(data).hexdigest() == pin, f"Different page {path}")
    text = data.decode()
    parser = Anchors()
    parser.feed(text)
    parser.close()
    parser.check(links)
    require(links <= parser.links and (guide or not parser.external), f"Wrong downloads on {path.name}")
    return text, parser


def attachments(text, parser, build):
    expected = dict(build["inputs"])
    require(PIN.fullmatch(expected.pop("docs/timberland/README.md")), "Invalid guide reference")
    require(len(expected) == build["repository_links"] and len(parser.external) == build["publisher_links"],
            "Wrong number of references")
    for anchor, name, pin, content in ATTACHMENT.findall(text):
        name = unescape(name)
        require(anchor == "ref-"+sha256(name.encode()).hexdigest()[:16] and "#"+anchor in parser.links
                and expected.pop(name, None) == sha256(unescape(content).encode()).hexdigest() == pin,
                f"Different embedded source {name}")
    require(not expected, "Missing embedded sources")


def asset_set(folder, expected, *, quick=False):
    """macOS can create ._ resource forks on the external exFAT volume."""
    require(folder.resolve() == folder, "Unexpected script directory")
    found = {p.relative_to(folder).as_posix() for p in folder.rglob("*.js") if not p.name.startswith("._")}
    require(found == expected.keys(), f"Missing or stale scripts in {folder}: {sorted(found ^ expected.keys())[:3]}")
    size = 0
    for n, (name, r) in enumerate(expected.items(), 1):
        size += verify_file(local(folder, name), r["sha256"], r["bytes"], quick=quick)
        if n % 1000 == 0:
            print("Checked script", "sizes" if quick else "digests", folder.name,
                  n, "of", len(expected), "bytes", size, flush=True)
    return size


INVENTORY = ("all_acres", "all_volume_ft3", "all_growth_ft3_yr", "all_removals_ft3_yr")
GRIDS = ("treemap_type_pixels", "treemap_height_pixels", "treemap_volume_pixels", "ownership_pixels",
         "lcms_2023_pixels", "lcms_2024_pixels", "lcms_2025_pixels")


def priority_areas(inventory, areas):
    """Select on unrounded acreage. Historical codes with no boundary stay in the ranking."""
    require(all(re.fullmatch("[0-9]{5}", k) for k in inventory), "Invalid FIA reporting code")
    selected = {k for k, r in inventory.items() if r["all_acres"] and Decimal(r["all_acres"]) >= 250000}
    require(selected == areas.keys(), "Different national inventory selection")
    fields = ["county", "state", "evaluation", *(m+s for m in INVENTORY for s in ("", "_se_pct", "_plots"))]
    precise = set()
    for k, r in areas.items():
        require(all(r[f] == inventory[k][f] for f in fields), f"Different FIA estimate or support in {k}")
        if all(r[m] and r[m+"_se_pct"] and 0 <= Decimal(r[m+"_se_pct"]) <= 20 for m in INVENTORY):
            precise.add(k)
    return precise


def priority_table(inventory, areas, major, unplaced, precise):
    """Trace the intermediate ranking, including private and public subtotals."""
    ranked = sorted(areas, key=lambda k: -Decimal(inventory[k]["all_acres"]))
    require(list(major) == ranked, "Different priority areas or order")
    for k in ranked:
        original = inventory[k]
        match = str(k not in unplaced)
        expected = dict(original, matches_2024_code=match,
                        all_four_reported=str(all(original[m] for m in INVENTORY)),
                        all_four_se_at_most_20pct=str(k in precise))
        require(major[k] == expected and areas[k]["matches_2024_code"] == match,
                f"Different priority record or boundary for {k}")


def state_support(areas, states):
    """Rebuild coverage by area, preserving the distinction between joint and marginal counts."""
    totals = {}
    covered = set()
    for code, row in areas.items():
        state = totals.setdefault(row["state"], Counter())
        exact = row["matches_2024_code"]
        require(exact in ("True", "False"), "Missing boundary status")
        grids = all(int(row[k] or 0) > 0 for k in GRIDS)
        lidar = int(row["wesm_lidar_nodes"] or 0) > 0
        route = Decimal(row["in_state_network_km"] or 0) > 0
        candidate = int(row["echo_sawmill_candidates"] or 0) > 0
        joint = grids and lidar and route
        if joint:
            covered.add(code)
        acres = Decimal(row["all_acres"])
        state.update(priority_areas=1, exact_boundaries=exact == "True", all_seven_grids=grids,
                     lidar_footprint_hits=lidar, routes=route, local_sawmill_candidate_present=candidate,
                     grids_plus_lidar_footprint_plus_route=joint, estimated_timberland_ac=acres,
                     estimated_timberland_ac_in_joint_areas=acres if joint else Decimal(0))
    require(states.keys() == totals.keys(), "Different state roster")
    national = Counter()
    for key, counts in totals.items():
        row = states[key]
        require(row.keys() == counts.keys() | {"state"} and all(
            Decimal(row[k]) == (round(v, 2) if isinstance(v, Decimal) else v) for k, v in counts.items()),
            f"Different national coverage for {key}")
        national.update(counts)
    return national, covered


def national_tables(base):
    from atlas_verify import index
    source = read(local(base, "us-timberland/atlas/sources.json").read_bytes())
    national = read(local(base, "national/sources.json").read_bytes())
    counties = local(base, "us-timberland/atlas/counties.csv")
    priority = local(base, "us-timberland/atlas/major-areas.csv")
    verify_file(counties, source["csv_sha256"])
    ref = national["references"]["../us-timberland/atlas/major-areas.csv"]
    verify_file(priority, ref["sha256"], ref["bytes"])
    inventory = index(counties, "fia_fips")
    major = index(priority, "fia_fips")
    areas = index(local(base, "national/landscapes.csv"), "fia_fips")
    states = index(local(base, "national/state-coverage.csv"), "state")
    precise = priority_areas(inventory, areas)
    priority_table(inventory, areas, major, source["coverage"]["acres"]["unplaced"], precise)
    totals, covered = state_support(areas, states)
    both = precise & covered
    require((len(inventory), len(areas), len(states), len(precise)) == (2748, 629, 40, 13)
            and (totals["exact_boundaries"], totals["all_seven_grids"],
                 totals["grids_plus_lidar_footprint_plus_route"]) == (623, 617, 596)
            and precise - covered == {"23021"} and len(both) == 12,
            "Different national inventory coverage")
    print("FIA areas", len(areas), "of", len(inventory), "states", len(states), "four SEs <=20%", len(precise),
          "estimated acres", round(totals["estimated_timberland_ac"], 2), "joint areas",
          totals["grids_plus_lidar_footprint_plus_route"], "estimated acres in joint areas",
          round(totals["estimated_timberland_ac_in_joint_areas"], 2), flush=True)
    print("Coverage and precision", len(both), "estimated acres", round(sum(
        Decimal(areas[k]["all_acres"]) for k in both), 2), "FIA codes", *sorted(both), flush=True)
    print("FIA source tables", source["csv_sha256"], ref["sha256"], flush=True)
    return list(areas.values())


def overlap_links(catalog):
    """Every directed activity link must have exactly one reverse link and one shared photo series."""
    series = catalog["repeated"]["pairs"]
    members = {r["id"] for r in catalog["rows"]}
    seen = set()
    for row in catalog["rows"]:
        k = row["id"]
        for peer, area in row["area"]["links"]:
            pair = "-".join(sorted((k, peer)))
            require(k != peer and peer in members and (k, peer) not in seen and pair in series
                    and area > 0, "Wrong activity overlap link")
            seen.add((k, peer))
    require(len(seen) == 2*len(series), "Missing activity overlap links")


def flight_values(row, photos, dates, results, alignment):
    """Check the fields used for filtering and grouping, even if no image is opened."""
    key, flight = row["id"], row["flight"]
    problem = f"Different aerial measurements for {key}"
    require(dates.keys() == photos.keys() and len(photos) == 8, problem)
    days = []
    for feed, photo in sorted(photos.items(), key=lambda item: item[1]["campaign"]):
        d = dates[feed]
        counts = dict(zip(d["dates"].split(";"), map(int, d["centers_by_date"].split(";")), strict=True))
        require(photo["campaign"] == d["campaign"] and d["completed"] == row["completed"]
                and sum(counts.values()) == int(photo["centers"]) == row["area"]["centers_1m"]
                and len(counts) == int(d["days"]), problem)
        days.append(counts)
    require(days == flight["days"] and flight["mixed"] is any(len(x) > 1 for x in days)
            and flight["partial"] is any(int(p["valid"]) < int(p["centers"]) for p in photos.values()), problem)

    variants = {"deep", "far", "shared", "season"}
    require(flight["alternatives"].keys() == variants and results.keys() == variants | {"primary", "prior"},
            problem)
    shown = dict(flight["alternatives"], primary=dict(reason=flight["reason"], value=flight["contrast"]),
                 prior=dict(reason=flight["prior_reason"], value=flight["prior"]))
    for name, result in results.items():
        value = float(result["contrast"]) if result["contrast"] else None
        require((value is not None) == (result["reason"] == "ok")
                and shown[name] == dict(reason=result["reason"], value=value), problem)
    main = results["primary"]
    for name, column, convert in (("inside", "change_in", float), ("outside", "change_out", float),
                                  ("matched", "matched", int), ("weight", "weight", int)):
        require(flight[name] == (convert(main[column]) if main[column] else None), problem)
    if flight["contrast"] is not None:
        require(flight["inside"] - flight["outside"] == flight["contrast"] and flight["weight"] >= 500
                and flight["matched"] > 0, problem)
    else:
        require(flight["inside"] is None and flight["outside"] is None, problem)
    if alignment is None:
        require("shift" not in flight, problem)
        return
    a, shift = alignment, flight["shift"]
    require(a["reason"] == shift["reason"] and str(shift["weight"] if shift["weight"] is not None else "")
            == a["weight"], problem)
    if a["reason"] == "ok":
        require(shift["values"] == [float(a[k]) for k in ("center", "north", "east", "south", "west")]
                and shift["maximum"] == float(a["max_change"]) and str(shift["spans"]) == a["spans_zero"], problem)
    else:
        require(all(shift[k] is None for k in ("values", "maximum", "spans")), problem)


def scripts(base, root, manifest, catalog, *, quick=False):
    sample = manifest["test_selection"]
    folder = root if sample else base/"structure/inspect"
    path = local(folder, "catalog.json")
    verify_file(path, manifest["activity_catalog"])
    original = read(path.read_bytes())
    require(original["version"] == catalog["version"] == 1 and original["grid"] == catalog["grid"]
            and original["study_sha256"] == catalog["study_sha256"]
            and original["change_sha256"] == manifest["annual"] == catalog["change_sha256"]
            and catalog["catalog_sha256"] == manifest["activity_catalog"], "Different activity catalog")
    entries = original["rows"]
    keys = [r["id"] for r in entries]
    require(len(catalog["rows"]) == len(keys) == manifest["activities"] and keys == sorted(set(keys))
            and all(IDENTIFIER.fullmatch(k) for k in keys) and 0 < len(keys) <= 1357
            and (sample or len(keys) == 1357), "Wrong roster")
    activity = {}
    for r, display in zip(entries, catalog["rows"], strict=True):
        require(all(display[k] == v for k, v in r.items()), f"Wrong activity fields for {r['id']}")
        activity[r["id"]+".js"] = dict(bytes=r["bytes"], sha256=r["script_sha256"])
    if sample:
        # The sample keeps its aerial subdirectory next to its survey scripts.
        names = {p.name for p in folder.glob("*.js") if not p.name.startswith("._")}
        require(names == activity.keys(), "Different sample scripts")
        size = sum(verify_file(local(folder, name), r["sha256"], r["bytes"], quick=quick)
                   for name, r in activity.items())
    else:
        size = asset_set(folder, activity, quick=quick)
    require(size == manifest["contents"], "Different activity bytes")
    rasters = manifest["geotiffs"]
    require({f"structure/geotiff/{key}.tif" for key in keys} == rasters.keys(), "Different raster list")
    for name, pin in rasters.items():
        verify_file(local(base, name), pin, quick=quick)
    print("Survey scripts", len(keys), "bytes", size, "GeoTIFFs", len(rasters), flush=True)

    second = base/"structure/second-survey"
    path = local(second, "manifest.json")
    verify_file(path, catalog["pairs_sha256"])
    views = read(path.read_bytes())["views"]
    require(len(views) == 42 and (sample or views.keys() <= set(keys))
            and all(IDENTIFIER.fullmatch(k) for k in views), "Unknown second survey")
    path = local(second, "samples.json")
    verify_file(path, catalog["samples_sha256"])
    second_points = read(path.read_bytes())
    samples = second_points["views"]
    require(second_points["surveys"] == catalog["pairs_sha256"] and samples.keys() == views.keys(),
            "Different second survey samples")
    for row in catalog["rows"]:
        entry = views.get(row["id"])
        require(("pair" in row) == bool(entry), "Missing or unexpected second survey")
        if entry:
            points, pair = samples[row["id"]], row["pair"]
            require(pair["sha256"] == entry["packet_sha256"] and pair["point_sha256"] == points["packet_sha256"]
                    and pair["section_sha256"] == points["section_sha256"] and pair["samples"] == points["sampled"]
                    and pair["eligible"] == points["eligible"], "Different second survey or point sample")
    size = asset_set(second/"views", {k+".js": v for k, v in views.items()}, quick=quick)
    points_size = asset_set(second/"samples", {k+".js": v for k, v in samples.items()}, quick=quick)
    print("Second surveys", len(views), "bytes", size, "point bytes", points_size,
          "in this selection", len(views.keys() & set(keys)), flush=True)

    aerial = catalog["aerial"]
    require(aerial == manifest["aerial"] and (sample or aerial), "Wrong aerial inventory")
    if sample:
        require(catalog["repeated"] is None and (not aerial or "repeated" not in aerial),
                "Full comparison in a test selection")
    else:
        from atlas_verify_repeated import RELEASE_PIN, view
        prefix = catalog["root"]+"structure/aerial/"
        for name, pin in (("images", aerial["images"]), ("views", aerial["views"]),
                          ("alignment", aerial["alignment"]), ("repeated", RELEASE_PIN)):
            require(manifest["inputs"][prefix+name+".json"]["sha256"] == pin, "Different aerial release")
        require(prefix+"repeated.csv" in manifest["inputs"] and aerial["repeated"] == RELEASE_PIN
                and catalog["repeated"] == view(base, RELEASE_PIN, aerial["images"], set(keys)),
                "Different shared photo measurements")
        overlap_links(catalog)
        print("Verified same-location image pairs", len(catalog["repeated"]["pairs"]), RELEASE_PIN)
    if not aerial:
        return
    folder = root/"aerial" if sample else base/"structure/aerial"
    path = local(folder, "views.json")
    verify_file(path, aerial["views"])
    registry = read(path.read_bytes())
    records = registry["records"]
    require(registry["sample"] is sample and records.keys() <= set(keys)
            and (sample or len(records) == len(keys)) and len(records) == aerial["records"]
            and all(registry[k] == aerial[k] for k in ("calendar", "zones", "images")), "Different photo roster")
    from atlas_verify import grouped, index, products
    from atlas_verify_aerial import indexed
    expected = {"photos.csv", "aerial-contrasts.csv", "aerial-summary.csv", "date-matches.csv"}
    if sample and "date-matches.csv" not in registry["outputs"]:
        expected.remove("date-matches.csv")
    products(folder, dict(products=registry["outputs"]), expected)
    dates = indexed(grouped(base/"structure/aerial/flight-calendar.csv"), "feed")
    coverage = indexed(grouped(folder/"photos.csv"), "feed")
    results = indexed(grouped(folder/"aerial-contrasts.csv"), "variant")
    require(results.keys() == coverage.keys() == records.keys() <= dates.keys(), "Different flight tables")
    shifts = {}
    if aerial["alignment"] or not sample:
        path = local(folder, "alignment.json")
        verify_file(path, aerial["alignment"])
        comparison = read(path.read_bytes())
        require(comparison["views"] == aerial["views"], "Different displacement source")
        products(folder, comparison, {"alignment.csv", "alignment-summary.csv"})
        shifts = index(folder/"alignment.csv")
        require(shifts.keys() == records.keys(), "Different displacement activities")
    photos = {}
    for r in catalog["rows"]:
        key = r["id"]
        if key not in records:
            require("flight" not in r, "Missing flight index")
            continue
        info = records[key]
        require(r["flight"]["sha256"] == info["packet_sha256"] and len(info["campaigns"]) == 8,
                f"Different flight index for {key}")
        flight_values(r, coverage[key], dates[key], results[key], shifts.get(key))
        photos[key+".js"] = info["file"]
        for feed, details in info["campaigns"].items():
            require(re.fullmatch(r"20[0-9]{2}|current", feed), "Invalid campaign")
            photos[f"{feed}/{key}.js"] = details
    size = asset_set(folder/"views", photos, quick=quick)
    require(size == registry["frame_bytes"] == aerial["bytes"] and len(photos)-len(records) == aerial["frames"],
            "Different image totals")
    print("Flight indexes", len(records), "frames", aerial["frames"], "combined bytes", size)


def verify(base, *, pin=None, sample=None, review=None, sources=False, quick=False):
    base = base.resolve()
    isolated = sample is not None or review is not None
    root = (sample or review or base).resolve()
    if isolated:
        require(root.parent == base/"tmp", "Checks belong inside the drive tmp directory")
    home, guide, receipt = (("check-atlas.html", "check-guide.html", "check-replay.json") if isolated
                            else ("index.html", "guide.html", "atlas.json"))
    raw = local(root, receipt).read_bytes()
    digest = sha256(raw).hexdigest()
    require(pin is None or digest == pin, "Different atlas manifest")
    m = read(raw)
    require(m["current"] == home and m["guide"] == guide and m["pages"].keys() == {home, guide}
            and m["test_selection"] is (sample is not None) and m["review"] is (review is not None)
            and (m["from_year"], m["through_year"]) == (1985, 2025), "Unexpected edition")
    if not isolated:
        require({p.name for p in root.glob("*.html") if not p.name.startswith("._")} == {home, guide},
                "Unexpected HTML page at the atlas root")
    prefix = "../../" if isolated else ""
    paths = set()
    for url, info in m["inputs"].items():
        if sample and url.startswith("aerial/"):
            file = local(root, url)
        else:
            name = url.removeprefix(prefix)
            require(url == prefix+name and name.startswith(("national/", "us-timberland/", "structure/")),
                    "Unexpected link outside data directories")
            file = local(base, name)
            paths.add(name)
        verify_file(file, info["sha256"], info["bytes"])
    extra = supporting_files(base, paths)
    require(extra == m["supporting"], "Different supporting map dependencies")
    national = national_tables(base)
    print("Downloads", len(m["inputs"]), "indirect files", len(extra["files"]),
          "supporting pages", extra["pages"], "local links", extra["links"], flush=True)
    archive = "check-source.zip" if isolated else "atlas-source.zip"
    package = m["source_archive"]
    require(package["name"] == archive, "Wrong source archive name")
    count = atlas_source.verify(local(root, archive), package, m["code"], m["guide_build"]["inputs"])
    print("Verified source archive", count, "files", package["sha256"], flush=True)
    required = m["inputs"].keys() | {guide, archive} | ({receipt} if not sample else set())
    page, _ = parse_page(local(root, home), m["pages"][home], required)
    examples = [] if sample else [home+k for k in EXAMPLES]
    require(m["guide_build"]["examples"] == examples, "Different worked examples")
    text, parser = parse_page(local(root, guide), m["pages"][guide], {home, *examples}, guide=True)
    attachments(text, parser, m["guide_build"])
    parts = re.findall(r'<script type="application/json" id="catalog">([^<]*)</script>', page)
    require(len(parts) == 1, "Missing or ambiguous inline catalog")
    catalog = read(parts[0])
    area_pins = dict(areas=m["inputs"][prefix+"national/landscapes.csv"]["sha256"],
                     states=m["inputs"][prefix+"national/state-coverage.csv"]["sha256"],
                     inventory=extra["files"]["us-timberland/atlas/counties.csv"]["sha256"])
    require(catalog["national"] == dict(rows=national, pins=area_pins), "Different embedded national inventory")
    require(catalog["grid_sha256"] == m["inputs"][prefix+"structure/grid-membership.json"]["sha256"],
            "Different survey and image grid crosswalk")
    require(catalog["pairs_sha256"] == m["inputs"][prefix+"structure/second-survey/manifest.json"]["sha256"],
            "Different second survey release")
    require(catalog["samples_sha256"] == m["inputs"][prefix+"structure/second-survey/samples.json"]["sha256"],
            "Different second point release")
    from atlas_verify_roads import view as trip_view
    trip_pin = m["inputs"][prefix+"structure/access/manifest.json"]["sha256"]
    require(catalog["trips"] == trip_view(base/"structure/access", trip_pin, {r["id"] for r in catalog["rows"]}),
            "Different trip choices or display geometry")
    code = json.dumps(m["code"], sort_keys=True, separators=(",", ":")).encode()
    require(catalog["code_sha256"] == sha256(code).hexdigest() and catalog["root"] == prefix
            and catalog["sample"] is m["test_selection"] and catalog["review"] is m["review"]
            and catalog["assets"] == ("" if sample else prefix+"structure/inspect/")
            and (not catalog["aerial"] or catalog["aerial"]["assets"] ==
                 ("aerial/views/" if sample else prefix+"structure/aerial/views/")), "Different script targets")
    if sources:
        for folder, group in ((HERE, m["code"]), (REPO, m["guide_build"]["inputs"]), (REPO, package["extras"])):
            for name, expected in group.items():
                verify_file(local(folder, name), expected)
    verify_file(local(base, "structure/locator.json"), m["locator"])
    verify_file(local(base, "structure/change.npz"), m["annual"], quick=quick)
    scripts(base, root, m, catalog, quick=quick)
    print(receipt, digest, "external pin", pin is not None, "source checkout", sources,
          "all asset digests", not quick, "isolated", isolated)
    return digest


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    choice = cli.add_mutually_exclusive_group()
    choice.add_argument("--sample", type=Path)
    choice.add_argument("--review", type=Path)
    cli.add_argument("--sha256", dest="pin", help="Expected digest of atlas.json from an independent receipt")
    cli.add_argument("--sources", action="store_true", help="Check the generator and cited files in this checkout")
    cli.add_argument("--quick", action="store_true", help="Skip annual array, script and raster byte digests")
    verify(**vars(cli.parse_args()))
