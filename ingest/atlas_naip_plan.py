"""Plan exact-source NAIP exports on a 1 m grid nested in the activity windows.

Use the relevant state campaign only. Every export locks the public image
object IDs. Catalog dates are provisional tags. Seamline dates are separate.
No implicit use of the most recent image, county mosaic or map cache.
"""
import argparse
import json
from pathlib import Path
from urllib.parse import urlencode

import numpy as np
from pyproj import Transformer
import shapely as sh

from atlas_naip import AREAS, FEEDS, Archive, endpoint, pack, query, records, sha, verify_service
from lidar_footprints import activities, project
from lidar_surfaces import grid_window, inventory, write


def footprints(db, feed, area):
    verify_service(json.loads(db.get(feed+"/info", endpoint(feed)+"?f=pjson")))
    result = list(records(feed, area, json.loads(db.get(feed+"/"+area, query(feed, area)))))
    polygons = []
    for row in result:
        rings = row.pop("rings")
        if len(rings) != 1:
            raise ValueError(f"Unexpected geometry at {row['name']}")
        shape = sh.Polygon(rings[0])
        if shape.is_empty or not shape.is_valid or not shape.area > 0:
            raise ValueError(f"Invalid geometry at {row['name']}")
        polygons.append(shape)
    return result, project(polygons, 4326, 5070) if polygons else []


def window_boxes(win):
    # Exact integer edges, including for the very largest activities.
    left, top = int(win["left"]), int(win["top"])
    if (left != win["left"] or top != win["top"] or
            type(win["width"]) is not int or type(win["height"]) is not int or
            win["width"] <= 0 or win["height"] <= 0):
        raise ValueError("Misaligned window")
    right, bottom = left+3*win["width"], top-3*win["height"]
    for y in range(top, bottom, -2400):
        for x in range(left, right, 2400):
            yield [x, max(bottom, y-2400), min(x+2400, right), y]


def export_url(feed, obj):
    box = obj["box"]
    width, height = box[2]-box[0], box[3]-box[1]
    ids = obj["images"]
    if (not ids or sorted(set(ids)) != ids or any(type(n) is not int or n < 1 for n in ids)
            or len(ids) > 20 or not all(type(x) is int for x in box)
            or not (1 <= width <= 2400 and 1 <= height <= 2400)):
        raise ValueError("Invalid image export request")
    rule = dict(mosaicMethod="esriMosaicLockRaster", lockRasterIds=ids, mosaicOperation="MT_FIRST")
    args = dict(f="image", bbox=",".join(map(str, box)), bboxSR=5070, imageSR=5070,
                size=f"{width},{height}", format="tiff", compression="LZ77", pixelType="U8",
                bandIds="0,1,2,3", interpolation="RSP_NearestNeighbor",
                mosaicRule=pack(rule), adjustAspectRatio="false")
    return endpoint(feed)+"/exportImage?"+urlencode(args)


def windows(base):
    events, geoms = activities(base)
    _, grid = inventory(base)
    output = {}
    # The LCMS file uses the WGS84 Albers definition. Check its numerical
    # agreement with the NAD83 5070 request coordinates across the actual
    # vertices, including multipart polygons. Do not describe this as
    # independent orthorectification accuracy.
    align = Transformer.from_crs(grid["crs"], 5070, always_xy=True)
    maximum = 0.
    for area in AREAS:
        keys = sorted(k for k, r in events.items() if r["state"] == area)
        geographic = [geoms[k] for k in keys]
        envelope = sh.box(*AREAS[area])
        if not all(sh.covers(envelope, geographic)):
            raise ValueError(f"Missing search coverage {area}")
        projected = project(geographic, 4326, grid["crs"])
        x, y = sh.get_coordinates(projected).T
        u, v = align.transform(x, y, errcheck=True)
        maximum = max(maximum, float(np.hypot(x-u, y-v).max()))
        for k, polygon in zip(keys, projected, strict=True):
            win = grid_window(polygon, grid)
            output[k] = dict(state=area, window=win, boxes=list(window_boxes(win)), flights={})
    if maximum > .01 or output.keys() != events.keys():
        raise ValueError("Incompatible projections or missing activities")
    print("Largest vertex transform difference, metres", maximum)
    return output


def join(activities, area, feed, result, shapes):
    tree = sh.STRtree(shapes)
    used = set()
    n = 0
    pixels = 0
    for key, activity in activities.items():
        if activity["state"] != area:
            continue
        sources = []
        for box in activity["boxes"]:
            rect = sh.box(*box)
            matches = tree.query(rect, predicate="intersects")
            ids = sorted(result[j]["oid"] for j in matches if sh.intersection(shapes[j], rect).area > 0)
            # Preserve empty footprints explicitly. A partially covered
            # box is measured again against the actual image mask.
            if ids:
                export_url(feed, dict(box=box, images=ids))
                n += 1
                pixels += int(rect.area)
            sources.append(ids)
            used.update(ids)
        activity["flights"][feed] = sources
    print(area, feed, "tiles", len(used), "requests", n, "pixels", pixels, flush=True)
    return {str(r["oid"]): r for r in result if r["oid"] in used}


def requests_for(plan):
    for feed in FEEDS:
        for key, r in sorted(plan["activities"].items()):
            if feed not in r["flights"]:
                continue
            for i, (box, ids) in enumerate(zip(r["boxes"], r["flights"][feed], strict=True)):
                if ids:
                    yield f"{feed}/{key}/{i}", export_url(feed, dict(box=box, images=ids)), box


def build(base):
    folder = base/"structure"/"aerial"
    rows = windows(base)
    images = {}
    with Archive(folder/"catalog.sqlite") as db:
        captures = db.inventory()
        if len(captures) != len(FEEDS)*(1+len(AREAS)):
            raise ValueError("Incomplete campaign search")
        for feed in FEEDS:
            selected = {}
            for area in AREAS:
                info, shapes = footprints(db, feed, area)
                if not info:
                    continue
                current = join(rows, area, feed, info, shapes)
                if selected.keys() & current.keys():
                    raise ValueError("Ambiguous survey objects")
                selected.update(current)
            if selected:
                images[feed] = selected
    if {len(r["flights"]) for r in rows.values()} != {8}:
        raise ValueError("Expected eight campaigns in each state")
    plan = dict(activities=rows, images=images, catalog=captures, output_m=1, epsg=5070)
    data = pack(plan)
    write(folder/"windows.json", data)
    print("requests", sum(1 for _ in requests_for(plan)), "catalog objects",
          sum(len(x) for x in images.values()), "activities", len(rows), "plan", sha(data))


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("base", type=Path)
    build(p.parse_args().base)
