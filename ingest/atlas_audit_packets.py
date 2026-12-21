"""Read a saved aerial frame as bytes without a browser or GIS library.

The source GeoTIFF reader has its own checksums for each rectangular block.
Here we rebuild those blocks from the browser data using only integer byte
operations, then use the unrounded observations to check the CSV.
"""
from array import array
import base64
from collections import Counter
from datetime import date
import hashlib
from itertools import accumulate, repeat
import json
from math import prod
from operator import and_
import zlib

from atlas_verify_history import require


LIMIT = 80 * 1024 * 1024


def digest(body):
    return hashlib.sha256(body).hexdigest()


def inflate(data, limit, bits):
    stream = zlib.decompressobj(bits)
    result = stream.decompress(data, limit+1)
    require(stream.eof and not stream.unused_data and len(result) <= limit, "Invalid packed length")
    return result


def raster(blob, descriptor, n):
    at, size = descriptor["offset"], descriptor["length"]
    require(at >= 0 and 0 < size <= len(blob)-at, "Invalid grid extent")
    data = inflate(blob[at:at+size], n, 15)
    require(len(data) == n and digest(data) == descriptor["sha256"], "Incorrect grid")
    return data


def literal(data, pin, key, feed=None):
    """Reject any text other than the one callback, even in a file-only audit."""
    name = 'flightIndex' if feed is None else 'aerialRecord'
    fields = [key] if feed is None else [key, feed]
    left = ('window.'+name+'("'+ '","'.join(fields)+'","').encode()
    right = b'");\n'
    require(data.startswith(left) and data.endswith(right), "Unexpected script")
    body = base64.b64decode(data[len(left):-len(right)], validate=True)
    require(digest(body) == pin, "Different packet hash")
    return body


def packet(data, pin, key, shapes, feed=None):
    """Parse one literal callback. Never execute text read from an asset."""
    data = inflate(literal(data, pin, key, feed), LIMIT, 31)
    n = int.from_bytes(data[:4], "little")
    require(0 < n <= len(data)-4 and n % 4 == 0, "Invalid metadata extent")
    meta = json.loads(data[4:n+4])
    require(meta.pop("version") == 1 and meta["id"] == key and meta.get("feed") == feed, "Different activity")
    layout = meta.pop("layout")
    require(layout.keys() == shapes.keys(), "Different layer set")
    parsed, offset = {}, 0
    for k, dims in shapes.items():
        begin = (offset+3)//4*4
        end = begin+prod(dims)
        require(layout[k] == ["|u1", begin, dims] and end <= len(data)-4-n, "Different array layout")
        require(not any(data[4+n+offset:4+n+begin]), "Nonzero padding")
        parsed[k] = memoryview(data)[4+n+begin:4+n+end]
        offset = end
    require(4+n+offset == len(data), "Trailing data")
    return meta, parsed


def bands(delta, width):
    """Undo each horizontal difference row using integers modulo 256."""
    require(width > 0 and len(delta) % (4*width) == 0, "Incomplete bands")
    size = len(delta)//4
    for band in range(4):
        start = band*size
        cells = bytearray()
        for j in range(start, start+size, width):
            cells.extend(map(and_, accumulate(delta[j:j+width]), repeat(255)))
        yield cells


def bits(mask, size):
    """The highest bit is the first pixel. The frame may end between bytes."""
    n = len(mask)*8
    require(0 <= n-size < 8 and size > 0, "Mask length")
    values = bin(int.from_bytes(mask, "big"))[2:].zfill(n).encode()
    require(b"1" not in values[size:], "Mask padding")
    return values[:size]


def packed(mask):
    return int(mask.ljust((len(mask)+7)//8*8, b"0"), 2).to_bytes((len(mask)+7)//8, "big")


def block(data, window, box):
    x, y, right, top = box
    col, row = x-int(window["left"]), int(window["top"])-top
    w, h = right-x, top-y
    stride = 3*window["width"]
    require(0 <= col < col+w <= stride and 0 <= row < row+h <= window["height"]*3, "Invalid block")
    if col == 0 and row == 0 and len(data) == h*w:
        return data
    return b"".join(data[pos:pos+w] for pos in range(row*stride+col, (row+h)*stride+col, stride))


def check_blocks(meta, channels, mask, captures):
    """Prove the same four full bands and support mask as in each TIFF."""
    for i, row in enumerate(meta["boxes"]):
        shot = captures[f'{meta["feed"]}/{meta["id"]}/{i}']
        require(row["sha256"] == shot["sha256"] and row["box"] == shot["box"], "Different export")
        sha = hashlib.sha256()
        for channel in channels:
            sha.update(block(channel, meta["window"], row["box"]))
        valid = block(mask, meta["window"], row["box"])
        require(sha.hexdigest() == shot["bands_sha256"] and digest(packed(valid)) == shot["mask_sha256"]
                and len(valid) == shot["pixels"] and valid.count(b"1") == shot["measured"], "Changed TIFF pixels")


def describe(footprint, dates, days, valid, channels):
    red, green, blue, nir = channels
    reds = greens = blues = ir = n = count = 0
    total = 0.
    hist = Counter()
    at = footprint.find(1)
    while at != -1:
        if valid[at] == 49:  # ASCII 1
            count += 1
            hist[dates[at]] += 1
            r, x = red[at], nir[at]
            reds += r
            greens += green[at]
            blues += blue[at]
            ir += x
            if r+x:
                total += (x-r)/(r+x)
                n += 1
        at = footprint.find(1, at+1)
    known = [days[i-1] for i in hist if 1 <= i <= len(days)]
    gap, undated, conflict = hist[0], hist[254], hist[255]
    means = [x/count if count else None for x in (reds, greens, blues, ir)]
    return dict(first=min(known, default=""), last=max(known, default=""), days=len(known),
                centers=footprint.count(1), valid=count, dated=count-gap-conflict-undated, unmapped=gap,
                undated=undated, conflicting=conflict, red=means[0], green=means[1], blue=means[2], nir=means[3],
                ratio_points=n, mean_ratio=total/n if n else None)


def observations(red, infrared, valid, dates, days, width):
    """Return one value and ordinal day per 3 m center. A zero day is unknown."""
    values, acquired = array("d"), array("i")
    days = [0, *(date.fromisoformat(d).toordinal() for d in days)]
    for row in range(1, len(red)//width, 3):
        for i in range(row*width+1, (row+1)*width, 3):
            numerator, denom = infrared[i]-red[i], infrared[i]+red[i]
            values.append(numerator/denom if denom and valid[i] == 49 else float("nan"))
            acquired.append(days[dates[i]] if dates[i] < len(days) else 0)
    return values, acquired
