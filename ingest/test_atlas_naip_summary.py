"""Equal-activity changes, common support, omission checks and empty groups."""
import unittest

from atlas_naip_summary import summarize


def outcome(key, district, primary, prior, label="Stand Clearcut 1"):
    for name, value in (("primary", primary), ("prior", prior)):
        yield dict(activity_cn=key, activity=label, district=district, variant=name,
                   reason="ok" if value is not None else "no_post", contrast=value)


class AerialSummary(unittest.TestCase):
    def roster(self):
        return [*outcome("01", "A", -1, .5),
                *outcome("02", "A", -.5, None, "Stand Clearcut 2"),
                *outcome("AC3", "B", 0, 0),
                *outcome("04", "B", None, -.25, "Commercial Thin"),
                *outcome("05", "C", 1, None, "Commercial Thin")]

    def test_common_changes_equal_records_and_district_omission(self):
        table = summarize(self.roster())
        self.assertEqual(table, summarize(reversed(self.roster())))
        index = {(r["activity_group"], r["contrast"]): r for r in table}
        self.assertEqual(len(index), 12)
        counts = index["All records", "primary"]
        self.assertEqual([counts[k] for k in ("activities", "supported", "negative", "districts")],
                         [5, 4, 2, 3])
        self.assertEqual([counts[k] for k in ("q25", "median", "q75", "mean")],
                         [-.625, -.25, .25, -.125])
        self.assertEqual((counts["min_drop_district"], counts["max_drop_district"]), (-.5, .5))
        clear = index["Stand Clearcut", "primary_alongside_prior"]
        self.assertEqual((clear["supported"], clear["mean"]), (2, -.5))
        paired = index["All records", "primary_minus_prior"]
        self.assertEqual((paired["supported"], paired["mean"]), (2, -.75))
        missing = index["Commercial Thin", "primary_minus_prior"]
        self.assertEqual((missing["supported"], missing["negative"]), (0, 0))
        self.assertIsNone(missing["mean"])
        self.assertIsNone(index["Commercial Thin", "prior"]["min_drop_district"])

    def test_integrity(self):
        rows = self.roster()
        for bad in ([], rows[1:], rows+rows[:1]):
            with self.assertRaises(ValueError):
                summarize(bad)
        for change in (dict(district="B"), dict(activity="Commercial Thin"),
                       dict(contrast=None), dict(reason="missing"), dict(contrast=float("nan")),
                       dict(contrast=4.1)):
            with self.subTest(change=change), self.assertRaises(ValueError):
                summarize([dict(rows[0], **change), *rows[1:]])


if __name__ == "__main__":
    unittest.main()
