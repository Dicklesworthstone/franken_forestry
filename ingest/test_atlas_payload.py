"""Test the per-activity package without a network or the original disk."""
import base64
import gzip
from importlib.util import find_spec
import json
import struct
import unittest

GIS = all(find_spec(x) for x in ("numpy", "rasterio", "pyproj", "scipy", "shapely"))
if GIS:
    import numpy as np
    import atlas_payload as payload


@unittest.skipUnless(GIS, "Requires the GIS runtime")
class ActivityPayload(unittest.TestCase):
    def test_binary_arrays_and_script_roundtrip(self):
        header = {"id": "AC00012", "mode": "cœur", "text": "</script>"}
        arrays = dict(native=np.arange(28, dtype="<i4").reshape(14, 2),
                      core=np.array([0, 1, 0], dtype="u1"),
                      z=np.array([1., np.nan, -0.], dtype="<f4"),
                      empty=np.empty((0, 41), dtype="u1"),
                      strip=np.array([65535], dtype="<u2"))
        packet = payload.encode(header, arrays)
        script = payload.encoded_script("AC00012", packet)
        self.assertTrue(script.startswith(b'window.fieldRecord("AC00012","'))
        self.assertNotIn(b"</script>", script)
        self.assertEqual(packet, base64.b64decode(script.split(b'"')[3], validate=True))
        other, content = payload.decode(packet)
        self.assertEqual(other, header)
        self.assertEqual(content.keys(), arrays.keys())
        for name, data in arrays.items():
            self.assertEqual(data.dtype, content[name].dtype)
            self.assertEqual(data.shape, content[name].shape)
            self.assertEqual(data.tobytes(), content[name].tobytes())
        self.assertEqual(payload.encode(header, arrays), packet)

    def test_reject_shifted_and_trailing_data(self):
        packet = payload.encode(dict(id="1"), dict(index=np.arange(4, dtype="<i4")))
        raw = gzip.decompress(packet)
        n, = struct.unpack_from("<I", raw)
        metadata = json.loads(raw[4:4+n])
        for field, value in [("id", ".."), ("version", 23), ("layout", {"x": ["|u1", 4, [12]]}),
                             ("layout", {"x": ["<f8", 0, [2]]}),
                             ("layout", {"x": ["<i4", 0, [2]], "y": ["<i4", 4, [3]]})]:
            changed = json.dumps({**metadata, field: value}).encode()
            changed += b" "*((-len(changed)) % 4)
            with self.assertRaises(ValueError):
                payload.decode(gzip.compress(struct.pack("<I", len(changed))+changed+raw[4+n:]))
        with self.assertRaises(ValueError):
            payload.decode(gzip.compress(raw+b"x"))
        for key in ("AC1.js", "../A", '1"alert', "", "AC"):
            with self.assertRaises(ValueError):
                payload.encoded_script(key, packet)
        with self.assertRaises(ValueError):
            payload.encode(dict(id="1"), dict(scalar=np.array(1, dtype="<i4")))

    def test_64_bit_location_and_signed_neighbour(self):
        grid = dict(row=50010, col=90000)
        ids = np.array([50009*100001+89995, 50011*100001+90005], dtype=np.int64)
        self.assertEqual(payload.local_cells(ids, grid, 100001).tolist(), [[-5, -1], [5, 1]])

    def test_route_absence_and_registry_support(self):
        common = dict(district="X", state="LA", activity="Thin", completed="2019-01-01")
        event = dict(**common, registry_id="", network_km="", mill_gap_km="", origin_gap_km="")
        links = {"treatment-ref": {"1": dict(common, reference=[-91., 33.])},
                 "treatment-access": {}, "facilities": {"0123": ["LA", -92., 33., ["321113"], "Y"]}}
        self.assertIsNone(payload.road("1", links, event)["route"])
        values = dict(registry_id="0123", network_km="1.2", mill_gap_km="0.3", origin_gap_km="0.55")
        event.update(values)
        with self.assertRaises(ValueError):
            payload.road("1", links, event)
        links["treatment-access"]["1"] = dict(values)
        self.assertEqual(payload.road("1", links, event)["route"]["candidate"], [-92., 33.])
        links["facilities"]["0123"][4] = "N"
        with self.assertRaises(ValueError):
            payload.road("1", links, event)
