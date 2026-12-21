"""Read USDA NAIP seamline polygons and dates, checking the publisher ID set.

The date is taken from the seamline footprint. An export filename can refer
to more than one day of acquisition. A mixed or missing date is retained.
Only the requested attributes and geometry are collected.
"""
import argparse
from datetime import date, datetime, timezone
import json
from pathlib import Path
import time
from urllib.parse import urlencode

from atlas_naip import Archive, AREAS, IIPP, USDA, fetch, pack, sha

# USDA_FPAC-BC public portal item, service, layer. In 2010 use IIPP instead.
LAYERS = {
    2012: ("a9ab579647384d34a5c3b51d8e59b407", "NAIP_2012_Seamlines", 0),
    2013: ("dc9762271e22497cb785c51fa7b9e76c", "NAIP_Image_Date_Seamlines_2013", 10),
    2014: ("15bee939f1ff462f9fc43328ab52c8ee", "NAIP_Image_Date_Seamlines_2014", 21),
    2015: ("ea1843f79718475289df16ae3aa2af78", "NAIP_Image_Dates_2015only", 12),
    2016: ("b113fb8819bf4721a555296db29be18c", "Texas2016Seamlines", 0),
    2017: ("f4d56e3fcdbe44f9a50dad0ee532c460", "LA2017_Seamlines", 0),
    2018: ("7f403e24329645eea4fb0d0d61ef5ee4", "TX_2018Seamlines", 0),
    2019: ("86df51bf04d441039c5181a34adb6958", "LA_Seamlines2019", 0),
    2020: ("58b70de9146c4bfda095f0a7acd563d4", "Seamlines_tx48_2020", 0),
    2021: ("206eefce93084bd896636f6288f66760", "Seamlines_LA22_2021", 0),
    2022: ("b166d85717ac495e86a83bcd5d2ce349", "Texas_2022_Image_Dates", 1),
    2023: ("c516a5b881f24dab93fbaa0ef22a6677", "2023_Louisiana_Image_Dates", 0),
    2024: ("671940eea1fd4971811428f3a1a98471", "2024_Texas_Image_Dates", 0),
    2025: ("324632ba798c47ddb86d04e88cce79cb", "2025_Louisiana_Image_Dates", 0),
}
BATCH = 64


def key_for(year, state):
    if state not in AREAS:
        raise ValueError("Unknown region")
    if year == 2010:
        return IIPP+"NAIP2010_CONUS_AcquisitionDates/MapServer/"+("61" if state == "LA" else "44")
    if year not in LAYERS or (year % 2 == 1) != (state == "LA"):
        raise ValueError("No such state campaign")
    _, service, layer = LAYERS[year]
    return f"{USDA}{service}/FeatureServer/{layer}"


def campaign(item):
    feed, state = item.split("/")
    year = (2025 if state == "LA" else 2024) if feed == "current" else int(feed)
    return year, key_for(year, state)


def date_text(raw):
    if type(raw) is int:
        return datetime.fromtimestamp(raw/1000, timezone.utc).date().isoformat()
    if not isinstance(raw, str):
        raise ValueError("Expected a date string or UTC milliseconds")
    for fmt in ("%Y-%m-%d", "%Y%m%d", "%m/%d/%Y"):
        try:
            return datetime.strptime(raw.strip(), fmt).date().isoformat()
        except ValueError:
            pass
    raise ValueError(f"Unrecognized acquisition date {raw!r}")


def parse(row, year, oid):
    fields = {k.lower(): v for k, v in row["properties"].items()}
    value = fields["date" if year == 2010 else "idate"]
    stamp = date_text(value) if value is not None and value != "" else None
    if stamp and date.fromisoformat(stamp).year not in (year-1, year, year+1):
        raise ValueError(f"Date unrelated to campaign {stamp}")
    geom = row.get("geometry")
    if not geom or geom["type"] not in ("Polygon", "MultiPolygon") or not geom["coordinates"]:
        raise ValueError("Missing acquisition geometry")
    identifier = fields[oid.lower()]
    if type(identifier) is not int or identifier < 0:
        raise ValueError("Invalid seamline identifier")
    return dict(id=identifier, date=stamp, geometry=geom)


def retrieve(item, get):
    year, url = campaign(item)
    info = get(item+"/layer", url+"?f=json")
    oid = info.get("objectIdField") or next(f["name"] for f in info["fields"] if f["type"] == "esriFieldTypeOID")
    if info["geometryType"] != "esriGeometryPolygon" or info["maxRecordCount"] < BATCH:
        raise ValueError("Unsupported date service")
    state = item.split("/")[1]
    bounds = ",".join(map(str, AREAS[state]))
    par = dict(f="json", where="1=1", geometry=bounds, geometryType="esriGeometryEnvelope", inSR=4326,
               spatialRel="esriSpatialRelIntersects", returnIdsOnly="true")
    ids = get(item+"/ids", url+"/query?"+urlencode(par))
    wanted = sorted(ids["objectIds"] or [])
    if (not wanted or ids.get("exceededTransferLimit") or len(wanted) != len(set(wanted))
            or any(type(i) is not int or i < 0 for i in wanted)):
        raise ValueError("Missing or repeated seamline ID")
    fields = "date" if year == 2010 else "IDATE"
    for i in range(0, len(wanted), BATCH):
        page = wanted[i:i+BATCH]
        args = dict(f="geojson", objectIds=",".join(map(str, page)), outFields=oid+","+fields,
                    returnGeometry="true", outSR=4326)
        data = get(item+"/"+str(i), url+"/query?"+urlencode(args))
        if data.get("exceededTransferLimit") or data.get("type") != "FeatureCollection":
            raise ValueError("Truncated acquisition polygons")
        rows = sorted((parse(row, year, oid) for row in data["features"]), key=lambda r: r["id"])
        if [r["id"] for r in rows] != page:
            raise ValueError(f"Different seamline IDs at {i}")
        yield from rows


def reader(db, seen, online):
    def read(key, url):
        if key not in seen:
            if not online:
                raise ValueError(f"Missing capture {key}")
            time.sleep(.5)
            data = fetch(url)
            db.add(key, url, data)
            seen.add(key)
        return json.loads(db.get(key, url))
    return read


def capture(root, online):
    from atlas_naip_images import read_plan
    plan = read_plan(root)
    groups = sorted({feed+"/"+r["state"] for r in plan["activities"].values()
                     for feed in r["flights"]}, reverse=True)
    errors = []
    with Archive(root/"dates.sqlite", online) as db:
        read = reader(db, set(db.inventory()), online)
        for item in groups:
            try:
                rows = list(retrieve(item, read))
                dates = sorted({r["date"] for r in rows if r["date"]})
                print(item, len(rows), "dates", len(dates), "range", dates[:1], dates[-1:],
                      "undated", sum(r["date"] is None for r in rows), flush=True)
            except (ValueError, KeyError, TypeError, StopIteration, OSError) as e:
                errors.append(item)
                print(item, "failed", type(e).__name__, str(e)[:140], flush=True)
        print("catalog", len(db.inventory()), sha(pack(db.inventory())), "unverified", errors)
    if errors:
        raise SystemExit(1)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("base", type=Path)
    cli.add_argument("--fetch", action="store_true")
    args = cli.parse_args()
    capture(args.base/"structure"/"aerial", args.fetch)
