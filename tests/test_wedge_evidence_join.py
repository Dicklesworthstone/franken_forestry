"""Verify fixture separation before the expensive remote replay."""
import copy
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "e2e"))
import wedge_evidence_join as fixture


class JoinInputs(unittest.TestCase):
    def test_clean_control_and_negative_isolation(self):
        clean, original = fixture.fixture("half")
        self.assertEqual(len(original["rows"]), 201)
        self.assertEqual(clean["pins"], original["mirror"])
        for name, key in (("sql", "sql"), ("sqlite", "tool"), ("terms", "terms"), ("rotated", "mirror"),
                          ("source", "mirror"), ("cas", "mirror"), ("edition", "final"),
                          ("changed-row", "rows"), ("sqlite-bytes", "db"), ("duplicate-release", "issues")):
            selection, packet = fixture.fixture(name)
            self.assertEqual(selection, clean)
            self.assertEqual([k for k in original if original[k] != packet[k]], [key], name)

    def test_query_filter_and_duplicate_histories(self):
        selected, original = fixture.fixture("half")
        other, filtered = fixture.fixture("filtered")
        self.assertEqual({len(row) for row in filtered["rows"]}, {8})
        self.assertEqual(original["rows"], filtered["rows"])
        self.assertNotEqual(selected, other)
        self.assertEqual(len(fixture.fixture("repeat")[1]["rows"]), 202)
        self.assertEqual(fixture.fixture("high-pending")[0]["pins"][-1], None)

    def test_transport_anchor_is_out_of_band(self):
        packet = dict(counties=[[22085,"west",1],[48001,"east",2]],
                      issues=[["first","one",[1,1,0]],["last","two",[0,1,0]]])
        clean = copy.deepcopy(packet)
        for name in fixture.TRANSFER:
            anchor, changed = fixture.transfer(name, {}, packet)
            self.assertEqual(clean, packet)
            if name == "missing-anchor":
                self.assertFalse(anchor)
            else:
                self.assertEqual(anchor[1], fixture.digest(clean))
                self.assertNotEqual(fixture.digest(changed), anchor[1])
        self.assertEqual(json.loads(fixture.encode(packet)), clean)


if __name__ == "__main__":
    unittest.main()
