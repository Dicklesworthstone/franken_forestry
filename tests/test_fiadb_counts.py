"""The Week-1 predicate runs on generated SQLite tables. No publisher data."""

from contextlib import closing
from pathlib import Path
import sqlite3
import unittest


ROOT = Path(__file__).resolve().parents[1]
QUERY = (ROOT / "ingest/crates/fforest-ingest/src/sources/fiadb_counts.sql").read_text()
PIN = 482023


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


if __name__ == "__main__":
    unittest.main()
