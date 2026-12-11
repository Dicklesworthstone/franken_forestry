"""Exercise the real CLI. Run python3 -I e2e/data_catalog_roles.py /path/to/fforest."""

import datetime
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def source(key, method):
    return f"""
[[source]]
key = "{key}"
publisher = "Catalog fixture"
canonical_url = "https://example.org/{key}"
terms_url = "https://example.org/terms"
mvc_tier = "Mvc0Wedge"
proxy_for = ["tms.south"]
gotchas = ["synthetic"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "{key}.price"
fields = ["price"]
method = "{method}"
lineage = ["{key}"]
"""


EMPTY = "# No approved sources\n"
ROWS = source("tx.obs", "AdministrativeReport") + source("tx.model", "ModelBasedEstimate")
MIXED = source("tx.both", "AdministrativeReport") + """
[[source.product]]
product_id = "tx.both.index"
fields = ["index"]
method = "ModelBasedEstimate"
lineage = ["tx.both"]
"""

# None expects a usage refusal. An empty list expects a successful empty catalog.
CASES = [
    ("empty", EMPTY, ["--role", "observation"], []),
    ("empty_typo", EMPTY, ["--role", "observtion"], None),
    ("unfiltered", ROWS, [], ["tx.model", "tx.obs"]),
    ("observed", ROWS, ["--role", "observation"], ["tx.obs"]),
    ("alias", ROWS, ["--role", "MEASURED"], ["tx.obs"]),
    ("prior", ROWS, ["--role", "prior"], ["tx.model"]),
    ("model", ROWS, ["--role", "Model"], ["tx.model"]),
    ("disjoint", ROWS, ["--role", "prior", "--source", "tx.obs"], []),
    ("typo", ROWS, ["--role", "observtion"], None),
    ("mixed", MIXED, ["--role", "measured"], ["tx.both"]),
]


def run_case(binary, root, label, fixture, flags, keys):
    path = root / "registries" / "sources.toml"
    data = fixture.encode()
    path.write_bytes(data)
    expected = {"exit": 2, "code": "FFOREST-REF-110"} if keys is None else {
        "exit": 0, "count": len(keys), "keys": keys,
    }
    start = time.monotonic()
    proc = subprocess.run(
        [binary, "data", "catalog", "--json", *flags],
        cwd=root, env={"FFOREST_DATA_ROOT": str(root)}, capture_output=True, timeout=15,
    )
    observed = {"exit": proc.returncode}
    try:
        payload = json.loads(proc.stdout)
        # Fixtures contain only ASCII keys, strings, booleans and integers.
        canonical = json.dumps(payload, sort_keys=True, separators=(",", ":")) + "\n"
        if proc.stdout != canonical.encode():
            observed["canonical"] = False
        if "code" in payload:
            observed["code"] = payload["code"]
        if "sources" in payload:
            observed["count"] = payload["count"]
            observed["keys"] = [row["key"] for row in payload["sources"]]
        if label == "mixed":
            products = payload["sources"][0]["products"]
            methods = sorted(p["method"] for p in products)
            if methods != ["AdministrativeReport", "ModelBasedEstimate"]:
                observed["methods"] = methods
    except (ValueError, KeyError, TypeError, IndexError) as error:
        observed["decode_error"] = str(error)
    if not path.is_file() or path.read_bytes() != data:
        observed["input_changed"] = True
    ok = observed == expected
    print(json.dumps({
        "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "bead": "ff-wp-03-bmd.2", "step": label, "flags": flags,
        "input_sha256": hashlib.sha256(data).hexdigest(),
        "expected": expected, "observed": observed, "exit_code": proc.returncode,
        "wall_ms": round(1000 * (time.monotonic() - start)), "verdict": "pass" if ok else "fail",
    }, sort_keys=True), flush=True)
    if not ok:
        print(label, proc.stdout, proc.stderr, file=sys.stderr)
    return ok


def main(binary):
    with tempfile.TemporaryDirectory(prefix="ff-catalog-") as directory:
        root = Path(directory)
        (root / "registries").mkdir()
        results = [run_case(binary, root, *case) for case in CASES]
    return 0 if all(results) else 8


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]).resolve(strict=True)))
