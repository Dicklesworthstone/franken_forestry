"""Count provisional visits and optionally measure EXPGROW support in one FIADB member."""

import argparse
from datetime import date
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys


SQL = Path(__file__).resolve().parent / "crates/fforest-ingest/src/sources/fiadb_counts.sql"
GROWTH = Path(__file__).resolve().with_name("fiadb_growth.sql")
REGIONS = {"TX": "east_tx", "LA": "west_la"}
STATES = {"TX": 48, "LA": 22, "AL": 1, "MS": 28, "GA": 13, "OR": 41, "WA": 53}
SCHEMA = """SELECT count(*) AS tables_present FROM pragma_table_list
WHERE schema = 'main' AND type = 'table'
AND upper(name) IN ('PLOT','COND','POP_EVAL','POP_PLOT_STRATUM_ASSGN'{});"""


class Refused(Exception):
    """Only fixed diagnostic strings may leave this command."""


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        self.exit(2, "Invalid arguments. See fiadb_counts.py --help.\n")


def options(parser=None):
    standalone_member = parser is None
    if standalone_member:
        parser = Arguments(description=__doc__, allow_abbrev=False)
        parser.add_argument("database", type=Path, help="standalone, uncompressed state SQLite file")
    parser.add_argument("--sha256", action="append", required=standalone_member,
                        help="expected SHA-256 of the SQLite member")
    # Keep every occurrence so a later flag cannot silently replace an earlier pin.
    for flag, help_text in (
        ("--sqlite3", "path to the approved sqlite3 executable"),
        ("--sqlite3-sha256", "expected SHA-256 of the executable"),
        ("--state", "state abbreviation, e.g. TX"),
        ("--evalid", "single positive population evaluation ID"),
    ):
        parser.add_argument(flag, action="append", required=True, help=help_text)
    parser.add_argument("--growth-selection", action="append", type=Path,
                        help="reviewed TX or LA EXPGROW selection including the county roster")
    parser.add_argument("--selection-sha256", action="append", help="SHA-256 of the selection JSON")
    parser.add_argument("--county-support", action="store_true",
                        help="include sorted FIPS with positive growth support (requires a growth selection)")
    args = parser.parse_args()
    for key, value in vars(args).items():
        if isinstance(value, list):
            if len(value) != 1:
                parser.error("duplicate pin")
            setattr(args, key, value[0])
    args.state = args.state.upper()
    if (args.state not in STATES or not re.fullmatch("[1-9][0-9]{0,9}", args.evalid)
            or int(args.evalid) > 2**32 - 1
            or not re.fullmatch("[0-9a-f]{64}", args.sqlite3_sha256)
            or (args.sha256 is not None and not re.fullmatch("[0-9a-f]{64}", args.sha256))):
        parser.error("invalid pin")
    if ((args.growth_selection is None) != (args.selection_sha256 is None)
            or args.county_support and args.growth_selection is None
            or args.growth_selection is not None and
            (args.state not in REGIONS or not re.fullmatch("[0-9a-f]{64}", args.selection_sha256))):
        parser.error("invalid growth selection")
    return args


def unique_object(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise Refused("Duplicate JSON field or county.")
    return obj


def growth_query(args, predicate):
    """Bind the exact member to the supplied release metadata and county classification."""
    with args.growth_selection.open("rb") as stream:
        raw = stream.read(65537)
    if len(raw) > 65536 or hashlib.sha256(raw).hexdigest() != args.selection_sha256:
        raise Refused("Growth selection digest or size mismatch.")
    selection = json.loads(raw.decode(), object_pairs_hook=unique_object)
    fields = {"snapshot_sha256", "state", "evalid", "effective_release", "volume_edition", "counties"}
    if (not isinstance(selection, dict) or selection.keys() != fields
            or selection["snapshot_sha256"] != args.sha256 or selection["state"] != args.state
            or type(selection["evalid"]) is not int or selection["evalid"] != int(args.evalid)
            or selection["volume_edition"] != "NSVB-2023-09"):
        raise Refused("FFOREST-REF-258: mismatched growth selection or volume edition.")
    release = selection["effective_release"]
    try:
        if date.fromisoformat(release).isoformat() != release:
            raise ValueError
    except (ValueError, TypeError):
        raise Refused("FFOREST-REF-258: invalid effective release date.") from None

    counties = selection["counties"]
    if not isinstance(counties, dict) or not counties:
        raise Refused("Missing county roster.")
    region = REGIONS[args.state]
    rows = []
    for fips, area in sorted(counties.items()):
        if (not re.fullmatch(f"{STATES[args.state]}[0-9]{{3}}", fips)
                or fips.endswith("000") or area not in (region, "other")):
            raise Refused("Invalid county roster.")
        # Only integers derived from validated keys and region flags enter SQL.
        rows.append(f"({int(fips[-3:])},{int(area == region)})")
    common, marker, _ = predicate.partition(b"/* growth:summary */")
    if not marker or common.count(b"/* growth:interval */") != 1:
        raise Refused("Missing shared FIADB query.")
    common = common.replace(b"/* growth:interval */", b", REMPER AS period")
    roster = ", roster(county, regional) AS (VALUES " + ",".join(rows) + ")\n"
    # Preserve the original predicate bytes unless the caller requests the
    # supporting FIPS. Collect only valid integer codes, even on a refused input.
    growth = GROWTH.read_bytes()
    if growth.count(b"/* growth:collect */") != 1 or growth.count(b"/* growth:emit */") != 1:
        raise Refused("Missing growth query.")
    collect = (b", group_concat(DISTINCT county) FILTER (WHERE years > 0"
               b" AND typeof(county) = 'integer' AND county BETWEEN 1 AND 999) AS supported")
    growth = growth.replace(b"/* growth:collect */", collect if args.county_support else b"")
    growth = growth.replace(b"/* growth:emit */", b", supported" if args.county_support else b"")
    return common + roster.encode() + growth, selection


def growth_report(row, selection, digest, county_support):
    if row.get("status") == "growth":
        raise Refused("FFOREST-REF-257: no matching EXPGROW evaluation.")
    if row.get("status") == "roster":
        raise Refused("FFOREST-REF-218: visit outside the supplied county roster.")
    if row.get("status") == "period":
        raise Refused("FFOREST-REF-218: invalid or inconsistent remeasurement period.")
    fields = ("provisional_pairs", "provisional_counties", "pairs", "counties",
              "regional_pairs", "regional_counties", "missing", "nonpositive")
    if row.get("status") != "ok" or any(type(row.get(k)) is not int or row[k] < 0 for k in fields):
        raise Refused("Unexpected growth aggregates.")
    total, clusters, pairs, counties, regional, local, missing, nonpositive = (row[k] for k in fields)
    if (total != pairs + missing + nonpositive or not local <= counties <= clusters <= 999
            or regional > pairs or local > regional or counties > pairs or clusters > total):
        raise Refused("Inconsistent growth aggregates.")
    state = selection["state"]
    report = dict(label="growth_support", evaluation_type="EXPGROW", selection_sha256=digest,
                  volume_edition=selection["volume_edition"], effective_release=selection["effective_release"],
                  provisional=dict(counties=clusters, pairs=total),
                  excluded=dict(missing_remper=missing, nonpositive_remper=nonpositive),
                  statewide=dict(counties=counties, pairs=pairs),
                  region=dict(name=REGIONS[state], counties=local, pairs=regional))
    if state == "TX":
        report["tx_shortfall"] = dict(counties=max(0, 20 - counties), pairs=max(0, 200 - pairs))
    if county_support:
        raw = row.get("supported")
        codes = [] if raw is None else raw.split(",")
        keys = sorted(f"{STATES[state]}{int(code):03}" for code in codes)
        roster = selection["counties"]
        subset = [key for key in keys if roster.get(key) == REGIONS[state]]
        if (len(keys) != counties or len(set(keys)) != counties
                or not roster.keys() >= set(keys) or len(subset) != local):
            raise Refused("Inconsistent county support.")
        report["county_support"] = dict(statewide=keys, region=subset)
    return report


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
    predicate = SQL.read_bytes()
    selection = None
    if args.growth_selection is not None:
        predicate, selection = growth_query(args, predicate)
    schema = SCHEMA.format(",'POP_EVAL_TYP'" if selection else "")
    if json.loads(execute(command, setup + schema)) != [{"tables_present": 5 if selection else 4}]:
        raise Refused("The required FIADB tables must be ordinary SQLite tables.")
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
    metadata = dict(state=args.state, evalid=int(args.evalid), snapshot_sha256=args.sha256,
                    predicate_sha256=hashlib.sha256(predicate).hexdigest(),
                    engine=dict(name="sqlite3", version=release[0].decode(), binary_sha256=args.sqlite3_sha256))
    if selection:
        return metadata | growth_report(row, selection, args.selection_sha256, args.county_support)
    counties = row.get("county_clusters")
    visits = row.get("valid_2015_2025_pairs")
    if (row.get("status") != "ok" or type(counties) is not int or type(visits) is not int
            or not 0 <= counties <= min(visits, 999) or bool(counties) != bool(visits)):
        raise Refused("Unexpected SQLite aggregates.")
    return dict(metadata, label="provisional", county_clusters=counties, valid_2015_2025_pairs=visits)


def main(parser=None, operation=measure):
    try:
        report = operation(options(parser))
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
