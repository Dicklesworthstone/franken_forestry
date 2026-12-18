"""Check that a duplicate or changed release never counts as a complete population."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "e2e"))
from week1_forecast_inputs import CAPTURE, check_log, reconcile


class Population(unittest.TestCase):
    def test_reference_multiset(self):
        snaps = check_log(CAPTURE.read_text())["snapshots"]
        self.assertEqual(reconcile(list(reversed(snaps))), 9)
        one, two = [s for s in snaps if s["source"] == "wa.dnr.sales"]
        self.assertEqual(one["sha256"], two["sha256"])
        i = snaps.index(one)
        for replacement in (two, dict(one, source="other"), dict(one, release="sale3"),
                            dict(one, vintage=dict(one["vintage"], tag="later"))):
            with self.assertRaises(RuntimeError):
                reconcile(snaps[:i]+[replacement]+snaps[i+1:])

    def test_staged_tampering(self):
        text = CAPTURE.read_text()
        snap = check_log(text)["snapshots"][0]
        for name in ("sha256", "terms_sha256"):
            with self.assertRaises(RuntimeError):
                check_log(text.replace(snap[name], "0"*64))
        for tag in ("REFUSAL missing_hold", "ROSTER ", "SNAP ", "REPLAY "):
            with self.assertRaises(RuntimeError):
                check_log(text.replace(tag, "absent ", 1))


if __name__ == "__main__":
    unittest.main()
