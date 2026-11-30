"""manifest::tests, selection::tests and the checks on the committed registries."""

import getpass
import os
import tempfile
import unittest

import manifest
import testsupport
from testsupport import Base, sha

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
H = "a" * 64


def load_text(text):
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "m.toml")
        with open(p, "w") as f:
            f.write(text)
        return manifest.load_manifest(p)


def row(sid="usfs.fiadb.tx", rel="2026", terms=H, extra=""):
    return f'[[source]]\nsource_id = "{sid}"\nurl = "https://example.invalid/x"\nrelease = "{rel}"\nterms_sha256 = "{terms}"\n{extra}'


class ManifestTests(unittest.TestCase):
    def test_accepts_typed_rows(self):
        rows = load_text(row() + "\n" + row("ldaf.quarterly", "2026-Q1"))
        self.assertEqual([(r.source_id, r.release) for r in rows], [("usfs.fiadb.tx", "2026"), ("ldaf.quarterly", "2026-Q1")])
        self.assertEqual(rows[0].terms_sha256, H)
        self.assertEqual(rows[0].publisher, "usfs")
        self.assertEqual(rows[1].line, 7)

    def test_rejects_wrong_types_and_missing_keys(self):
        with self.assertRaisesRegex(manifest.RegistryError, "must be a string"):
            load_text(row().replace('release = "2026"', "release = 2026"))
        with self.assertRaisesRegex(manifest.RegistryError, "missing key `url`"):
            load_text('[[source]]\nsource_id = "a.b"\nrelease = "1"\nterms_sha256 = "' + H + '"\n')

    def test_rejects_duplicate_key(self):
        with self.assertRaises(manifest.RegistryError) as cm:
            load_text(row() + "\n" + row())
        self.assertEqual(cm.exception.exit_code, 8)
        msg = str(cm.exception)
        self.assertIn("duplicate", msg)
        self.assertIn("lines 1 and 7", msg)

    def test_rejects_unknown_key(self):
        with self.assertRaises(manifest.RegistryError) as cm:
            load_text(row(extra='sha256 = "' + H + '"\n'))
        msg = str(cm.exception)
        self.assertIn("m.toml:6", msg)
        self.assertIn("`sha256`", msg)

    def test_rejects_bad_terms_hex(self):
        for bad in ("a" * 63, "A" * 64, "g" * 64, "a" * 65, ""):
            with self.subTest(bad=bad):
                with self.assertRaisesRegex(manifest.RegistryError, "64 lowercase hex"):
                    load_text(row(terms=bad))

    def test_rejects_outside_subset(self):
        cases = {
            "inline table": ('x = { a = 1 }\n', "InlineTable"),
            "multi-line string": ('x = """\na\n"""\n', "MultilineString"),
            "date literal": ("x = 2028-06-30\n", "DateLiteral"),
            "inf": ("x = inf\n", "Inf"),
            "nan": ("x = nan\n", "Nan"),
        }
        for name, (text, construct) in cases.items():
            with self.subTest(case=name):
                with self.assertRaises(manifest.RegistryError) as cm:
                    load_text(row() + text)
                self.assertEqual(cm.exception.code, 527)
                self.assertEqual(cm.exception.exit_code, 8)
                self.assertIn(construct, str(cm.exception))

    def test_rejects_other_tables_and_unsafe_names(self):
        with self.assertRaisesRegex(manifest.RegistryError, "only \\[\\[source\\]\\]"):
            load_text('stray = 1\n' + row())
        with self.assertRaisesRegex(manifest.RegistryError, "outside"):
            load_text(row(rel="../x"))
        with self.assertRaisesRegex(manifest.RegistryError, "publisher"):
            load_text(row(sid="nodot"))

    def test_expected_issues_listed(self):
        ttpt = lambda rel: manifest.Row("tamu.ttpt", "https://x", rel, H, 1)
        ldaf = lambda rel: manifest.Row("ldaf.quarterly", "https://x", rel, H, 1)
        ok = [ttpt("2026-05"), ttpt("2026-07"), ldaf("2026-Q1"), ldaf("2026-Q2")]
        self.assertEqual(manifest.expected_issue_errors(ok, True), [])
        self.assertTrue(manifest.expected_issue_errors([ttpt("2026-05")] + ok[2:], True))  # one TTPT issue
        self.assertTrue(manifest.expected_issue_errors(ok[:3], True))  # LDAF Q2 missing
        self.assertTrue(manifest.expected_issue_errors(ok[:2], True))  # LDAF absent entirely
        self.assertTrue(manifest.expected_issue_errors([], True))
        self.assertEqual(manifest.expected_issue_errors([], False), [])  # families absent: nothing to complete
        self.assertTrue(manifest.expected_issue_errors([ttpt("2026-05")], False))  # family present but short


class SelectionTests(unittest.TestCase):
    def test_date_and_note_on_rationale_line(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "s.md")
            with open(p, "w") as f:
                f.write(
                    "# x\n- `usfs.fia_popeval.ga` 2026 | tier=PROTECTED | verified=2026-11-28 | "
                    "terms=https://example.invalid/t | note=state SQLite member is the same table, BD-099 checks it "
                    "| FIA GA POP_EVAL batch\n- usfs.treemap 2023 | tier=T1 | verified=28-11-2026 | why\n"
                )
            sel = manifest.load_selection(p)
        s = sel[("usfs.fia_popeval.ga", "2026")]
        self.assertEqual(s.verified, "2026-11-28")
        self.assertIn("same table", s.note)
        self.assertEqual(s.rationale, "FIA GA POP_EVAL batch")
        self.assertEqual(s.terms_url, "https://example.invalid/t")
        self.assertTrue(s.protected)
        self.assertIsNone(sel[("usfs.treemap", "2023")].verified)  # a malformed date is no date

    def test_fifth_key_fails_the_four_key_rule(self):
        with self.assertRaisesRegex(manifest.RegistryError, "unknown key `verified`"):
            load_text(row(extra='verified = "2026-11-28"\n'))

    def test_missing_rationale_text_counts_as_missing(self):
        r = manifest.Row("a.b", "https://x", "1", H, 1)
        sel = {("a.b", "1"): manifest.Selection("a.b", "1", "T1", "2026-11-28", None, None, "", 3)}
        self.assertEqual(manifest.rows_without_rationale([r], sel), [r])
        self.assertEqual(manifest.rows_without_rationale([r], {}), [r])
        sel[("a.b", "1")].rationale = "because"
        self.assertEqual(manifest.rows_without_rationale([r], sel), [])


class IdentityTests(unittest.TestCase):
    def load(self, text):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "i.toml")
            with open(p, "w") as f:
                f.write(text)
            return manifest.load_identity(p)

    def test_unset_contact_and_defaults(self):
        c = self.load('[[contact]]\npublisher = "usfs"\n[[contact]]\npublisher = "sec"\nuser_agent = "ua/1"\n'
                      'redirect_hosts = ["A.example"]\nmax_requests_per_s = 10\n')
        self.assertIsNone(c["usfs"].user_agent)
        self.assertEqual((c["usfs"].redirect_hosts, c["usfs"].max_requests_per_s), ([], 1))
        self.assertEqual((c["sec"].user_agent, c["sec"].redirect_hosts, c["sec"].max_requests_per_s), ("ua/1", ["a.example"], 10))

    def test_rejects_duplicate_publisher_and_unknown_key(self):
        with self.assertRaisesRegex(manifest.RegistryError, "duplicate publisher"):
            self.load('[[contact]]\npublisher = "a"\n[[contact]]\npublisher = "a"\n')
        with self.assertRaisesRegex(manifest.RegistryError, "unknown key"):
            self.load('[[contact]]\npublisher = "a"\nemail = "x"\n')
        with self.assertRaisesRegex(manifest.RegistryError, "u32"):
            self.load('[[contact]]\npublisher = "a"\nmax_requests_per_s = 0\n')


class CommittedRegistryTests(unittest.TestCase):
    """The files this bead owns, read by the same readers the capture uses."""

    def test_committed_registries_parse(self):
        rows = manifest.load_manifest(os.path.join(REPO, "registries", "m0_week1_mirror.toml"))
        contacts = manifest.load_identity(os.path.join(REPO, "registries", "mirror_identity.toml"))
        selection = manifest.load_selection(os.path.join(REPO, "docs", "delivery", "m0_week1_selection.md"))
        self.assertTrue(contacts)
        for pub, c in contacts.items():
            self.assertIsNone(c.user_agent, f"{pub}: user_agent must stay unset until the owner supplies it")
        # every active manifest row has a rationale line, and rows are unique (load_manifest enforces that)
        self.assertEqual(manifest.rows_without_rationale(rows, selection), [])
        self.assertEqual(manifest.expected_issue_errors(rows, False), [])
        for r in rows:
            self.assertTrue(r.url.startswith("https://"))
        # every publisher named by a candidate or active row has an identity row
        for (sid, _rel) in selection:
            self.assertIn(sid.split(".", 1)[0], contacts, f"no [[contact]] for the publisher of {sid}")

    def test_no_personal_data_in_owned_files(self):
        for rel in ("registries/m0_week1_mirror.toml", "registries/mirror_identity.toml",
                    "docs/delivery/m0_week1_selection.md"):
            with open(os.path.join(REPO, rel), encoding="utf-8") as f:
                text = f.read()
            self.assertNotRegex(text, r"[\w.+-]+@[\w-]+\.[\w.-]+", rel)
            # the account running the tests, never a literal name in this public repo
            self.assertNotIn(getpass.getuser().lower(), text.lower(), rel)


class SelectionPrecheckRunTests(Base):
    def test_refuses_without_rationale(self):
        env = self.env
        env.write(
            [{"source_id": "usfs.ok", "release": "1", "path": "/data.bin"},
             {"source_id": "usfs.bare", "release": "2", "path": "/data.bin", "rationale": False},
             {"source_id": "usfs.bare2", "release": "3", "path": "/data.bin", "rationale": False}],
            self.contacts("usfs"),
        )
        code, lines, err = env.run()
        self.assertEqual(code, 8)
        r = lines[0]["refusal"]
        self.assertEqual(r["exit"], 8)
        self.assertIn("usfs.bare/2", r["reason"])
        self.assertIn("usfs.bare2/3", r["reason"])
        self.assertNotIn("usfs.ok/1", r["reason"])
        self.assertEqual(self.server.requests, 0)
        self.assertEqual(env.tree(), [])  # nothing written either

    def test_positive_when_every_row_has_rationale(self):
        env = self.env
        env.write([{"source_id": "usfs.ok", "release": "1", "path": "/data.bin"}], self.contacts("usfs"))
        code, lines, _ = env.run()
        self.assertEqual(code, 0)
        self.assertGreater(self.server.requests, 0)

    def test_unverified_url_pending_268(self):
        env = self.env
        env.write([{"source_id": "usfs.ids", "release": "2024", "path": "/data.bin", "verified": None}], self.contacts("usfs"))
        code, lines, _ = env.run()
        self.assertEqual(code, 4)
        pend = lines[0]["summary"]["pending_rows"][0]
        self.assertEqual(pend["refusal"]["code"], "FFOREST-REF-268")
        self.assertIn("verification date", pend["refusal"]["reason"])
        self.assertEqual(self.server.requests, 0)

    def test_empty_manifest_refused(self):
        env = self.env
        env.write([], self.contacts("usfs"))
        code, lines, _ = env.run()
        self.assertEqual(code, 8)
        self.assertEqual(lines[0]["refusal"]["name"], "ManifestEmpty")

    def test_expected_issues_refuse_run_when_family_short(self):
        env = self.env
        env.write([{"source_id": "tamu.ttpt", "release": "2026-05", "path": "/data.bin"}], self.contacts("tamu"))
        code, lines, _ = env.run()
        self.assertEqual(code, 8)
        self.assertEqual(lines[0]["refusal"]["name"], "ExpectedIssuesMissing")
        self.assertEqual(self.server.requests, 0)


if __name__ == "__main__":
    unittest.main()
