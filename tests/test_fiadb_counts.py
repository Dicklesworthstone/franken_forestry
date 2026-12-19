"""The Week-1 predicate runs on generated SQLite tables. No publisher data."""

from contextlib import closing
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
QUERY = (ROOT / "ingest/crates/fforest-ingest/src/sources/fiadb_counts.sql").read_text()
PIN = 482023
BINARY_CASES = (
    ("POP_EVAL", "EVALID", "evaluation"),
    ("POP_EVAL", "STATECD", "evaluation"),
    ("POP_PLOT_STRATUM_ASSGN", "EVALID", "evaluation"),
    ("PLOT", "STATECD", "visit"),
    ("PLOT", "MEASYEAR", "excluded"),
)


def populate(db, counties=20, visits=200):
    db.executescript("""
        CREATE TABLE POP_EVAL (EVALID, STATECD);
        CREATE TABLE POP_PLOT_STRATUM_ASSGN (PLT_CN, EVALID);
        CREATE TABLE COND (PLT_CN, STDORGCD, FORTYPCD);
        CREATE TABLE PLOT (CN, PREV_PLT_CN, STATECD, COUNTYCD, MEASYEAR);
    """)
    db.execute("INSERT INTO POP_EVAL VALUES (?,48)", (PIN,))
    for i in range(visits):
        key = f"private-{i}"
        db.execute("INSERT INTO POP_PLOT_STRATUM_ASSGN VALUES (?,?)", (key, PIN))
        db.execute("INSERT INTO COND VALUES (?,1,161)", (key,))
        db.execute("INSERT INTO PLOT VALUES (?,?,48,?,?)",
                   (key, f"prev-{i}", i % counties + 1, 2015 + i % 11))
    db.commit()


def counts(db, pin=PIN, state=48):
    results = db.execute(QUERY, dict(pinned_evalid=pin, state_fips=state)).fetchall()
    assert len(results) == 1
    return results[0]


class Predicate(unittest.TestCase):
    def test_byte_strings_do_not_supply_codes_or_years(self):
        for table, field, outcome in BINARY_CASES:
            with self.subTest(table=table, field=field), closing(sqlite3.connect(":memory:")) as db:
                populate(db)
                db.execute(f"UPDATE {table} SET {field}=CAST({field} AS TEXT)")
                self.assertEqual(counts(db), ("ok", 20, 200))
                db.execute(f"UPDATE {table} SET {field}=CAST({field} AS BLOB)")
                expected = ("ok", 0, 0) if outcome == "excluded" else (outcome, None, None)
                self.assertEqual(counts(db), expected)

    def test_shared_county_and_pair_boundaries(self):
        for n in (19, 20, 21):
            for k in (199, 200, 201):
                with self.subTest(counties=n, pairs=k), closing(sqlite3.connect(":memory:")) as db:
                    populate(db, n, k)
                    for table in ("PLOT", "COND", "POP_PLOT_STRATUM_ASSGN"):
                        db.execute(f"INSERT INTO {table} SELECT * FROM {table} LIMIT 1")
                    self.assertEqual(counts(db), ("ok", n, k))
                    db.execute("UPDATE PLOT SET COUNTYCD=? WHERE rowid=1", (n + 1,))
                    self.assertEqual(counts(db), ("visit", None, None))

    def test_conflict_checked_before_deduplication(self):
        for column, value in (("COUNTYCD", None), ("COUNTYCD", 1.0), ("COUNTYCD", "001"),
                              ("COUNTYCD", 0), ("COUNTYCD", 1000), ("COUNTYCD", 21),
                              ("STATECD", 22), ("PREV_PLT_CN", "private-0"),
                              ("PREV_PLT_CN", "another"), ("MEASYEAR", 2022)):
            for index in (1, 2):
                with self.subTest(column=column, value=value, index=index), closing(sqlite3.connect(":memory:")) as db:
                    populate(db, 1, 1)
                    db.execute("INSERT INTO PLOT SELECT * FROM PLOT")
                    db.execute(f"UPDATE PLOT SET CN=' private-0 ', {column}=? WHERE rowid=?", (value, index))
                    self.assertEqual(counts(db), ("visit", None, None))

    def test_absent_population_differs_from_zero_eligible_visits(self):
        with closing(sqlite3.connect(":memory:")) as db:
            populate(db)
            self.assertEqual(counts(db, state=22), ("evaluation", None, None))
            self.assertEqual(counts(db, pin=PIN + 1), ("evaluation", None, None))
            db.execute("DELETE FROM COND")
            self.assertEqual(counts(db), ("ok", 0, 0))
            self.assertEqual(counts(db, state=22), ("evaluation", None, None))
            db.execute("INSERT INTO POP_EVAL SELECT * FROM POP_EVAL")
            self.assertEqual(counts(db), ("evaluation", None, None))
            db.execute("DELETE FROM POP_EVAL")
            self.assertEqual(counts(db), ("evaluation", None, None))
            db.execute("INSERT INTO POP_EVAL VALUES (?,48)", (PIN,))
            db.execute("DELETE FROM POP_PLOT_STRATUM_ASSGN")
            self.assertEqual(counts(db), ("evaluation", None, None))

    def test_provisional_window_and_join(self):
        with closing(sqlite3.connect(":memory:")) as db:
            populate(db, 11, 11)
            db.executescript("""
                UPDATE PLOT SET MEASYEAR=2014 WHERE rowid=2;
                UPDATE PLOT SET MEASYEAR=2026 WHERE rowid=3;
                UPDATE PLOT SET PREV_PLT_CN=NULL WHERE rowid=4;
                UPDATE PLOT SET PREV_PLT_CN=char(32,9,13,10) WHERE rowid=5;
                UPDATE POP_PLOT_STRATUM_ASSGN SET EVALID=482024 WHERE rowid=6;
                UPDATE COND SET FORTYPCD=162 WHERE rowid=7;
                UPDATE COND SET STDORGCD=0 WHERE rowid=8;
                UPDATE PLOT SET COUNTYCD=NULL WHERE rowid BETWEEN 2 AND 8;
                UPDATE COND SET PLT_CN=' private-8 ' WHERE rowid=9;
                UPDATE PLOT SET COUNTYCD=1 WHERE rowid=10;
            """)
            self.assertEqual(counts(db), ("ok", 3, 4))


class Command(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.engine = Path(shutil.which("sqlite3") or "/missing/sqlite3")
        cls.engine_pin = sha256(cls.engine.read_bytes()).hexdigest()

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.path = self.root / "private-fia ?# 17.sqlite"
        with closing(sqlite3.connect(self.path)) as db:
            populate(db)
        (self.root / ".sqliterc").write_text(".print private-poison\n.quit 9\n")

    def change(self, sql):
        with closing(sqlite3.connect(self.path)) as db:
            db.executescript(sql)
            db.commit()

    def run_command(self, *extra, state="TX", pin=str(PIN), snapshot=None, engine=None, status=0):
        original = self.path.read_bytes()
        supplied = snapshot or sha256(original).hexdigest()
        before = set(self.root.iterdir())
        result = subprocess.run(
            [sys.executable, "-BI", ROOT / "ingest/fiadb_counts.py", self.path, "--state", state,
             "--evalid", pin, "--sha256", supplied, "--sqlite3", self.engine,
             "--sqlite3-sha256", engine or self.engine_pin, *extra],
            env=dict(os.environ, HOME=str(self.root)), cwd=self.root, text=True, capture_output=True, timeout=15)
        self.assertEqual(result.returncode, status, result.stderr + result.stdout)
        self.assertEqual(self.path.read_bytes(), original)
        self.assertEqual(set(self.root.iterdir()), before)
        for text in ("private-", "prev-", "PLT_CN", "Traceback", str(self.root), self.engine.name + ":"):
            self.assertNotIn(text, result.stdout + result.stderr)
        if status:
            self.assertEqual(result.stdout, "")
            self.assertTrue(result.stderr)
            return result.stderr
        self.assertEqual(result.stderr, "")
        return result.stdout

    def test_provenance_read_only_and_replay(self):
        self.path.chmod(0o400)
        raw = self.run_command()
        self.assertEqual(raw, self.run_command(state="tx"))
        version = subprocess.check_output([self.engine, "-version"], text=True).split()[0]
        self.assertEqual(json.loads(raw), dict(
            label="provisional", state="TX", evalid=PIN, county_clusters=20, valid_2015_2025_pairs=200,
            snapshot_sha256=sha256(self.path.read_bytes()).hexdigest(),
            predicate_sha256=sha256(QUERY.encode()).hexdigest(),
            engine=dict(name="sqlite3", binary_sha256=self.engine_pin, version=version)))

    def test_scope_and_thresholds_on_disk(self):
        self.change("DELETE FROM PLOT WHERE rowid=200; UPDATE PLOT SET COUNTYCD=1 WHERE COUNTYCD=20;")
        report = json.loads(self.run_command())
        self.assertEqual((report["county_clusters"], report["valid_2015_2025_pairs"]), (19, 199))
        self.change("INSERT INTO PLOT SELECT * FROM PLOT ORDER BY rowid DESC; INSERT INTO COND SELECT * FROM COND;")
        again = json.loads(self.run_command())
        self.assertNotEqual(again.pop("snapshot_sha256"), report.pop("snapshot_sha256"))
        self.assertEqual(again, report)
        self.change("DELETE FROM COND;")
        empty = json.loads(self.run_command())
        self.assertEqual((empty["county_clusters"], empty["valid_2015_2025_pairs"]), (0, 0))
        self.assertIn("REF-257", self.run_command(state="LA", status=3))

    def test_evaluation_and_conflicting_repeats(self):
        self.assertIn("REF-257", self.run_command(pin="482024", status=3))
        self.change("INSERT INTO PLOT SELECT CN,PREV_PLT_CN,STATECD,21,MEASYEAR FROM PLOT WHERE rowid=1;")
        self.assertIn("REF-218", self.run_command(status=3))
        self.change("UPDATE PLOT SET COUNTYCD=NULL WHERE rowid=1;")
        self.assertIn("REF-218", self.run_command(status=3))

    def test_database_and_executable_pins(self):
        old = sha256(self.path.read_bytes()).hexdigest()
        self.change("UPDATE PLOT SET COUNTYCD=20 WHERE rowid=1;")
        self.assertIn("snapshot digest", self.run_command(snapshot=old, status=3))
        self.assertIn("executable digest", self.run_command(engine="0" * 64, status=3))
        for flag, value in (("--evalid", str(PIN)), ("--state", "LA"),
                            ("--sha256", old), ("--sqlite3", "private-conflict")):
            self.run_command(flag, value, status=2)
        for bad in ("0", "4294967296", "0482023", "1\n.print private-leak"):
            self.run_command(pin=bad, status=2)

    def test_binary_substitutions_reach_the_command(self):
        original = self.path.read_bytes()
        for table, field, outcome in BINARY_CASES:
            with self.subTest(table=table, field=field):
                self.path.write_bytes(original)
                self.change(f"UPDATE {table} SET {field}=CAST({field} AS BLOB);")
                if outcome == "excluded":
                    report = json.loads(self.run_command())
                    self.assertEqual((report["county_clusters"], report["valid_2015_2025_pairs"]), (0, 0))
                else:
                    ref = "REF-257" if outcome == "evaluation" else "REF-218"
                    self.assertIn(ref, self.run_command(status=3))

    def test_sidecars_are_not_ignored(self):
        for suffix in ("-wal", "-shm", "-journal"):
            sidecar = Path(str(self.path) + suffix)
            sidecar.write_bytes(b"private-sidecar")
            self.assertIn("standalone", self.run_command(status=3))
            self.assertEqual(sidecar.read_bytes(), b"private-sidecar")
            sidecar.unlink()

    def test_malformed_schema_and_content(self):
        self.change("ALTER TABLE PLOT RENAME TO source; CREATE VIEW PLOT AS SELECT * FROM source;")
        self.assertIn("ordinary", self.run_command(status=3))
        self.change("DROP VIEW PLOT; CREATE TABLE PLOT AS SELECT CN FROM source;")
        self.run_command(status=3)
        self.path.write_bytes(b"private-corrupt")
        self.run_command(status=3)


if __name__ == "__main__":
    unittest.main()
