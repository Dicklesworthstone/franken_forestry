"""The Python §30.6 reader must reach the Rust reader's ok / 527@<line> <Construct> verdict on the shared corpus."""

import os
import unittest

import testsupport  # noqa: F401  (puts this directory on sys.path)
import tomlsubset

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CORPUS = os.path.join(REPO, "crates", "fforest-core", "tests", "fixtures", "registry")


def expectations():
    out = []
    with open(os.path.join(CORPUS, "expect.tsv"), encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line and not line.startswith("#"):
                fixture, _test, expect = line.split("\t")
                out.append((fixture, expect))
    return out


class CorpusTests(unittest.TestCase):
    def test_every_fixture_matches_the_rust_verdict(self):
        rows = expectations()
        self.assertGreaterEqual(len(rows), 25)
        self.assertGreaterEqual(sum(1 for _, e in rows if e != "ok"), 20)  # the planted negatives are present
        for fixture, expect in rows:
            with self.subTest(fixture=fixture):
                with open(os.path.join(CORPUS, fixture), "rb") as f:
                    self.assertEqual(tomlsubset.verdict(fixture, f.read()), expect)

    def test_every_corpus_file_is_covered_or_canonical(self):
        listed = {f for f, _ in expectations()}
        for name in sorted(os.listdir(CORPUS)):
            if name == "expect.tsv" or name in listed:
                continue
            with self.subTest(file=name):
                self.assertTrue(name.endswith(".canonical.toml"), f"{name} is neither in expect.tsv nor canonical")
                with open(os.path.join(CORPUS, name), "rb") as f:
                    self.assertEqual(tomlsubset.verdict(name, f.read()), "ok")

    def test_planted_negative_would_fire(self):
        # A reader that accepted everything would fail the corpus test; prove this reader refuses planted input.
        self.assertEqual(tomlsubset.verdict("x", b'a = 1\nb = { c = 1 }\n'), "527@2 InlineTable")
        self.assertEqual(tomlsubset.verdict("x", b'a = 1\na = 2\n'), "527@2 DuplicateKey")
        self.assertEqual(tomlsubset.verdict("x", b'a = 1\n'), "ok")

    def test_refusal_message_names_file_line_construct(self):
        with self.assertRaises(tomlsubset.SubsetViolation) as cm:
            tomlsubset.parse("f.toml", b"ok = 1\nn = 0xff\n")
        text = str(cm.exception)
        self.assertIn("FFOREST-REF-527", text)
        self.assertIn("f.toml:2", text)
        self.assertIn("NonDecimalInteger", text)


if __name__ == "__main__":
    unittest.main()
