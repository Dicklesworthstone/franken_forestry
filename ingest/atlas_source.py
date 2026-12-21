"""Bundle exactly the source and tests needed to reproduce the field atlas.

No filesystem discovery, build cache, Git metadata or captured data belongs in
this archive. The order, file mode and timestamp do not depend on the checkout.
The reader checks each member without interpreting or extracting it.
"""
from hashlib import sha256
from io import BytesIO
import re
from zipfile import ZipFile, ZipInfo, ZIP_STORED

from atlas_guide import REPO

TESTS = (
    "atlas_alignment", "atlas_area", "atlas_catalog", "atlas_grids", "atlas_naip",
    "atlas_naip_change", "atlas_naip_summary", "atlas_payload", "atlas_repeated", "atlas_roads",
    "atlas_second_survey", "atlas_source", "atlas_structure", "atlas_verify",
    "atlas_verify_aerial", "atlas_verify_catalog", "atlas_verify_history", "atlas_verify_inspect",
    "atlas_verify_sections", "atlas_verify_terrain", "lidar_compare", "lidar_points",
    "lidar_report", "lidar_sections", "treatment_history", "treatment_history_report",
    "treatment_overlap", "treatment_timing", "fia_counties", "timber_screen",
)
EXTRAS = ("LICENSE", *(f"ingest/test_{name}.py" for name in TESTS),
          *(f"ingest/test_atlas_{name}.mjs" for name in
            ("exports", "national", "overlap", "selection", "site", "transect", "trips")))
NAME = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9._-]*")
STAMP = (1980, 1, 1, 0, 0, 0)
MODE = 0o100644 << 16


def inventory(code, guide, extras):
    if extras.keys() != set(EXTRAS):
        raise ValueError("Different atlas test or license roster")
    expected = dict(extras)
    for group in ({f"ingest/{name}": pin for name, pin in code.items()}, guide):
        for name, pin in group.items():
            if (not all(NAME.fullmatch(x) for x in name.split("/"))
                    or not name.startswith(("ingest/", "docs/", "crates/", "e2e/"))
                    or expected.setdefault(name, pin) != pin):
                raise ValueError(f"Unexpected or conflicting source {name}")
    if len({s.casefold() for s in expected}) != len(expected):
        raise ValueError("Ambiguous archive path")
    return expected


def build(code, guide, *, repo=REPO):
    extras = {name: sha256((repo/name).read_bytes()).hexdigest() for name in EXTRAS}
    contents = inventory(code, guide, extras)
    buf = BytesIO()
    with ZipFile(buf, "w", compression=ZIP_STORED) as output:
        for name, pin in sorted(contents.items()):
            path = repo/name
            if path.resolve() != path or not path.is_file():
                raise ValueError(f"Unexpected source path {name}")
            data = path.read_bytes()
            if not data or sha256(data).hexdigest() != pin:
                raise ValueError(f"Different source contents {name}")
            member = ZipInfo(name, STAMP)
            member.create_system = 3
            member.external_attr = MODE
            output.writestr(member, data)
    data = buf.getvalue()
    return data, dict(bytes=len(data), sha256=sha256(data).hexdigest(), files=len(contents), extras=extras)


def verify(path, info, code, guide):
    """Verify the edition and the precise, ordered set of regular files."""
    expected = inventory(code, guide, info["extras"])
    if info["files"] != len(expected) or path.stat().st_size != info["bytes"]:
        raise ValueError("Different source inventory or length")
    data = path.read_bytes()
    if sha256(data).hexdigest() != info["sha256"]:
        raise ValueError("Different source archive")
    with ZipFile(BytesIO(data), "r") as archive:
        if archive.namelist() != sorted(expected) or archive.comment:
            raise ValueError("Missing, repeated, reordered or stale source files")
        for item in archive.infolist():
            if (item.compress_type != ZIP_STORED or item.create_system != 3 or item.date_time != STAMP
                    or item.external_attr != MODE or item.extra or item.comment or item.flag_bits
                    or item.orig_filename != item.filename or item.compress_size != item.file_size
                    or not item.file_size or item.file_size > len(data)
                    or sha256(archive.read(item)).hexdigest() != expected[item.filename]):
                raise ValueError(f"Different archived source {item.filename}")
    return len(expected)
