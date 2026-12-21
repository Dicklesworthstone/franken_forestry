"""Portable aerial verification with altered inputs and hand-calculated contrasts."""
import base64
from datetime import date
import gzip
import json
import unittest
import zlib

import atlas_audit_comparisons as comparison
import atlas_audit_packets as frame


class WireFormat(unittest.TestCase):
    def frame(self, *, pad=b"\0", start=4, tail=b"", extra=b""):
        meta = dict(id="AC12", version=1, feed="2015", layout={
            "a": ["|u1", 0, [3]], "b": ["|u1", start, [1, 2]]})
        header = json.dumps(meta).encode()
        header += b" "*(-len(header) % 4)
        data = len(header).to_bytes(4, "little")+header+b"abc"+pad+b"12"+tail
        payload = gzip.compress(data)+extra
        js = b'window.aerialRecord("AC12","2015","'+base64.b64encode(payload)+b'");\n'
        return [js, frame.digest(payload), "AC12", dict(a=[3], b=[1, 2]), "2015"]

    def test_accept_one_literal_and_exact_frame(self):
        args = self.frame()
        header, fields = frame.packet(*args)
        self.assertEqual(header, {"id": "AC12", "feed": "2015"})
        self.assertEqual(fields, dict(a=b"abc", b=b"12"))
        for slot, value in [(0, args[0]+b"\n"), (1, "a"*64), (2, "12"), (3, {}), (4, "2023")]:
            with self.subTest(slot=slot), self.assertRaises(ValueError):
                frame.packet(*args[:slot], value, *args[slot+1:])
        for changed in (dict(pad=b"X"), dict(start=0), dict(tail=b"1"), dict(extra=gzip.compress(b""))):
            with self.assertRaises(ValueError):
                frame.packet(*self.frame(**changed))

    def test_integer_differences_row_restart_mask_and_partition(self):
        values = bytes([254, 4, 254, 9, 250, 4])
        bands = list(frame.bands(values*4, 3))
        self.assertEqual(bands, [bytes([254, 2, 0, 9, 3, 7])]*4)
        self.assertEqual(frame.bits(b"\xa4", 6), b"101001")
        with self.assertRaises(ValueError):
            frame.bits(b"\xa5", 6)
        window = dict(left=0, top=2, height=1, width=1)
        box = [1, 0, 3, 2]
        self.assertEqual(frame.block(b"012345678", window, box), b"1245")
        metadata = dict(window=window, id="A", feed="f", boxes=[dict(sha256="h", box=box)])
        receipt = dict(sha256="h", box=box, bands_sha256=frame.digest(bytes([2, 0, 3, 7])*4),
                       mask_sha256=frame.digest(b"\x50"), pixels=4, measured=2)
        frame.check_blocks(metadata, bands, b"101001", {"f/A/0": receipt})
        for change in (dict(measured=1), dict(mask_sha256=frame.digest(b"\xa0")), dict(sha256="x"),
                       dict(bands_sha256=frame.digest(bytes([2, 0, 7, 3])*4))):
            with self.assertRaises(ValueError):
                frame.check_blocks(metadata, bands, b"101001", {"f/A/0": dict(receipt, **change)})

    def test_file_only_verification_rejects_a_second_callback_or_wrong_feed(self):
        script, pin, key, _, feed = self.frame()
        self.assertEqual(frame.digest(frame.literal(script, pin, key, feed)), pin)
        for data in (script+script, script.replace(b"2015", b"2017"), script.replace(b"AC12", b"AC13"),
                     script.replace(b"aerialRecord", b"flightIndex"), script.replace(b'");', b'");void 0')):
            with self.subTest(data=data), self.assertRaises(ValueError):
                frame.literal(data, pin, key, feed)

    def test_zero_ratio_denominator_gap_and_partial_support(self):
        points = bytes([1, 1, 1, 1, 1, 0])
        codes = bytes([1, 254, 255, 0, 2, 2])
        days = ["2020-01-01", "2020-01-03"]
        red = bytes([10, 0, 5, 1, 0, 40])
        nir = bytes([30, 0, 5, 0, 10, 0])
        result = frame.describe(points, codes, days, b"111101", [red, nir, red, nir])
        comparison.check(result, centers=5, first=days[0], last=days[0], dated=1, undated=1,
                         conflicting=1, unmapped=1, valid=4, ratio_points=3, mean_ratio=-1/6)
        z = zlib.compress(points)
        desc = dict(offset=1, length=len(z), sha256=frame.digest(points))
        self.assertEqual(frame.raster(b"0"+z, desc, len(points)), points)
        with self.assertRaises(ValueError):
            frame.raster(b"0"+z, desc, len(points)-1)


class DatePairs(unittest.TestCase):
    def test_bounds_include_every_day(self):
        schedule = {"0": {"2018-01-01": 500}, "1": {"2020-01-01": 400},
                    "2": {"2021-03-01": 1, "2021-07-05": 200}, "3": {"2021-08-02": 1, "gap": 1},
                    "4": {"2021-11-27": 499, "2024-12-31": 1}}
        result = comparison.pairs(schedule, date(2021, 7, 5))
        self.assertEqual(result["prior"], dict(before="0", after="1", reason="ok"))
        self.assertEqual(result["event"], dict(before="1", after="4", reason="too_long"))

    def test_zero_change_and_season_across_december(self):
        stratum = dict(first="2020-12-31", last="2022-01-02", interior=530, exterior=500, weight=500,
                       first_in=.3, last_in=.4, first_out=.2, last_out=.3, elapsed_days=367,
                       season_days=2, reason="ok")
        pair = dict(before="1", after="2", reason="ok")
        record = dict(pair, completed="2021-05-01", interior=530, exterior=580, measured_in=530,
                      measured_out=555, dated_in=530, dated_out=500, strata=1, matched=1,
                      variant="season", weight=500, first_in=.3, last_in=.4, first_out=.2, last_out=.3,
                      change_in=.1, change_out=.1, contrast=0.)
        counts = dict(core=530, near=580)
        comparison.contrast(record, counts, pair, [stratum])
        for change in (dict(contrast=None), dict(weight=530), dict(dated_out=555),
                       dict(measured_in=535), dict(contrast=float("nan"))):
            with self.assertRaises(ValueError):
                comparison.contrast(dict(record, **change), counts, pair, [stratum])
        for change in (dict(exterior=499), dict(season_days=364), dict(first_in=-1.25), dict(reason="season")):
            with self.assertRaises(ValueError):
                comparison.contrast(record, counts, pair, [dict(stratum, **change)])

    def test_regions_and_common_ground(self):
        zones = bytes([1, 3, 5, 7, 13, 15, 16, 48])
        counts = comparison.spatial_counts(zones)
        self.assertEqual(counts, dict(inside=6, core=2, inclusive=4, deep=1, shared=3, near=2, far=1))
        with self.assertRaises(ValueError):
            comparison.spatial_counts(zones+b"\x11")
        x = [date(2019, 2, 1).toordinal()]*8
        y = [date(2021, 2, 2).toordinal()]*8
        sample = {"a": ([0]*8, x), "b": ([0, 0, .3, .8, .1, -.7, float("nan"), .3], y)}
        pair = dict(before="a", after="b", reason="ok")
        primary = dict(measured_in=2, measured_out=1)
        row = dict(first="2019-02-01", last="2021-02-02", interior=2, exterior=1,
                   first_in=0., last_in=.2, first_out=0., last_out=.3)
        comparison.recount(zones, sample, pair, {"primary": primary}, {"primary": [row]})
        y[4] = 0
        with self.assertRaises(ValueError):
            comparison.recount(zones, sample, pair, {"primary": primary}, {"primary": [row]})


if __name__ == "__main__":
    unittest.main()
