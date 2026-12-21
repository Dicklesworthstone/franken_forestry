"""Lossless four-band image frames with co-located validity and date codes.

The aerial frames load separately from the point and satellite data.
A left-to-right integer difference reduces image size. No display gamma,
stretch, averaging or lossy compression affects any stored observation.
"""
import base64
from dataclasses import dataclass

import numpy as np

from atlas_naip import FEEDS, sha
from atlas_naip_calendar import SPECIAL, Window, counts, unpack
from atlas_naip_images import decode
from atlas_naip_plan import export_url, window_boxes
from atlas_naip_zones import CALENDAR
from atlas_payload import KEY, encode, decode as unpack_arrays


@dataclass(frozen=True)
class Photo:
    bands: np.ndarray
    valid: np.ndarray
    dates: np.ndarray
    days: list[str]


def script(key, feed, packet):
    if not KEY.fullmatch(key) or feed not in FEEDS:
        raise ValueError("Invalid flight address")
    return (b'window.aerialRecord("'+key.encode()+b'","'+feed.encode()+b'","'
            + base64.b64encode(packet)+b'");\n')


def delta(bands):
    coded = bands.copy(order="C")
    np.subtract(bands[:, :, 1:], bands[:, :, :-1], out=coded[:, :, 1:])
    return coded


def photo_packet(meta, photo):
    prefix = dict(meta, calendar=CALENDAR, dates=photo.days)
    layers = dict(delta=delta(photo.bands), valid=np.packbits(photo.valid), dates=photo.dates)
    packet = encode(prefix, layers)
    header, arrays = unpack_arrays(packet)
    if header != prefix or set(layers) != set(arrays):
        raise ValueError("Different photo descriptor")
    restored = restore(arrays, photo.days)
    for name in ("bands", "dates", "valid"):
        if not np.array_equal(getattr(photo, name), getattr(restored, name)):
            raise ValueError(f"Different {name} on photo replay")
    return packet


def restore(arrays, days):
    bands, dates, valid = (arrays[k] for k in ("delta", "dates", "valid"))
    if (bands.shape != (4, *dates.shape) or dates.ndim != 2
            or valid.shape != ((dates.size+7)//8,) or not dates.size
            or any(a.dtype != np.uint8 for a in (bands, dates, valid))
            or len(days) >= 254 or days != sorted(set(days))
            or np.any((dates > len(days)) & (dates < 254))):
        raise ValueError("Wrong photo grid, day labels or mask")
    unpacked = np.unpackbits(valid)
    if unpacked[dates.size:].any():
        raise ValueError("Invalid trailing mask bits")
    valid = unpacked[:dates.size].reshape(dates.shape).astype(bool)
    return Photo(bands.cumsum(axis=2, dtype="u1"), valid, dates, days)


def mosaic(db, key, item, feed, sources, inventory):
    """Place each exact integer box in the common window, with no resampling."""
    win = Window.from_plan(item)
    if list(window_boxes(item["window"])) != item["boxes"]:
        raise ValueError("Different photo partition")
    bands = np.zeros((4, win.rows, win.columns), dtype=np.uint8)
    valid = np.zeros((win.rows, win.columns), dtype=bool)
    boxes = []
    objects = {}
    for i, (box, ids) in enumerate(zip(item["boxes"], item["flights"][feed], strict=True)):
        if not ids:
            boxes.append(None)
            continue
        addr = f"{feed}/{key}/{i}"
        url = export_url(feed, dict(box=box, images=ids))
        raw = db.get(addr, url)
        digest = inventory[addr]["sha256"]
        if digest != sha(raw):
            raise ValueError("Imagery changed while assembling window")
        values, mask = decode(raw, box)
        x0, y0, x1, y1 = box
        rows, cols = slice(win.y-y1, win.y-y0), slice(x0-win.x, x1-win.x)
        bands[:, rows, cols] = values
        valid[rows, cols] = mask
        boxes.append(dict(box=box, ids=ids, sha256=digest))
        for oid in ids:
            tile = sources[str(oid)]
            if tile["oid"] != oid:
                raise ValueError("Wrong image object")
            objects[str(oid)] = tile
    return bands, valid, boxes, objects


def observation(db, key, item, feed, sources, inventory, rec, cal, blob):
    win = Window.from_plan(item)
    layer = rec["campaigns"][feed]
    days = cal["groups"][layer["item"]]["dates"]
    codes = unpack(blob, layer["raster"], win)
    inside = unpack(blob, rec["inside"], win)
    if counts(codes, inside, days) != layer["counts"]:
        raise ValueError("Acquisition calendar does not match the treatment")
    bands, valid, boxes, objects = mosaic(db, key, item, feed, sources, inventory)
    photo = Photo(bands, valid, codes, days)
    meta = dict(id=key, feed=feed, state=item["state"], window=item["window"], boxes=boxes,
                objects=objects, calendar_item=layer["item"], feature_ids=layer["ids"])
    return meta, photo, inside


def ratio(bands, valid):
    red, nir = bands[0].astype("f8"), bands[3].astype("f8")
    denominator = red+nir
    values = np.full(valid.shape, np.nan)
    return np.divide(nir-red, denominator, out=values, where=valid & (denominator > 0))


def describe(meta, photo, inside, year):
    area = (inside != 0)
    support = area & photo.valid
    hist = counts(photo.dates, support, photo.days)
    known = [k for k in hist if k not in SPECIAL.values()]
    values = ratio(photo.bands, support)
    n = int(np.isfinite(values).sum())
    pixels = int(support.sum())
    means = {name: float(np.mean(band[support])) if pixels else None
             for name, band in zip(("red", "green", "blue", "nir"), photo.bands, strict=True)}
    return dict(activity_cn=meta["id"], campaign=year, feed=meta["feed"],
                first=min(known, default=""), last=max(known, default=""), days=len(known),
                nominal_m=sorted({r["nominal_m"] for r in meta["objects"].values()}),
                centers=int(area.sum()), valid=pixels, dated=sum(hist[d] for d in known),
                conflicting=hist.get("conflict", 0), undated=hist.get("undated", 0),
                unmapped=hist.get("gap", 0), **means, ratio_points=n,
                mean_ratio=float(np.nansum(values)/n) if n else None)
