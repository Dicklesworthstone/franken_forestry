"""Offline tests of source selection, locked images, dates and support."""
from importlib.util import find_spec
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from urllib.parse import parse_qs, urlsplit

from atlas_naip import Archive, endpoint, records, verify_service
from atlas_naip_dates import campaign, date_text, parse

GIS = all(find_spec(x) for x in ("numpy", "rasterio", "shapely", "pyproj", "scipy"))
if GIS:
    import numpy as np
    from rasterio import Affine
    from rasterio.io import MemoryFile
    import shapely as sh

    from atlas_naip_plan import window_boxes, export_url
    from atlas_naip_images import decode
    from atlas_naip_calendar import Dates, Window, counts, frame, unpack


class Catalog(unittest.TestCase):
    def test_url_and_digest_identity(self):
        with tempfile.TemporaryDirectory() as tmp:
            file = Path(tmp)/"data.sqlite"
            with self.assertRaises(sqlite3.OperationalError):
                Archive(file)
            with Archive(file, True) as db:
                db.add("key", "url", b"123")
                with self.assertRaises(sqlite3.IntegrityError):
                    db.add("key", "url", b"xyz")
            with Archive(file) as db:
                self.assertEqual(db.get("key", "url"), b"123")
                for pair in (("key", "other"), ("absent", "url")):
                    with self.assertRaises(ValueError):
                        db.get(*pair)
            with Archive(file, True) as db:
                with db.db:
                    db.db.execute("update captures set body=?", (b"124",))
                with self.assertRaises(ValueError):
                    db.get("key", "url")

    def test_campaign_rollover_without_delivery_or_overview(self):
        a = dict(name="m_3209364_ne_15_030_20220131_20220324", st="LA", objectid=47,
                 year=2021, category=1, resolution=.3, public="yes")
        doc = dict(spatialReference={"wkid": 4326}, geometryType="esriGeometryPolygon",
                   features=[{"attributes": {"name": "overview.tif"}},
                             {"attributes": a, "geometry": {"rings": [[]]}}])
        row, = records("2021", "LA", doc)
        self.assertEqual((row["date"], row["nominal_m"]), ("2022-01-31", .3))
        self.assertEqual(list(records("2021", "TX", doc)), [])
        for key, value in (("resolution", 1), ("objectid", True), ("public", "no"), ("year", 2022)):
            original = a[key]
            a[key] = value
            with self.assertRaises(ValueError):
                list(records("2021", "LA", doc))
            a[key] = original
        with self.assertRaises(ValueError):
            list(records("2021", "LA", dict(doc, exceededTransferLimit=True)))
        doc["features"].append(doc["features"][1])
        with self.assertRaises(ValueError):
            list(records("2021", "LA", doc))

    def test_source_order(self):
        spec = dict(bandCount=4, pixelType="U8", capabilities="Image,Catalog",
                    maxImageHeight=5000, maxImageWidth=6000)
        verify_service(spec)
        for bad in (dict(bandCount=3), dict(capabilities="Image"), dict(pixelType="U16")):
            with self.assertRaises(ValueError):
                verify_service(dict(spec, **bad))
        with self.assertRaises(ValueError):
            endpoint("../unknown")
        self.assertEqual(campaign("current/TX")[0], 2024)
        self.assertEqual(campaign("current/LA")[0], 2025)
        with self.assertRaises(ValueError):
            campaign("2015/TX")

    def test_date_formats_and_missingness(self):
        for raw in ("2010-06-01", "20100601", "06/01/2010", 1275350400000):
            self.assertEqual(date_text(raw), "2010-06-01")
        item = dict(properties={"OID": 7, "IDATE": None},
                    geometry=dict(type="Polygon", coordinates=[[[0, 0], [0, 1], [1, 0], [0, 0]]]))
        self.assertIsNone(parse(item, 2017, "oid")["date"])
        for value in (False, "2010-01-01", "20170230", 0):
            item["properties"]["IDATE"] = value
            with self.assertRaises(ValueError):
                parse(item, 2017, "oid")


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class FlightGrid(unittest.TestCase):
    def test_bounding_boxes_tile_without_overlap(self):
        win = dict(width=801, height=900, left=10., top=3000.)
        items = list(window_boxes(win))
        self.assertEqual(items, [[10, 600, 2410, 3000], [2410, 600, 2413, 3000],
                                 [10, 300, 2410, 600], [2410, 300, 2413, 600]])
        args = parse_qs(urlsplit(export_url("2015", dict(box=items[-1], images=[3, 4]))).query)
        self.assertEqual(args["size"], ["3,300"])
        self.assertEqual(args["bandIds"], ["0,1,2,3"])
        self.assertEqual(json.loads(args["mosaicRule"][0])["lockRasterIds"], [3, 4])
        for ids in ([], [0], [True], [4, 3], [3, 3], list(range(1, 22))):
            with self.assertRaises(ValueError):
                export_url("2015", dict(box=items[0], images=ids))
        for bad in (dict(top=.1), dict(width=0), dict(height=True)):
            with self.assertRaises(ValueError):
                list(window_boxes(dict(win, **bad)))

    def test_ambiguous_and_mixed_dates_remain_distinct(self):
        polygon = sh.box(0, 0, 2, 1)
        shapes = [polygon, sh.box(1, 0, 3, 1), sh.box(2, 0, 4, 1), sh.box(5, 0, 6, 1)]
        a, b = "2021-11-01", "2022-01-02"
        rows = [dict(id=i, date=v) for i, v in enumerate([a, a, b, None])]
        w = Window(0, 1, 1, 6)
        for reverse in (1, -1):
            table = Dates(rows[::reverse], shapes[::reverse])
            data, used = table.grid(w)
            self.assertEqual(sorted(used), [0, 1, 2, 3])
            self.assertEqual(data.tolist(), [[1, 1, 255, 2, 0, 254]])
            self.assertEqual(counts(data, np.ones_like(data), table.dates),
                             {a: 2, b: 1, "conflict": 1, "gap": 1, "undated": 1})
            archive = bytearray()
            entry = frame(archive, data)
            self.assertEqual(unpack(archive, entry, w).tolist(), data.tolist())
            for bad in (dict(length=entry["length"]-1), dict(offset=-1), dict(sha256="")):
                with self.assertRaises(ValueError):
                    unpack(archive, dict(entry, **bad), w)

    def test_footprint_holes_and_multipart(self):
        win = Window(0, 4, 4, 6)
        outer = sh.difference(sh.box(0, 0, 4, 4), sh.box(1, 1, 3, 3))
        area = sh.union(outer, sh.box(5, 0, 6, 2))
        self.assertEqual(int(win.centers(area).sum()), 14)

    def test_export_all_bands_mask_and_alignment(self):
        def export(data):
            with MemoryFile() as f:
                with f.open(driver="GTiff", width=4, height=1, count=len(data), dtype="uint8",
                            transform=Affine(1, 0, 4, 0, -1, 10), crs=5070) as t:
                    t.write(data)
                return f.read()

        data = np.array([[[0, 255, 0, 10]], [[0, 255, 0, 20]],
                         [[0, 255, 0, 30]], [[0, 255, 5, 40]]], dtype="u1")
        image, mask = decode(export(data), [4, 9, 8, 10])
        self.assertEqual(image.tolist(), data.tolist())
        self.assertEqual(mask.tolist(), [[False, False, True, True]])
        for bad in (data[:3], np.zeros_like(data)):
            with self.assertRaises(ValueError):
                decode(export(bad), [4, 9, 8, 10])
        with self.assertRaises(ValueError):
            decode(export(data), [5, 9, 9, 10])


if __name__ == "__main__":
    unittest.main()
