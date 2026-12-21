"""The archive is reproducible without Git and can be verified without extraction."""
from hashlib import sha256
from pathlib import Path
import tempfile
import unittest
from zipfile import ZipFile

import atlas_source as source


def pin(data):
    return sha256(data).hexdigest()


class FieldSource(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.base = Path(folder.name).resolve()
        self.file = self.base/"atlas-source.zip"
        self.code = {"atlas_catalog.py": pin(b"program"), "atlas_index.html.in": pin(b"page")}
        self.guide = {"docs/timberland/README.md": pin(b"guide"), "ingest/atlas_catalog.py": pin(b"program")}
        for name in source.EXTRAS:
            self.put(name, name.encode())
        for name, data in (("ingest/atlas_catalog.py", b"program"), ("ingest/atlas_index.html.in", b"page"),
                           ("docs/timberland/README.md", b"guide"), ("ingest/unrelated", b"ignore")):
            self.put(name, data)

    def put(self, name, data):
        path = self.base/name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

    def build(self):
        data, info = source.build(self.code, self.guide, repo=self.base)
        self.file.write_bytes(data)
        return info

    def test_exclusive_roster_and_deterministic_replay(self):
        info = self.build()
        data = self.file.read_bytes()
        self.assertEqual(info["files"], len(source.EXTRAS)+3)
        self.assertEqual(source.verify(self.file, info, self.code, self.guide), info["files"])
        self.code = dict(reversed(self.code.items()))
        self.put("ingest/unrelated", b"changed")
        self.put("ingest/atlas_catalog.py", b"program")
        self.assertEqual(info, self.build())
        self.assertEqual(data, self.file.read_bytes())
        with ZipFile(self.file) as members:
            self.assertEqual(members.read("ingest/atlas_catalog.py"), b"program")
            self.assertNotIn("ingest/unrelated", members.namelist())

    def test_different_source_between_read_and_build(self):
        self.put("ingest/atlas_catalog.py", b"PROGRAM")
        with self.assertRaisesRegex(ValueError, "contents"):
            self.build()
        self.guide["ingest/atlas_catalog.py"] = pin(b"PROGRAM")
        with self.assertRaisesRegex(ValueError, "conflicting"):
            self.build()

    def test_links_traversal_case_and_omitted_tests(self):
        info = self.build()
        (self.base/"ingest/alias").symlink_to("atlas_catalog.py")
        for name in ("alias", "../LICENSE", "ATLAS_CATALOG.PY", "folder//file"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                source.build({**self.code, name: pin(b"program")}, self.guide, repo=self.base)
        info["extras"].pop(next(iter(info["extras"])))
        with self.assertRaisesRegex(ValueError, "license roster"):
            source.verify(self.file, info, self.code, self.guide)

    def test_even_a_consistent_outer_hash_cannot_add_or_modify_a_member(self):
        info = self.build()
        body = self.file.read_bytes()
        self.file.write_bytes(body[:-1]+bytes([body[-1]^1]))
        with self.assertRaisesRegex(ValueError, "archive"):
            source.verify(self.file, info, self.code, self.guide)
        self.file.write_bytes(body)
        with ZipFile(self.file, "a") as output:
            output.writestr("stale.py", "old")
        data = self.file.read_bytes()
        edited = dict(info, sha256=pin(data), bytes=len(data))
        with self.assertRaisesRegex(ValueError, "stale"):
            source.verify(self.file, edited, self.code, self.guide)
        self.file.write_bytes(body)
        with self.assertRaisesRegex(ValueError, "archived source"):
            source.verify(self.file, info, {**self.code, "atlas_index.html.in": pin(b"PAGE")}, self.guide)
