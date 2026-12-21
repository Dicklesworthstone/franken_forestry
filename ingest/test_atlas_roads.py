"""The nearby sites, crossings and substitutions in these checks are synthetic."""
import importlib.util
from itertools import combinations
import math
from pathlib import Path
import struct
from tempfile import TemporaryDirectory
import unittest
import zipfile

import atlas_road_sources as source
import atlas_verify_roads as portable

GIS = all(importlib.util.find_spec(k) for k in ("numpy", "pyproj", "scipy", "shapefile", "shapely"))
if GIS:
    import numpy as np
    from scipy.sparse.csgraph import dijkstra
    import atlas_road_graph as network
    import atlas_road_choices as trips


class Registry(unittest.TestCase):
    def test_omit_invalid_positions_inactive_other_codes_and_repeated_ids(self):
        header = "FAC_STATE REGISTRY_ID FAC_LAT FAC_LONG FAC_NAICS_CODES FAC_ACTIVE_FLAG".split()
        rows = [["LA", "0005", "31", "-93", "321211; 321113", "Y"],
                ["TX", "6", "32", "-94", "321113", "N"],
                ["TX", "7", "nan", "-94", "321113", "Y"],
                ["TX", "8", "32", "-94", "3211130", "Y"],
                ["LA", "9", "31", "-93", "321113", "Y"],
                ["OK", "9", "35", "-94", "322110", "N"]]
        self.assertEqual(source.echo(iter([header, *rows])), ({"0005": ("LA", -93., 31.)}, 6))

    def test_array_reader_skips_other_road_classes_and_never_connects_line_parts(self):
        points = [(float(k), float(k)) for k in range(4)]
        header = bytearray(100)
        struct.pack_into(">I", header, 0, 9994)
        struct.pack_into("<I", header, 32, 3)
        road = struct.pack("<I4d4I", 3, 0., 0., 3., 3., 2, 4, 0, 2)
        positions = [struct.pack("<dd", *p) for p in points]
        for j in (1, 2):
            feature = road+b"".join(positions)
            header.extend(struct.pack(">2I", j, len(feature)//2)+feature)
            positions[1:3] = positions[2:0:-1]
        struct.pack_into(">I", header, 24, len(header)//2)
        dbf = bytearray(65)
        struct.pack_into("<IHH", dbf, 4, 2, 65, 6)
        dbf[32:37] = b"MTFCC"
        dbf[48] = 5
        with TemporaryDirectory() as td:
            file = Path(td)/"roads.zip"
            with zipfile.ZipFile(file, "w") as f:
                f.writestr("roads.shp", header)
                f.writestr("roads.dbf", dbf+b" S1100 S1400")
            self.assertEqual(list(portable.original_edges(file)), [(points[0], points[1]), (points[2], points[3])])

    def test_ellipsoid_distance_envelope_and_impossible_length(self):
        a, b = (0., 0.), (.01, 0.)
        portable.distance(math.radians(.01)*6378137, a, b)
        portable.distance(0, a, a)
        with self.assertRaises(ValueError):
            portable.distance(1113., a, b)

    def test_a_connected_state_distance_cannot_disappear_or_grow_in_the_joint_graph(self):
        start = dict(valid=True, state="LA", node=1)
        sites = {"2": dict(valid=True, state="LA", node=2)}
        def validate(joint):
            rows = [dict(activity_cn="1", registry_id="2", state_m="2", both_m=joint)]
            return portable.validate_matrix(iter(rows), "1", start, sites, portable.Counter(),
                                            portable.defaultdict(set))
        self.assertEqual(validate("1.5"), [{"2": 2.}, {"2": 1.5}])
        for value in ("", "nan", "0", "inf", "-1", "2.1"):
            with self.assertRaises(ValueError):
                validate(value)


@unittest.skipUnless(GIS, "Needs the mounted road and GIS libraries")
class RoadGraph(unittest.TestCase):
    def test_only_exact_vertices_join_and_repeated_edges_have_one_length(self):
        p, q, r = [-92., 31.], [-92.1, 31.], [-92.2, 31.]
        a, b = [-92.15, 30.99], [-92.15, 31.01]
        g = network.graph([("LA", [p, q, p, p]), ("TX", [q, r]), ("TX", [a, b])])
        self.assertEqual((len(g[0]), len(g[2]), (g[1] == 3).sum()), (5, 3, 1))
        vertex = {tuple(k): i for i, k in enumerate(g[0])}
        start, end, other = [vertex[tuple(k)] for k in (p, r, a)]
        self.assertTrue(np.isinf(dijkstra(network.scoped(g, "LA")[0], indices=start)[end]))
        graph, i, j, weights = network.scoped(g, "both")
        dist, prev = dijkstra(graph, indices=end, return_predecessors=True)
        self.assertTrue(np.isinf(dist[other]))
        self.assertEqual(network.certify(dist, end, i, j, weights), 3)
        path = trips.witness(g, graph, prev, end, start, dist[start])
        self.assertEqual(path["vertices"], [p, q, r])
        self.assertEqual(path["keep"], [0, 2])
        self.assertRaises(ValueError, trips.witness, g, graph, prev, end, start, dist[start]+1)
        for change in (np.inf, dist[start]-3, dist[start]+2, 0, np.nan):
            broken = dist.copy()
            broken[start] = change
            with self.assertRaises(ValueError):
                network.certify(broken, end, i, j, weights)

    def test_shared_segments_remain_available_in_each_state(self):
        p, q = [-94., 31.], [-94., 32.]
        g = network.graph([("LA", [p, q]), ("TX", [q, p])])
        self.assertEqual(list(g[-1]), [3])
        for name in ("LA", "TX", "both"):
            self.assertEqual(network.scoped(g, name)[0].nnz, 2)
        near = network.graph([("LA", [p, q]), ("TX", [[-94.0000001, 32.], [-95., 32.]])])
        self.assertFalse((near[1] == 3).any())

    def setUp(self):
        self.event = dict(state="LA", district="Test")
        self.origin = dict(state="LA", gap_m=200., eligible=True, node=0)
        self.sites = {"A": (1, 1000.), "B": (2, 1010.), "C": (3, 10.), "D": (3, 20.),
                      "E": (4, 11.), "F": (5, 25.)}
        self.endpoints = {("candidate", k): dict(node=v, gap_m=gap, state="TX" if k == "B" else "LA")
                          for k, (v, gap) in self.sites.items()}
        self.endpoints["activity", "1"] = self.origin
        self.separation = {pair: 2000. for pair in combinations(self.sites, 2)}
        self.separation["C", "E"] = 1000.
        self.local = dict(A=100., C=150., D=150., E=151., F=210.)
        self.joint = dict(self.local, B=80.)

    def choices(self):
        return list(trips.compare("1", self.event, self.endpoints, self.local, self.joint, self.separation))

    def test_fallback_excludes_the_whole_node_and_through_one_kilometre(self):
        selected = self.choices()
        self.assertEqual([r["registry_id"] for r in selected], ["A", "B", "C", "F"])
        self.assertEqual(selected[3]["excluded"], 3)
        self.assertEqual(selected[3]["with_gaps_m"], 435)
        self.assertEqual(selected[3]["network_m"], 210)
        trips.reproduce(selected[0], dict(registry_id="A", network_km=.1, origin_gap_km=.2, mill_gap_km=1))
        summary = [r for r in trips.summarize([selected]) if r["region"] == "All"]
        self.assertEqual([r["other_state"] for r in summary], [0, 1, 0, 0])
        self.assertEqual([r["different_candidate"] for r in summary], [None, 1, 1, 1])
        self.assertEqual(summary[3]["median_change_with_gaps_m"], 75.)
        self.separation["C", "E"] += .0001
        self.assertEqual(self.choices()[3]["registry_id"], "E")

    def test_zero_road_and_unavailable_are_never_a_supported_price(self):
        self.joint = self.local = dict(C=0.)
        self.origin["node"] = 3
        rows = self.choices()
        self.assertEqual([r["reason"] for r in rows], ["coincident"]*3+["unreachable"])
        self.assertTrue(all(r["path"] is None for r in rows))
        trips.reproduce(rows[0], None)
        self.assertIsNone(rows[-1]["with_gaps_m"])
        self.joint = self.local = {}
        self.origin["eligible"] = False
        self.assertTrue(all(r["reason"] == "no_origin" for r in self.choices()))

    def test_exact_tie_uses_shorter_gap_then_identifier(self):
        self.joint = self.local = {"F": 100., "C": 100.}
        self.assertEqual(self.choices()[0]["registry_id"], "C")
        self.endpoints["candidate", "C"]["gap_m"] = 25.
        self.assertEqual(self.choices()[0]["registry_id"], "C")
        self.endpoints["candidate", "C"]["gap_m"] = 26.
        self.assertEqual(self.choices()[0]["registry_id"], "F")
