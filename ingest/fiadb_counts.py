"""Count provisional OPEN-DATA-1 support in one reviewed FIADB SQLite member."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys


SQL = Path(__file__).resolve().parent / "crates/fforest-ingest/src/sources/fiadb_counts.sql"
STATES = {"TX": 48, "LA": 22, "AL": 1, "MS": 28, "GA": 13, "OR": 41, "WA": 53}
SCHEMA = """SELECT count(*) AS tables_present FROM pragma_table_list
WHERE schema = 'main' AND type = 'table'
AND upper(name) IN ('PLOT','COND','POP_EVAL','POP_PLOT_STRATUM_ASSGN');"""


class Refused(Exception):
    """Only fixed diagnostic strings may leave this command."""


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        self.exit(2, "Invalid arguments. See fiadb_counts.py --help.\n")


def options():
    parser = Arguments(description=__doc__, allow_abbrev=False)
    parser.add_argument("database", type=Path, help="standalone, uncompressed state SQLite file")
    # Keep every occurrence so a later flag cannot silently replace an earlier pin.
    for flag, help_text in (
        ("--sha256", "expected SHA-256 of the SQLite member"),
        ("--sqlite3", "path to the approved sqlite3 executable"),
        ("--sqlite3-sha256", "expected SHA-256 of the executable"),
        ("--state", "state abbreviation, e.g. TX"),
        ("--evalid", "single positive population evaluation ID"),
    ):
        parser.add_argument(flag, action="append", required=True, help=help_text)
    args = parser.parse_args()
    for key, value in vars(args).items():
        if isinstance(value, list):
            if len(value) != 1:
                parser.error("duplicate pin")
            setattr(args, key, value[0])
    args.state = args.state.upper()
    if (args.state not in STATES or not re.fullmatch("[1-9][0-9]{0,9}", args.evalid)
            or int(args.evalid) > 2**32 - 1
            or not all(re.fullmatch("[0-9a-f]{64}", s) for s in (args.sha256, args.sqlite3_sha256))):
        parser.error("invalid pin")
    return args


def verify(path, digest, reason):
    if not path.is_file():
        raise Refused(reason)
    with path.open("rb") as stream:
        actual = hashlib.file_digest(stream, "sha256").hexdigest()
    if digest != actual:
        raise Refused(reason)


def standalone(path):
    # An immutable connection ignores these files. Refuse instead of silently
    # measuring a checkpoint older than an unmerged transaction.
    if any(os.path.lexists(str(path) + suffix) for suffix in ("-wal", "-shm", "-journal")):
        raise Refused("A standalone SQLite snapshot is required.")


def execute(command, script=""):
    result = subprocess.run(command, input=script.encode(), capture_output=True,
                            env={"LC_ALL": "C"}, timeout=300)
    if result.returncode or result.stderr:
        raise Refused("SQLite could not verify the supplied input.")
    return result.stdout


def measure(args):
    engine = Path(args.sqlite3).resolve(strict=True)
    db = args.database.resolve(strict=True)
    standalone(db)
    verify(engine, args.sqlite3_sha256, "SQLite executable digest mismatch.")
    verify(db, args.sha256, "SQLite snapshot digest mismatch.")
    release = execute([engine, "-version"]).split()
    if not release or not re.fullmatch(rb"[0-9]+\.[0-9]+\.[0-9]+", release[0]):
        raise Refused("Unrecognized SQLite version.")

    command = [engine, "-batch", "-bail", "-safe", "-readonly", "-init", os.devnull,
               "-json", db.as_uri() + "?mode=ro&immutable=1"]
    setup = "PRAGMA temp_store=MEMORY;\nPRAGMA trusted_schema=OFF;\n"
    if json.loads(execute(command, setup + SCHEMA)) != [{"tables_present": 4}]:
        raise Refused("The four FIADB tables must be ordinary SQLite tables.")

    predicate = SQL.read_bytes()
    # Changing temp_store clears SQLite's parameter table. Set it first.
    script = (setup + f".parameter set :pinned_evalid {int(args.evalid)}\n"
              f".parameter set :state_fips {STATES[args.state]}\n"
              "PRAGMA query_only=ON;\n" + predicate.decode())
    rows = json.loads(execute(command, script))
    standalone(db)
    verify(db, args.sha256, "SQLite snapshot changed during measurement.")
    verify(engine, args.sqlite3_sha256, "SQLite executable changed during measurement.")
    if not isinstance(rows, list) or len(rows) != 1 or not isinstance(rows[0], dict):
        raise Refused("Unexpected SQLite result.")
    row = rows[0]
    if row.get("status") == "evaluation":
        raise Refused("FFOREST-REF-257: missing or inconsistent state evaluation or assignment.")
    if row.get("status") == "visit":
        raise Refused("FFOREST-REF-218: invalid or conflicting remeasurement.")
    counties = row.get("county_clusters")
    visits = row.get("valid_2015_2025_pairs")
    if (row.get("status") != "ok" or type(counties) is not int or type(visits) is not int
            or not 0 <= counties <= min(visits, 999) or bool(counties) != bool(visits)):
        raise Refused("Unexpected SQLite aggregates.")
    return dict(label="provisional", state=args.state, evalid=int(args.evalid),
                county_clusters=counties, valid_2015_2025_pairs=visits,
                snapshot_sha256=args.sha256, predicate_sha256=hashlib.sha256(predicate).hexdigest(),
                engine=dict(name="sqlite3", version=release[0].decode(), binary_sha256=args.sqlite3_sha256))


def main():
    try:
        report = measure(options())
    except Refused as error:
        print(error, file=sys.stderr)
        return 3
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError):
        print("Unable to read or verify the supplied input.", file=sys.stderr)
        return 5
    print(json.dumps(report, sort_keys=True, separators=(",", ":")))
    return 0


if __name__ == "__main__":
    sys.exit(main())
