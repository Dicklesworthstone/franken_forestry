"""Capture public USDA NAIP catalog records for the two FACTS areas.

The current FPAC ImageServer and the interagency GeoPlatform historical
services expose image objects, including low resolution overviews. Keep the
original response and use only dated, public, primary quarter quadrangles.
No imagery is queried with an FIA coordinate. Offline unless --fetch is set.
"""
import argparse
from collections import Counter
from datetime import date, datetime, timezone
from hashlib import sha256
import json
from pathlib import Path
import re
import sqlite3
import time
from urllib.parse import urlencode

FPAC = "https://apps.geo.fpac.usda.gov/geo-imagery/rest/services/naip/conus_naip/ImageServer"
IIPP = "https://imagery.geoplatform.gov/iipp/rest/services/NAIP/"
USDA = "https://services.arcgis.com/LLVEmB8Lsae3Um4s/arcgis/rest/services/"
FEEDS = ("current", *map(str, range(2023, 2009, -1)))
AREAS = {"LA": (-93.29, 30.89, -92.45, 32.19), "TX": (-95.03, 31.05, -93.82, 31.71)}
NAME = re.compile(r"m_([0-9]{7,8})_(ne|nw|se|sw)_([0-9]{2})_(1|030|060|100)_"
                  r"([0-9]{8})(?:_[0-9]{8})?(?:\.tif)?", re.I)
RESOLUTION = {"1": 1., "100": 1., "030": .3, "060": .6}


def pack(x):
    return json.dumps(x, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def sha(data):
    return sha256(data).hexdigest()


def endpoint(feed):
    if feed not in FEEDS:
        raise ValueError("Unknown NAIP release")
    return FPAC if feed == "current" else IIPP+"NAIP"+feed+"_CONUS/ImageServer"


def query(feed, area):
    x, y, u, v = AREAS[area]
    box = dict(xmin=x, ymin=y, xmax=u, ymax=v, spatialReference={"wkid": 4326})
    return endpoint(feed)+"/query?"+urlencode(dict(
        f="json", geometry=pack(box), geometryType="esriGeometryEnvelope",
        spatialRel="esriSpatialRelIntersects", where="Category = 1",
        outFields="*", outSR=4326, returnGeometry="true"))


def fetch(url, *, binary=False, tries=5, session=None):
    import requests
    dates = (USDA, IIPP+"NAIP2010_CONUS_AcquisitionDates/MapServer/")
    if not (url.startswith(dates) or
            any(url.startswith(endpoint(feed)+sep) for feed in FEEDS for sep in ("/", "?"))):
        raise ValueError("Unexpected service address")
    failure = ""
    for attempt in range(tries):
        retry = 0
        try:
            with (session or requests).get(url, timeout=(15, 90), stream=True,
                                           allow_redirects=False) as response:
                if response.status_code == 429:
                    value = response.headers.get("Retry-After", "")
                    retry = max(60, int(value) if value.isdecimal() else 0)
                if response.status_code != 200:
                    if response.status_code not in (408, 429, 500, 502, 503, 504):
                        raise ValueError(f"NAIP HTTP {response.status_code}")
                    raise OSError(f"NAIP HTTP {response.status_code}")
                buf = bytearray()
                for part in response.iter_content(262144):
                    buf.extend(part)
                    if len(buf) > (120 if binary else 32)*1024*1024:
                        raise ValueError("Oversized service response")
                if binary and buf.startswith((b"II*\0", b"MM\0*")):
                    return bytes(buf)
                doc = json.loads(buf)
                if "error" in doc:
                    raise OSError(f"NAIP server error {doc['error'].get('code')}")
                if binary:
                    raise ValueError("Expected a GeoTIFF")
                return bytes(buf)
        except (OSError, requests.RequestException, json.JSONDecodeError) as exc:
            failure = str(exc)[:160]
            if attempt+1 < tries:
                time.sleep(max(retry, 2**(attempt+1)))
    raise OSError(failure)


class Archive:
    """One immutable URL and body per logical key. Transactions are resumable."""
    def __init__(self, path, writing=False):
        mode = "rwc" if writing else "ro"
        self.db = sqlite3.connect(path.resolve().as_uri()+"?mode="+mode, uri=True, timeout=60)
        if writing:
            # The same local-disk WAL convention as the EPT archive.
            self.db.execute("pragma journal_mode=WAL")
            self.db.execute("pragma synchronous=FULL")
            self.db.execute("""create table if not exists captures (
                key text primary key, url text not null, retrieved text not null, bytes integer not null,
                sha256 text not null, body blob not null)""")
        self.db.execute("pragma cache_size=-16384")
        self.db.execute("pragma temp_store=memory")

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.db.close()

    def add(self, key, url, data):
        row = key, url, datetime.now(timezone.utc).isoformat(), len(data), sha(data), data
        with self.db:
            self.db.execute("insert into captures values(?,?,?,?,?,?)", row)

    def inventory(self):
        return {k: dict(url=url, retrieved=ts, bytes=n, sha256=h)
                for k, url, ts, n, h in self.db.execute(
                    "select key,url,retrieved,bytes,sha256 from captures order by key")}

    def get(self, key, url):
        row = self.db.execute("select url,retrieved,bytes,sha256,body from captures where key=?", (key,)).fetchone()
        if row is None:
            raise ValueError(f"Missing capture {key}")
        address, ts, n, h, data = row
        if not (url == address and datetime.fromisoformat(ts).tzinfo and n == len(data) > 0 and sha(data) == h):
            raise ValueError(f"Changed capture {key}")
        return data


def verify_service(doc):
    if (doc["bandCount"] != 4 or doc["pixelType"] != "U8"
            or not {"Image", "Catalog"} <= set(doc["capabilities"].split(","))
            or min(doc["maxImageHeight"], doc["maxImageWidth"]) < 2048):
        raise ValueError("Expected a public four-band image catalog")


def records(feed, area, doc):
    if (doc.get("exceededTransferLimit") or doc.get("features") is None or
            (doc["features"] and (doc.get("spatialReference", {}).get("wkid") != 4326
                                  or doc["geometryType"] != "esriGeometryPolygon"))):
        raise ValueError("Missing, truncated or unlocated image catalog")
    seen = set()
    for f in doc["features"]:
        a = {k.lower(): v for k, v in f["attributes"].items()}
        name = a["name"]
        # FPAC includes undated overview TIFFs with Category 1.
        if not name.lower().startswith("m_"):
            continue
        if a.get("st", a.get("state")) != area:
            continue
        m = NAME.fullmatch(name)
        if not m:
            raise ValueError(f"Unrecognized quarter quadrangle {name}")
        when = date.fromisoformat(m[5])
        oid = a["objectid"]
        res = RESOLUTION[m[4]]
        if feed == "current":
            expected = datetime.fromtimestamp(a["qqdate"]/1000, timezone.utc).date()
            match = when == expected and when.year == a["year_ts"]
        else:
            # A campaign can continue into the following calendar year.
            # Use the object date for ordering, never the delivery suffix.
            match = (int(feed) == a["year"] and when.year in (int(feed), int(feed)+1)
                     and str(a.get("public")).lower() == "yes"
                     and abs(float(a["resolution"])-res) < .0001)
        if type(oid) is not int or oid <= 0 or oid in seen or a["category"] != 1 or not match:
            raise ValueError(f"Questionable object attributes {name}")
        seen.add(oid)
        yield dict(oid=oid, name=name, nominal_m=res, date=when.isoformat(), rings=f["geometry"]["rings"])


def catalog(root, feeds, *, online=False):
    if online:
        root.mkdir(exist_ok=True)
    failed = []
    with Archive(root/"catalog.sqlite", online) as db:
        kept = db.inventory()
        for feed in feeds:
            calls = {"info": endpoint(feed)+"?f=pjson", **{s: query(feed, s) for s in AREAS}}
            for label, url in calls.items():
                key = feed+"/"+label
                if key not in kept:
                    if not online:
                        raise ValueError(f"Missing {key}")
                    try:
                        body = fetch(url)
                    except OSError as e:
                        failed.append(key)
                        print(key, "unavailable", e, flush=True)
                        continue
                    time.sleep(.35)
                    db.add(key, url, body)
                content = json.loads(db.get(key, url))
                try:
                    if label == "info":
                        verify_service(content)
                    else:
                        items = list(records(feed, label, content))
                        print(key, "tiles", len(items), "years", dict(Counter(x["date"][:4] for x in items)), flush=True)
                except (ValueError, KeyError, TypeError) as e:
                    failed.append(key)
                    print(key, "rejected", e, flush=True)
        print("Captured catalog replies", len(db.inventory()), "unavailable", failed, flush=True)
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("base", type=Path)
    p.add_argument("--feeds", nargs="+", choices=FEEDS, default=FEEDS)
    p.add_argument("--fetch", action="store_true")
    options = p.parse_args()
    catalog(options.base/"structure"/"aerial", options.feeds, online=options.fetch)
