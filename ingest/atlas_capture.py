"""Save the dated public change archive and separate USGS elevation comparison.

Use --fetch explicitly. The ordinary pass reads and verifies existing receipts
offline. Only versioned source files and the seven required DEM tiles are in
scope. The earlier 2023–25 captures are reused from the national snapshot.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import shutil
import time
import zipfile

DEM_KEYS = ("n31w093", "n31w094", "n32w093", "n32w094", "n32w095", "n33w093", "n33w094")
YEARS = tuple(range(1985, 2026))
BASE = "https://data.fs.usda.gov/geodata/LCMS/"
TNM = "https://prd-tnm.s3.amazonaws.com/StagedProducts/Elevation/13/TIFF/current/"
LIMIT = 1_200_000_000


def source(key):
    if key in DEM_KEYS:
        return TNM + f"{key}/USGS_13_{key}.tif"
    if type(key) is int and key in YEARS:
        return BASE + f"LCMS_CONUS_v2025-11_Change_Annual_{key}.zip"
    raise ValueError("Unknown raster key")


def path_of(root, key):
    parent = "national" if key in (2023, 2024, 2025) else "structure"
    return root / parent / "raw" / source(key).rsplit("/", 1)[1]


def digest(path):
    with path.open("rb") as data:
        return hashlib.file_digest(data, "sha256").hexdigest()


def verify(root, key):
    p = path_of(root, key)
    record = json.loads(Path(str(p)+".meta").read_bytes())
    if (record["url"] != source(key) or not 0 < record["bytes"] <= LIMIT
            or record["bytes"] != p.stat().st_size or digest(p) != record["sha256"]
            or not datetime.fromisoformat(record["retrieved"]).tzinfo):
        raise ValueError(f"Changed raster {p.name}")
    if p.suffix == ".zip":
        with zipfile.ZipFile(p) as z:
            if [name for name in z.namelist() if name.endswith(".tif")] != [
                    f"LCMS_CONUS_v2025-11_Change_{key}.tif"]:
                raise ValueError("Unexpected annual change archive")
    return record


def write_once(path, record):
    value = json.dumps(record, sort_keys=True, indent=2).encode() + b"\n"
    if not path.exists():
        with path.open("xb") as f:
            f.write(value)
    if path.read_bytes() != value:
        raise ValueError(f"Changed receipt {path.name}")


def validate_response(start, status, headers, receipt):
    n = receipt["bytes"]
    if (not 0 <= start < n or status != (206 if start else 200)
            or headers.get("ETag") != receipt["etag"]
            or headers.get("Content-Encoding", "identity") != "identity"
            or int(headers["Content-Length"]) != n-start
            or (start and headers.get("Content-Range") != f"bytes {start}-{n-1}/{n}")):
        raise ValueError("Mismatched representation or byte range")


def save(root, key):
    import requests

    url, path = source(key), path_of(root, key)
    meta = Path(str(path)+".meta")
    if meta.exists() or key in (2023, 2024, 2025):
        return verify(root, key)
    path.parent.mkdir(exist_ok=True)
    checkpoint = Path(str(path)+".transfer")
    partial = Path(str(path)+".part")
    if not checkpoint.exists() and (path.exists() or partial.exists()):
        raise ValueError("Unidentified bytes already exist")
    headers = {"Accept-Encoding": "identity"}
    with requests.Session() as http:
        for attempt in range(5):
            if shutil.disk_usage(root).free < 1_500_000_000_000 + LIMIT:
                raise OSError("Reached the atlas data volume reserve")
            try:
                with http.head(url, timeout=(15, 45), headers=headers, allow_redirects=False) as head:
                    head.raise_for_status()
                    tag = head.headers["ETag"]
                    n = int(head.headers["Content-Length"])
                    if head.status_code != 200 or not 0 < n <= LIMIT or not re.fullmatch('"[^"]+"', tag):
                        raise ValueError("Expected a bounded file with a strong validator")
                    receipt = dict(url=url, etag=tag, bytes=n, last_modified=head.headers["Last-Modified"])
                    write_once(checkpoint, receipt)
                start = partial.stat().st_size if partial.exists() else 0
                if start > n or (path.exists() and partial.exists()):
                    raise ValueError("Invalid saved byte range")
                if start < n and not path.exists():
                    request = {**headers, "If-Match": tag}
                    if start:
                        request["Range"] = f"bytes={start}-"
                    with http.get(url, timeout=(15, 90), headers=request,
                                  stream=True, allow_redirects=False) as response:
                        response.raise_for_status()
                        validate_response(start, response.status_code, response.headers, receipt)
                        with partial.open("ab" if start else "xb") as out:
                            for data in response.iter_content(1024*1024):
                                if out.tell() + len(data) > n:
                                    raise ValueError("Exceeded expected source length")
                                out.write(data)
                captured = path if path.exists() else partial
                if captured.stat().st_size != n:
                    raise OSError("Short raster download")
                if path.suffix == ".zip":
                    with zipfile.ZipFile(captured) as z:
                        if z.testzip() is not None:
                            raise ValueError(f"ZIP CRC error in {path.name}")
                else:
                    with captured.open("rb") as f:
                        if f.read(4) not in (b"II*\x00", b"II+\x00", b"MM\x00*", b"MM\x00+"):
                            raise ValueError("Missing TIFF signature")
                receipt.update(sha256=digest(captured), retrieved=datetime.now(timezone.utc).isoformat())
                if captured == partial:
                    if path.exists():
                        raise ValueError("Concurrent transfer to the same destination")
                    partial.rename(path)
                write_once(meta, receipt)
                return verify(root, key)
            except (requests.RequestException, OSError) as error:
                print("retry", key, attempt + 1, str(error)[:135], flush=True)
                if attempt == 4:
                    raise
                time.sleep(3*2**attempt)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("collection", choices=("elevation", "change"))
    parser.add_argument("--fetch", action="store_true")
    opt = parser.parse_args()
    root = opt.base.resolve(strict=True)
    if not (root / "structure").is_dir():
        parser.error("Expected the external atlas root")
    order = DEM_KEYS if opt.collection == "elevation" else tuple(reversed(YEARS))
    records = {}
    with ThreadPoolExecutor(max_workers=2) as pool:
        jobs = {k: pool.submit(save if opt.fetch else verify, root, k) for k in order}
        for k, job in jobs.items():
            record = job.result()
            records[str(k)] = record
            print(k, record["bytes"], record["sha256"], flush=True)
    manifest = root / "structure" / (opt.collection + "-sources.json")
    if opt.fetch:
        write_once(manifest, records)
    if json.loads(manifest.read_bytes()) != records:
        raise ValueError("Manifest differs")
    print(len(records), "checked", sum(v["bytes"] for v in records.values()), "bytes", digest(manifest))
