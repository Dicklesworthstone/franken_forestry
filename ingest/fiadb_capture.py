"""Measure one public FIADB archive from a pinned Week-1 handoff, offline."""

import hashlib
import json
from pathlib import Path
import re
import sys
import tempfile
import zipfile
import zlib


HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from fiadb_counts import Arguments, Refused, main, measure, unique_object, verify

sys.path.insert(0, str(HERE.parent / "tools/week1"))
import store
from verify import raw_receipt_error


def checked_file(directory, name):
    path = directory / name
    if path.is_symlink() or not path.is_file():
        raise Refused("Missing or indirect public mirror object.")
    return path


def read_record(path, digest):
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest:
        raise Refused("Week-1 record digest mismatch.")
    record = json.loads(raw.decode(), object_pairs_hook=unique_object)
    if not isinstance(record, dict) or raw != store.p8(record):
        raise Refused("Expected a canonical Week-1 record.")
    return record


def binding_for(args):
    raw = args.handoff.read_bytes()
    if hashlib.sha256(raw).hexdigest() != args.handoff_sha256:
        raise Refused("Week-1 handoff digest mismatch.")
    handoff = json.loads(raw.decode(), object_pairs_hook=unique_object)
    if (not isinstance(handoff, dict) or handoff.keys() != {"manifest_sha256", "bindings"}
            or not isinstance(handoff["manifest_sha256"], str)
            or not re.fullmatch("[0-9a-f]{64}", handoff["manifest_sha256"])
            or not isinstance(handoff["bindings"], list)
            or not all(isinstance(row, dict) for row in handoff["bindings"])):
        raise Refused("Invalid Week-1 handoff.")
    matches = [row for row in handoff["bindings"]
               if row.get("publisher") == "usfs.fiadb" and row.get("release") == args.release]
    if len(matches) != 1 or matches[0].get("catalog") != "fia.fiadb." + args.state.lower():
        raise Refused("Expected one FIADB release for the requested state.")
    binding = matches[0]
    if "pending" in binding:
        raise Refused("FFOREST-REF-268: selected release is pending.")
    if binding.get("protected") is not False:
        raise Refused("Public FIADB captures only.")
    if (not isinstance(binding.get("vintage"), str) or not binding["vintage"].strip()
            or not isinstance(binding.get("held"), list) or "BD-110" not in binding["held"]):
        raise Refused("Incomplete FIADB handoff binding.")
    return binding


def public_archive(root, binding):
    mirror = root / "mirror" / "week1"
    for directory in (mirror, mirror / "status", mirror / "receipts", mirror / "raw"):
        if directory.resolve(strict=True) != directory:
            raise Refused("Expected a direct public mirror directory.")
    name = "usfs.fiadb__" + binding["release"] + ".json"
    status = read_record(checked_file(mirror / "status", name), binding.get("status_sha256"))
    if (status.get("source_id") != "usfs.fiadb" or status.get("release") != binding["release"]
            or status.get("status") != "captured" or status.get("custody") is not False
            or status.get("tier") not in ("T1", "T2") or status.get("refusal") is not None
            or status.get("receipt") != name or status.get("receipt_sha256") != binding.get("receipt_sha256")):
        raise Refused("Expected a captured public FIADB status for the selected receipt.")
    receipt = read_record(checked_file(mirror / "receipts", name), binding.get("receipt_sha256"))
    if raw_receipt_error(receipt, "usfs.fiadb"):
        raise Refused("Invalid FIADB capture receipt.")
    terms = checked_file(mirror / "raw", receipt["terms_sha256"])
    verify(terms, receipt["terms_sha256"], "Captured terms digest mismatch.")
    archive = checked_file(mirror / "raw", receipt["content_sha256"])
    if archive.stat().st_size != receipt["body_bytes"]:
        raise Refused("Captured archive size mismatch.")
    verify(archive, receipt["content_sha256"], "Captured archive digest mismatch.")
    return archive, receipt


def stage(archive, target, limit):
    # Week-1 receipts describe raw bytes only. Derive a member digest here,
    # outside capture. Never use an archive entry as a local path.
    try:
        with zipfile.ZipFile(archive) as source:
            entries = [info for info in source.infolist() if not info.is_dir()]
            if len(entries) != 1 or not 0 < entries[0].file_size <= limit:
                raise Refused("Expected one nonempty member within the expansion limit.")
            info = entries[0]
            if info.flag_bits & 1 or info.compress_type not in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED):
                raise Refused("Expected a stored or deflated public archive.")
            digest = hashlib.sha256()
            size = 0
            with source.open(info) as member, target.open("xb") as output:
                for chunk in iter(lambda: member.read(1 << 20), b""):
                    size += len(chunk)
                    if size > limit:
                        raise Refused("FIADB member exceeds the expansion limit.")
                    digest.update(chunk)
                    output.write(chunk)
            if size != info.file_size:
                raise Refused("Truncated FIADB member.")
            return size, digest.hexdigest()
    except (zipfile.BadZipFile, EOFError, zlib.error):
        raise Refused("Invalid FIADB archive.") from None


def captured(args):
    if not re.fullmatch("[A-Za-z0-9][A-Za-z0-9._-]*", args.release) or args.max_member_bytes <= 0:
        raise Refused("Invalid release or expansion limit.")
    root = args.root.resolve(strict=True)
    scratch = args.scratch.resolve(strict=True)
    if scratch.is_relative_to(root):
        raise Refused("Choose scratch space outside the capture store.")
    binding = binding_for(args)
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        args.database = Path(tmp) / "state.sqlite"
        # Use the same shared lock as Week-1 verification, and release it
        # before the SQLite scan. Only the pinned private copy is queried.
        with store.Store(root).run_lock(exclusive=False):
            archive, receipt = public_archive(root, binding)
            size, digest = stage(archive, args.database, args.max_member_bytes)
        if args.sha256 is None:
            args.sha256 = digest
        report = measure(args)
    report["capture"] = dict(handoff_sha256=args.handoff_sha256, receipt_sha256=binding["receipt_sha256"],
                             archive_sha256=receipt["content_sha256"], terms_sha256=receipt["terms_sha256"],
                             member_bytes=size)
    return report


if __name__ == "__main__":
    parser = Arguments(description=__doc__, allow_abbrev=False)
    for name, kind in (("root", Path), ("handoff", Path), ("handoff-sha256", str),
                       ("release", str), ("scratch", Path), ("max-member-bytes", int)):
        parser.add_argument("--" + name, required=True, type=kind, action="append")
    sys.exit(main(parser, captured))
