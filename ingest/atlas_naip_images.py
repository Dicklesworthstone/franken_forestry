"""Harvest U8 R/G/B/NIR map exports for preplanned public FACTS windows.

At most two exports in flight, one start per second across the services.
Replay from retained GeoTIFF bytes by default. The underlying federal
mosaics are mutable, so a fresh pull is a different acquisition.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import time

import numpy as np
from rasterio import Affine
from rasterio.io import MemoryFile

from atlas_naip import Archive, fetch, pack, sha
from atlas_naip_plan import requests_for
from lidar_surfaces import write

WINDOWS = "2d19ad99b69ab5ab23cea4cf308bd3b6c68945d04ca5801a223df8d27ffdecb6"


def read_plan(root):
    data = (root/"windows.json").read_bytes()
    if sha(data) != WINDOWS:
        raise ValueError("Different aerial window plan")
    return json.loads(data)


def decode(raw, box):
    """Validate the served projection, band set, extent, resolution and mask."""
    left, bottom, right, top = box
    with MemoryFile(raw) as f, f.open() as ds:
        if (ds.driver != "GTiff" or ds.crs is None or ds.crs.to_epsg() != 5070
                or ds.width != right-left or ds.height != top-bottom
                or ds.transform != Affine(1, 0, left, 0, -1, top)
                or ds.dtypes != ("uint8",)*4):
            raise ValueError(f"Incompatible export at {box}: {ds.shape}, {ds.crs}, {ds.transform}, {ds.dtypes}")
        bands = ds.read()
        valid = np.all(ds.read_masks() != 0, axis=0)
    # All-band zero/white is ambiguous even when the service omits a mask.
    valid &= np.any(bands != 0, axis=0) & np.any(bands != 255, axis=0)
    if not np.any(valid):
        raise ValueError(f"Empty imagery at {box}")
    return bands, valid


def check(key, data, box):
    bands, mask = decode(data, box)
    return dict(key=key, pixels=mask.size, measured=int(mask.sum()),
                bands_sha256=sha(bands.tobytes()), mask_sha256=sha(np.packbits(mask).tobytes()))


def download(db, jobs):
    def capture(job):
        key, url, box = job
        body = fetch(url, binary=True)
        return body, check(key, body, box)

    submitted = 0.
    todo = iter(jobs)
    started = time.monotonic()
    size, missing, pixels = 0, 0, 0
    active = {}
    consecutive = 0
    done = 0
    failures = []
    with ThreadPoolExecutor(max_workers=2) as pool:
        while True:
            while len(active) < 2:
                job = next(todo, None)
                if not job:
                    break
                time.sleep(max(0., 1.-(time.monotonic()-submitted)))
                active[pool.submit(capture, job)] = job
                submitted = time.monotonic()
            if not active:
                break
            future = next(iter(active))
            key, url, _ = active.pop(future)
            done += 1
            try:
                data, stats = future.result()
            except (ValueError, OSError) as e:
                print("unavailable", key, str(e)[:180], flush=True)
                consecutive += 1
                failures.append(key)
                if consecutive >= 3:
                    raise RuntimeError("Repeated failures, stopping acquisition") from e
                continue
            db.add(key, url, data)
            consecutive = 0
            size += len(data)
            pixels += stats["pixels"]
            missing += stats["pixels"]-stats["measured"]
            if done <= 2 or done % 50 == 0 or done == len(jobs) or len(jobs) <= 40:
                print("examined", done, "of", len(jobs), "bytes", size, "pixels", pixels, "ambiguous", missing,
                      "failures", len(failures), "seconds", round(time.monotonic()-started, 1), key, flush=True)
    if failures:
        raise RuntimeError(f"{len(failures)} missing imagery exports")


def run(root, *, online=False, ids=None, limit=None):
    plan = read_plan(root)
    all_jobs = list(requests_for(plan))
    jobs = {k: (u, b) for k, u, b in all_jobs}
    if len(all_jobs) != len(jobs) or len(jobs) != 11208:
        raise ValueError("Duplicate or incomplete imagery addresses")
    if ids and (len(ids) != len(set(ids)) or not set(ids) <= plan["activities"].keys()):
        raise ValueError("Unknown or repeated activity ID")
    if limit is not None and (not online or limit <= 0):
        raise ValueError("Limit applies only to a positive number of retrievals")

    with Archive(root/"photos.sqlite", online) as db:
        seen = db.inventory()
        if not seen.keys() <= jobs.keys() or any(r["url"] != jobs[k][0] for k, r in seen.items()):
            raise ValueError("Retained imagery belongs to a different plan")
        selected = [j for j in all_jobs if not ids or j[0].split("/")[1] in ids]
        if online:
            todo = [j for j in selected if j[0] not in seen][:limit]
            print("retained", len(seen), "new requests", len(todo), flush=True)
            download(db, todo)
            return
        receipts = {}
        for i, (key, url, box) in enumerate(selected, 1):
            data = db.get(key, url)
            receipts[key] = dict(**seen[key], **check(key, data, box), box=box)
            if i % 250 == 0:
                print("decoded", i, "of", len(selected), flush=True)
        result = pack(dict(windows=WINDOWS, captures=receipts))
        if ids is None:
            write(root/"images.json", result)
        print("replayed", len(receipts), "exports", "bytes", sum(r["bytes"] for r in receipts.values()),
              "pixels", sum(r["pixels"] for r in receipts.values()),
              "measured", sum(r["measured"] for r in receipts.values()), "manifest", sha(result))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("base", type=Path)
    p.add_argument("--fetch", action="store_true")
    p.add_argument("--ids", nargs="+")
    p.add_argument("--limit", type=int)
    args = p.parse_args()
    run(args.base/"structure"/"aerial", online=args.fetch, ids=args.ids, limit=args.limit)
