"""Translate Cargo's combined stderr and nightly libtest JSON stream to JUnit.

    python3 -I e2e/cargo_report.py selected.txt main-list.log ingest-list.log
    python3 -I e2e/cargo_report.py --expect selected.txt run.xml main.log ingest.log

Capture stdout and stderr together, with CARGO_TERM_COLOR=never. Use
"-- -Z unstable-options --format json --report-time" or "-- --list".
Keep independent exit codes. A JUnit file can describe a failing run.
Use --expect for the assembled run to catch a missing shard or target."""
import argparse
import json
from pathlib import Path
import re
from xml.etree import ElementTree as ET


def stream(path, listing=False):
    target = None
    pending = None
    complete = False
    listed = 0
    for line in Path(path).read_text(errors="replace").splitlines():
        line = line.strip()
        binary_header = line.startswith("Running ") and " (" in line
        if binary_header or line.startswith("Doc-tests "):
            if target and not complete:
                raise ValueError(f"Incomplete {target} in {path}")
            complete = False
        if binary_header:
            binary = line.rsplit(" (", 1)[1].split(")", 1)[0]
            target = re.sub(r"-[0-9a-f]{16}(?:\.exe)?$", "", Path(binary).name)
            # These two integration binaries share both a filename and a test name.
            if target == "labruntime_protocol":
                package = re.search(r"/build/(fforest-(?:ledger|runtime))/", binary)
                if not package:
                    raise ValueError(f"Cannot identify package of {binary}")
                target = package[1].replace("-", "_") + "::" + target
        elif line.startswith("Doc-tests "):
            target = "doc_" + line.split()[-1]
        elif listing:
            if line.endswith(": test"):
                if not target:
                    raise ValueError(f"Unbound test {line}")
                complete = False
                listed += 1
                yield target, {"name": line[:-6]}
            elif summary := re.fullmatch(r"(\d+) tests?, \d+ benchmarks?", line):
                if not target or int(summary[1]) != listed:
                    raise ValueError(f"Inconsistent listing for {target} in {path}")
                # Rustdoc can emit multiple groups under one Doc-tests header.
                complete = True
                listed = 0
        elif line.startswith("{") and '"type"' in line:
            entry = json.loads(line)
            event = entry.get("event")
            if entry.get("type") == "suite":
                if event == "started":
                    if pending is not None or not target:
                        raise ValueError(f"Unbound suite in {path}")
                    complete = False
                    pending = entry["test_count"]
                elif event in {"ok", "failed"}:
                    if pending != 0:
                        raise ValueError(f"{target} missing {pending} results")
                    complete = True
                    pending = None
                else:
                    raise ValueError(f"Unknown suite result in {path}: {entry}")
            if entry.get("type") == "test" and event in {"ok", "failed", "ignored"}:
                if not pending:
                    raise ValueError(f"Unexpected result in {path}: {entry['name']}")
                pending -= 1
                yield target, entry
    if not complete:
        raise ValueError(f"Incomplete suite in {path}")


def cases(paths, listing=False):
    seen = set()
    for path in paths:
        for binary, row in stream(path, listing):
            key = f"{binary}::{row['name']}: test"
            if key in seen:
                raise ValueError(f"Duplicate {key} in {path}")
            seen.add(key)
            yield binary, row, key


def report(output, paths, expect=None):
    root = ET.Element("testsuites")
    suite = None
    observed = set()
    for binary, row, key in cases(paths):
        observed.add(key)
        if suite is None or suite.get("name") != binary:
            suite = ET.SubElement(root, "testsuite", name=binary)
        case = ET.SubElement(suite, "testcase", classname=binary,
                             name=row["name"], time=str(row.get("exec_time", 0)))
        if row["event"] == "failed":
            detail = row.get("stdout") or row.get("message") or "test failed"
            detail = re.sub(r"[\x00-\x08\x0b\x0c\x0e-\x1f]", "", detail)
            ET.SubElement(case, "failure", message=detail[:480]).text = detail
        elif row["event"] == "ignored":
            ET.SubElement(case, "skipped", message=row.get("message", "ignored"))
    if not len(root):
        raise ValueError("No results")
    if expect:
        names = Path(expect).read_text().splitlines()
        expected = set(names)
        if len(names) != len(expected) or expected != observed:
            raise ValueError(f"{len(names) - len(expected)} duplicate listing entries, "
                             f"missing {sorted(expected - observed)[:5]}, "
                             f"unexpected {sorted(observed - expected)[:5]}")
    ET.ElementTree(root).write(output, encoding="utf-8", xml_declaration=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--expect", metavar="LISTING")
    parser.add_argument("output")
    parser.add_argument("inputs", nargs="+")
    args = parser.parse_args()
    if args.output.endswith(".xml"):
        report(args.output, args.inputs, args.expect)
    else:
        if args.expect:
            parser.error("--expect requires XML output")
        names = [key for _, _, key in cases(args.inputs, listing=True)]
        if not names:
            raise ValueError("No tests")
        Path(args.output).write_text("\n".join(names) + "\n")
