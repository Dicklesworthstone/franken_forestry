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

    def growth_data(self):
        self.change("""
            ALTER TABLE POP_EVAL ADD COLUMN CN;
            UPDATE POP_EVAL SET CN='98765432109876543';
            CREATE TABLE POP_EVAL_TYP (EVAL_CN, STATECD, EVAL_TYP);
            INSERT INTO POP_EVAL_TYP VALUES ('98765432109876543',48,'EXPGROW'),
                                            ('98765432109876543',48,'EXPMORT'),
                                            ('98765432109876544',48,'EXPGROW');
            ALTER TABLE PLOT ADD COLUMN REMPER;
            UPDATE PLOT SET REMPER=5.1;
        """)
        return dict(state="TX", evalid=PIN, effective_release="2026-02-01",
                    volume_edition="NSVB-2023-09",
                    counties={f"48{i:03}": "east_tx" if i <= 15 else "other" for i in range(1, 21)})

    def growth(self, selection, *, status=0, state="TX", transform=None, support=False):
        pin = self.root / "private-review.json"
        data = dict(snapshot_sha256=sha256(self.path.read_bytes()).hexdigest()) | selection
        raw = json.dumps(data).encode()
        if transform:
            raw = transform(raw)
        pin.write_bytes(raw)
        digest = sha256(raw).hexdigest()
        result = self.run_command("--growth-selection", str(pin), "--selection-sha256", digest,
                                  *(["--county-support"] if support else []),
                                  status=status, state=state)
        self.assertEqual(pin.read_bytes(), raw)
        if status:
            return result
        report = json.loads(result)
        self.assertEqual(report["selection_sha256"], digest)
        self.assertEqual(report["snapshot_sha256"], data["snapshot_sha256"])
        self.assertEqual(report["label"], "growth_support")
        self.assertEqual(report["evaluation_type"], "EXPGROW")
        self.assertNotIn("98765432109876543", result)
        self.assertNotIn("verdict", report)
        return report

    def test_growth_support_tracks_only_counties_with_eligible_pairs(self):
        self.run_command("--county-support", status=2)
        selection = self.growth_data()
        self.change("""
            UPDATE PLOT SET REMPER=NULL WHERE COUNTYCD=3;
            UPDATE PLOT SET REMPER=0 WHERE COUNTYCD=17;
            INSERT INTO PLOT SELECT * FROM PLOT;
            INSERT INTO COND SELECT * FROM COND;
        """)
        ordinary = self.growth(selection)
        self.assertNotIn("county_support", ordinary)
        reported = self.growth(selection, support=True)
        self.assertEqual(reported, self.growth(selection, support=True))
        eligible = sorted(set(selection["counties"]) - {"48003", "48017"})
        self.assertEqual(reported.pop("county_support"),
                         dict(statewide=eligible, region=eligible[:14]))
        self.assertNotEqual(ordinary.pop("predicate_sha256"), reported.pop("predicate_sha256"))
        self.assertEqual(reported, ordinary)
        self.change("DELETE FROM COND")
        self.assertEqual(self.growth(selection, support=True)["county_support"],
                         dict(statewide=[], region=[]))

    def test_growth_shortfall(self):
        selection = self.growth_data()
        initial = self.growth(selection)
        self.assertEqual(initial, self.growth(selection))
        self.assertEqual(initial["statewide"], dict(counties=20, pairs=200))
        self.assertEqual(initial["tx_shortfall"], dict(counties=0, pairs=0))
        self.assertEqual(initial["region"], dict(name="east_tx", counties=15, pairs=150))
        self.change("""
            UPDATE PLOT SET REMPER=NULL WHERE COUNTYCD=20;
            UPDATE PLOT SET REMPER=0 WHERE rowid=1;
            UPDATE PLOT SET REMPER=-1.1 WHERE rowid=2;
            INSERT INTO PLOT SELECT * FROM PLOT;
            INSERT INTO COND SELECT * FROM COND;
            INSERT INTO POP_PLOT_STRATUM_ASSGN SELECT * FROM POP_PLOT_STRATUM_ASSGN;
        """)
        self.assertEqual(json.loads(self.run_command())["valid_2015_2025_pairs"], 200)
        reduced = self.growth(selection)
        self.assertEqual(reduced["provisional"], initial["statewide"])
        self.assertEqual(reduced["statewide"], dict(counties=19, pairs=188))
        self.assertEqual(reduced["region"], dict(name="east_tx", counties=15, pairs=148))
        self.assertEqual(reduced["excluded"], dict(missing_remper=10, nonpositive_remper=2))
        self.assertEqual(reduced["tx_shortfall"], dict(counties=1, pairs=12))
        self.change("UPDATE PLOT SET REMPER=NULL;")
        self.assertEqual(self.growth(selection)["tx_shortfall"], dict(counties=20, pairs=200))
        self.change("DELETE FROM COND;")
        self.assertEqual(self.growth(selection)["provisional"], dict(counties=0, pairs=0))

    def test_growth_matches_type_to_the_selected_population(self):
        selection = self.growth_data()
        original = self.path.read_bytes()
        for expr in ("EVAL_CN='98765432109876544'", "STATECD=22", "STATECD=NULL",
                     "EVAL_TYP='EXPCURR'", "EVAL_TYP=CAST(EVAL_TYP AS BLOB)"):
            with self.subTest(expr=expr):
                self.path.write_bytes(original)
                self.change(f"UPDATE POP_EVAL_TYP SET {expr} WHERE rowid=1;")
                self.assertIn("REF-257", self.growth(selection, status=3))
        self.path.write_bytes(original)
        self.change("INSERT INTO POP_EVAL SELECT 482024,STATECD,CN FROM POP_EVAL;")
        self.assertIn("REF-257", self.growth(selection, status=3))
        self.path.write_bytes(original)
        self.change("INSERT INTO POP_EVAL_TYP SELECT * FROM POP_EVAL_TYP;")
        self.assertEqual(self.growth(selection)["statewide"]["pairs"], 200)
        self.change("ALTER TABLE POP_EVAL_TYP RENAME TO source; CREATE VIEW POP_EVAL_TYP AS SELECT * FROM source;")
        self.assertIn("ordinary", self.growth(selection, status=3))

    def test_growth_roster_and_pins(self):
        selection = self.growth_data()
        pin = self.root / "private-review.json"
        pin.write_text("{}")
        self.run_command("--growth-selection", str(pin), status=2)
        self.run_command("--selection-sha256", "a" * 64, status=2)
        self.assertIn("digest", self.run_command("--growth-selection", str(pin),
                                                "--selection-sha256", "a" * 64, status=3))
        for change in ({"snapshot_sha256": "0" * 64}, {"state": "LA"}, {"evalid": PIN + 1},
                       {"evalid": float(PIN)}, {"effective_release": "2025-02-29"},
                       {"volume_edition": "CRM"}, {"private-injected": "not allowed"}):
            with self.subTest(change=change):
                self.assertIn("REF-258", self.growth(selection | change, status=3))
        for county, region in (("48000", "other"), ("4801", "east_tx"), ("22001", "other"),
                               ("48001", "west_la"), ("48001", None), ("48);", "other")):
            changed = selection["counties"] | {county: region}
            self.assertIn("roster", self.growth(selection | {"counties": changed}, status=3))
        duplicate = lambda raw: raw.replace(b'"48001":', b'"48001":"other","48001":')
        self.assertIn("Duplicate", self.growth(selection, status=3, transform=duplicate))
        del selection["counties"]["48001"]
        self.assertIn("REF-218", self.growth(selection, status=3))

    def test_growth_interval_types_and_conflicts(self):
        selection = self.growth_data()
        original = self.path.read_bytes()
        for value in ("'0'", "'5 years'", "x'35'", "1e999", "-1e999"):
            with self.subTest(value=value):
                self.change(f"UPDATE PLOT SET REMPER={value} WHERE rowid=1;")
                self.assertIn("REF-218", self.growth(selection, status=3))
        for value in ("NULL", "0", "5.2"):
            with self.subTest(value=value):
                self.path.write_bytes(original)
                self.change(f"""INSERT INTO PLOT SELECT CN,PREV_PLT_CN,STATECD,COUNTYCD,MEASYEAR,
                                {value} FROM PLOT WHERE rowid=1;""")
                self.assertIn("REF-218", self.growth(selection, status=3))
        self.change("UPDATE PLOT SET REMPER='bad',MEASYEAR=2014 WHERE rowid=201;")
        self.assertEqual(self.growth(selection)["statewide"]["pairs"], 200)
        self.change("UPDATE PLOT SET PREV_PLT_CN=CN WHERE rowid=1;")
        self.assertIn("REF-218", self.growth(selection, status=3))

    def test_growth_west_la_has_no_invented_threshold(self):
        selection = self.growth_data()
        self.change("""
            UPDATE POP_EVAL SET STATECD=22;
            UPDATE POP_EVAL_TYP SET STATECD=22;
            UPDATE PLOT SET STATECD=22, REMPER=1;
        """)
        selection.update(state="LA", counties={f"22{i:03}": "west_la" if i == 1 else "other"
                                               for i in range(1, 21)})
        report = self.growth(selection, state="LA")
        self.assertEqual(report["region"], dict(name="west_la", counties=1, pairs=10))
        self.assertEqual(report["statewide"], dict(counties=20, pairs=200))
        self.assertFalse(any("shortfall" in key for key in report))
        selection["counties"]["22002"] = "west_la"
        revised = self.growth(selection, state="LA")
        support = self.growth(selection, state="LA", support=True)["county_support"]
        self.assertEqual(support, dict(statewide=sorted(selection["counties"]), region=["22001", "22002"]))
        self.assertNotEqual(report["predicate_sha256"], revised["predicate_sha256"])
        self.assertEqual(revised["region"]["pairs"], 20)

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
