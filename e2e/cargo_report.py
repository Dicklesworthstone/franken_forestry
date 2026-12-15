"""Translate Cargo's combined stderr and nightly libtest JSON stream to JUnit.

    python3 -I e2e/cargo_report.py run.xml main.log ingest.log
    python3 -I e2e/cargo_report.py selected.txt main-list.log ingest-list.log

Capture stdout and stderr together, with CARGO_TERM_COLOR=never. Use
"-- -Z unstable-options --format json --report-time" or "-- --list".
Keep independent exit codes. A JUnit file can describe a failing run."""
import json
from pathlib import Path
import re
import sys
from xml.etree import ElementTree as ET


def stream(path, listing=False):
    target = None
    pending = None
    suites = 0
    for line in Path(path).read_text(errors="replace").splitlines():
        line = line.strip()
        if line.startswith("Running ") and " (" in line:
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
                yield target, {"name": line[:-6]}
        elif line.startswith("{") and '"type"' in line:
            entry = json.loads(line)
            event = entry.get("event")
            if entry.get("type") == "suite":
                if event == "started":
                    if pending is not None or not target:
                        raise ValueError(f"Unbound suite in {path}")
                    pending = entry["test_count"]
                elif event in {"ok", "failed"}:
                    if pending != 0:
                        raise ValueError(f"{target} missing {pending} results")
                    suites += 1
                    pending = None
                else:
                    raise ValueError(f"Unknown suite result in {path}: {entry}")
            if entry.get("type") == "test" and event in {"ok", "failed", "ignored"}:
                if not pending:
                    raise ValueError(f"Unexpected result in {path}: {entry['name']}")
                pending -= 1
                yield target, entry
    if pending is not None or (not listing and not suites):
        raise ValueError(f"Incomplete suite in {path}")


def report(output, paths):
    root = ET.Element("testsuites")
    for path in paths:
        suite = None
        for binary, row in stream(path):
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
    ET.ElementTree(root).write(output, encoding="utf-8", xml_declaration=True)


if __name__ == "__main__":
    output, *inputs = sys.argv[1:]
    if output.endswith(".xml"):
        report(output, inputs)
    else:
        names = [f"{target}::{row['name']}: test" for path in inputs
                 for target, row in stream(path, listing=True)]
        if not names:
            raise ValueError("No tests")
        Path(output).write_text("\n".join(names) + "\n")
