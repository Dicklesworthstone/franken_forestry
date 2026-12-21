"""Fail closed on wire layout, point identity and annual or mask alignment."""
import base64
import gzip
import json
from struct import pack
import unittest

import atlas_verify_inspect as audit


def packet(raw=b"\x07\0\0\0\x05\x00", offset=4):
    info = dict(id="1", version=1, layout={"core": ["|u1", 0, [1]], "strip": ["<u2", offset, [1]]})
    header = json.dumps(info).encode()
    header += b" "*(-len(header) % 4)
    compressed = gzip.compress(pack("<I", len(header))+header+raw)
    return compressed


def envelope(compressed, prefix=b'window.fieldRecord("1","'):
    data = prefix+base64.b64encode(compressed)+b'");\n'
    return data, dict(id="1", script_sha256=audit.digest(data), sha256=audit.digest(compressed), bytes=len(data))


class FieldArrays(unittest.TestCase):
    def test_wire_checks_even_with_self_consistent_hashes(self):
        expected = dict(core=("|u1", [1]), strip=("<u2", [1]))
        _, arrays = audit.unpack(*envelope(packet()), expected)
        self.assertEqual(bytes(arrays["strip"]), b"\x05\x00")
        for case in (envelope(packet(offset=0)), envelope(packet(b"\x07\1\0\0\x05\x00")),
                     envelope(packet(b"\x07\0\0\0\x05")), envelope(packet(b"\x07\0\0\0\x05\0\0")),
                     envelope(packet()+gzip.compress(b"x")), envelope(packet(), prefix=b'window.fieldRecord("2","')):
            with self.subTest(packet=case[1]["sha256"]), self.assertRaises(ValueError):
                audit.unpack(*case, expected)
        self.assertEqual(len(audit.layout(1, 1, 1, 1)), 22)
        self.assertEqual(audit.layout(1, 1, 1, 1)["native"], ("<i4", [2, 2]))

    def test_all_six_labels_and_annual_bytes_must_match_in_spatial_order(self):
        m = dict(window=dict(row=71000, col=1580), ninside=1, structure=dict(flags=audit.CATEGORIES))
        origin = 71000*audit.WIDTH+1580
        self.assertGreater(origin, 2**32)
        codes = {origin: b"\0\x10\xff"+b"\x09"*38, origin-3: b"\x0f"*41}
        groups = dict(footprint=[origin], interior=[], neighbour=[origin-3])
        flags = [{"cell_id": str(origin), **dict.fromkeys(audit.VARIANTS, "shared")}]
        arrays = dict(native=pack("<4i", 0, 0, -3, 0), interior=b"\0", multiplicity=pack("<H", 2),
                      annual=b"".join(codes.values()), screen=b"\4"*6)
        def check(**changes):
            audit.native(m, {**arrays, **changes}, groups, codes, {origin: 2}, flags)
        check()
        for change in (dict(annual=b"\0\0\0"+arrays["annual"][3:]), dict(native=pack("<4i", -3, 0, 0, 0)),
                       dict(interior=b"\1"), dict(multiplicity=pack("<H", 1)), dict(screen=b"\4"*5+b"\3")):
            with self.subTest(change=change), self.assertRaises(ValueError):
                check(**change)

    def test_missing_route_and_the_exact_candidate_must_survive(self):
        event = dict(state="TX", registry_id="5")
        geo = dict(origin=[-95, 30], route=dict(registry_id="5", line=[[1, 2]], candidate=[3, 4]))
        maps = {"treatment-access": {"1": dict(registry_id="5", line=[[1, 2]])},
                "treatment-ref": {"1": dict(reference=geo["origin"])},
                "facilities": {"5": ["TX", 3, 4, ["321113"], "Y"]}}
        audit.roads("1", event, geo, maps)
        geo["route"]["candidate"].reverse()
        with self.assertRaises(ValueError):
            audit.roads("1", event, geo, maps)
        maps["treatment-access"].clear()
        geo["route"] = None
        with self.assertRaises(ValueError):
            audit.roads("1", event, geo, maps)
        audit.roads("1", dict(registry_id=""), geo, maps)
