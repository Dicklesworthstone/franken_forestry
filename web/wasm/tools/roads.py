"""Builds the Sabine County road network the browser routes over, from the Census Bureau's public TIGER/Line files.

    python3 -I web/wasm/tools/roads.py FOLDER > web/wasm/data/roads.json

FOLDER holds roads.zip (tl_2025_48403_roads), water.zip (tl_2025_48403_areawater), places.zip (tl_2025_48_place) and
county.zip (cb_2024_us_county_500k). Roads that share a vertex are joined there; a chain with no junction becomes one
edge. Edge lengths are geodesic on GRS80, in whole millimetres. Needs only the standard library.
"""
import collections
import json
import math
import pathlib
import struct
import sys
import zipfile

A, F = 6378137.0, 1 / 298.257222101
B = A * (1 - F)
FIPS = "48403"


def geodesic(p, q):
    """Vincenty's inverse formula, in metres."""
    if p == q:
        return 0.0
    u1, u2 = (math.atan((1 - F) * math.tan(math.radians(v[1]))) for v in (p, q))
    d = math.radians(q[0] - p[0])
    lam = d
    s1, c1, s2, c2 = math.sin(u1), math.cos(u1), math.sin(u2), math.cos(u2)
    for _ in range(100):
        ss = math.hypot(c2 * math.sin(lam), c1 * s2 - s1 * c2 * math.cos(lam))
        cs = s1 * s2 + c1 * c2 * math.cos(lam)
        sigma = math.atan2(ss, cs)
        sa = c1 * c2 * math.sin(lam) / ss
        ca = 1 - sa * sa
        cm = cs - 2 * s1 * s2 / ca if ca else 0.0
        c = F / 16 * ca * (4 + F * (4 - 3 * ca))
        new = d + (1 - c) * F * sa * (sigma + c * ss * (cm + c * cs * (2 * cm * cm - 1)))
        if abs(new - lam) < 1e-12:
            break
        lam = new
    u = ca * (A * A - B * B) / (B * B)
    k = 1 + u / 16384 * (4096 + u * (-768 + u * (320 - 175 * u)))
    m = u / 1024 * (256 + u * (-128 + u * (74 - 47 * u)))
    ds = m * ss * (cm + m / 4 * (cs * (2 * cm * cm - 1) - m / 6 * cm * (4 * ss * ss - 3) * (4 * cm * cm - 3)))
    return B * k * (sigma - ds)


def read(path):
    """Yields (attributes, parts) for each record of a zipped shapefile of lines or polygons."""
    z = zipfile.ZipFile(path)
    names = {n.rsplit(".", 1)[-1]: n for n in z.namelist() if n.endswith((".shp", ".dbf"))}
    dbf, shp = z.read(names["dbf"]), z.read(names["shp"])
    count, head, size = struct.unpack("<IHH", dbf[4:12])
    fields, at = [], 32
    while dbf[at] != 13:
        fields.append((dbf[at : at + 11].split(b"\0")[0].decode(), dbf[at + 16]))
        at += 32
    pos = 100
    for i in range(count):
        row, at = {}, head + i * size + 1
        for name, width in fields:
            row[name] = dbf[at : at + width].decode("utf-8", "replace").strip()
            at += width
        length = struct.unpack(">i", shp[pos + 4 : pos + 8])[0] * 2
        body = shp[pos + 8 : pos + 8 + length]
        pos += 8 + length
        parts = []
        if struct.unpack("<i", body[:4])[0] in (3, 5):
            np, n = struct.unpack("<2i", body[36:44])
            starts = [*struct.unpack(f"<{np}i", body[44 : 44 + 4 * np]), n]
            xy = struct.unpack(f"<{2 * n}d", body[44 + 4 * np : 44 + 4 * np + 16 * n])
            pts = [(round(xy[2 * j], 6), round(xy[2 * j + 1], 6)) for j in range(n)]
            parts = [pts[a:b] for a, b in zip(starts, starts[1:])]
        yield row, parts


def thin(pts, tol):
    """Douglas-Peucker, tolerance in metres, on local plane coordinates."""
    if len(pts) < 3:
        return pts
    (ax, ay), (bx, by) = pts[0], pts[-1]
    dx, dy = bx - ax, by - ay
    size = math.hypot(dx, dy)
    far, at = 0.0, 0
    for i in range(1, len(pts) - 1):
        x, y = pts[i][0] - ax, pts[i][1] - ay
        d = abs(x * dy - y * dx) / size if size else math.hypot(x, y)
        if d > far:
            far, at = d, i
    if far <= tol:
        return [pts[0], pts[-1]]
    return thin(pts[: at + 1], tol)[:-1] + thin(pts[at:], tol)


def main():
    folder = pathlib.Path(sys.argv[1])
    county = next(parts for row, parts in read(folder / "county.zip") if row["GEOID"] == FIPS)
    ring = max(county, key=len)
    west, east = min(p[0] for p in ring), max(p[0] for p in ring)
    south, north = min(p[1] for p in ring), max(p[1] for p in ring)
    mid = math.radians((south + north) / 2)
    e2 = F * (2 - F)
    w = math.sqrt(1 - e2 * math.sin(mid) ** 2)
    kx, ky = math.radians(1) * A * math.cos(mid) / w, math.radians(1) * A * (1 - e2) / w**3
    plane = lambda p: ((p[0] - west) * kx, (north - p[1]) * ky)
    whole = lambda pts: [round(v) for p in pts for v in p]

    lines = []
    for row, parts in read(folder / "roads.zip"):
        kind = row["MTFCC"]
        if kind in ("S1100", "S1200", "S1400", "S1500", "S1740"):
            lines += [(row["FULLNAME"], kind, p) for p in parts if len(p) > 1]
    # The file repeats a stretch once for each name it carries; keep the biggest road's copy of every segment.
    rank = {"S1100": 0, "S1200": 1, "S1400": 2, "S1740": 3, "S1500": 4}
    lines.sort(key=lambda r: (rank[r[1]], r[0].startswith("Co Rd"), r[0]))
    seen, links = set(), collections.defaultdict(list)
    for name, kind, pts in lines:
        for p, q in zip(pts, pts[1:]):
            key = (min(p, q), max(p, q))
            if p == q or key in seen:
                continue
            seen.add(key)
            links[p].append((q, name, kind))
            links[q].append((p, name, kind))
    # Keep the largest connected piece.
    left, best = set(links), set()
    while left:
        stack, group = [next(iter(left))], set()
        while stack:
            p = stack.pop()
            if p in group:
                continue
            group.add(p)
            stack += [q for q, *_ in links[p] if q not in group]
        left -= group
        best = max(best, group, key=len)
    joint = {p for p in best if len(links[p]) != 2 or links[p][0][2] != links[p][1][2]}
    edges, used = [], set()
    for p in sorted(joint):
        for q, name, kind in links[p]:
            if (p, q) in used:
                continue
            chain, names = [p, q], collections.Counter({name: 1})
            used.add((p, q))
            while chain[-1] not in joint:
                nxt, n, _ = next(l for l in links[chain[-1]] if l[0] != chain[-2])
                names[n] += 1
                chain.append(nxt)
            used.add((chain[-1], chain[-2]))
            edges.append((chain, names.most_common(1)[0][0], kind))
    # Drop short dead ends off local streets, then renumber.
    degree = collections.Counter(p for c, *_ in edges for p in (c[0], c[-1]))
    size = lambda c: sum(geodesic(a, b) for a, b in zip(c, c[1:]))
    rows = []
    for c, name, kind in edges:
        metres = size(c)
        if c[0] == c[-1] or (metres < 260 and kind != "S1200" and 1 in (degree[c[0]], degree[c[-1]])):
            continue
        rows.append((c, name, kind, metres))
    nodes = {}
    out = []
    names = {}
    for c, name, kind, metres in rows:
        a, b = (nodes.setdefault(p, len(nodes)) for p in (c[0], c[-1]))
        shape = thin([plane(p) for p in c], 18)
        out.append([a, b, round(metres * 1000), rank[kind], names.setdefault(name, len(names)), whole(shape[1:-1])])
    water = []
    for row, parts in read(folder / "water.zip"):
        if int(row["AWATER"]) > 250_000:
            water += [whole(thin([plane(p) for p in part], 40)) for part in parts if len(part) > 8]
    towns = [[row["NAME"], *whole([plane((float(row["INTPTLON"]), float(row["INTPTLAT"])))])] for row, _ in read(folder / "places.zip")
             if west < float(row["INTPTLON"]) < east and south < float(row["INTPTLAT"]) < north]
    json.dump({
        "source": "U.S. Census Bureau, TIGER/Line 2025, Sabine County, Texas",
        "size": [round((east - west) * kx), round((north - south) * ky)],
        "nodes": whole([plane(p) for p in nodes]), "edges": out, "names": list(names),
        "county": whole(thin([plane(p) for p in ring], 60)), "water": water, "towns": towns,
    }, sys.stdout, separators=(",", ":"))
    print()
    kinds = collections.Counter(r[2] for r in rows)
    print(f"{len(nodes)} nodes, {len(out)} edges, {sum(r[3] for r in rows) / 1609.344:.0f} miles, {kinds}, {len(water)} water shapes, towns {towns}", file=sys.stderr)


sys.setrecursionlimit(20000)
main()
