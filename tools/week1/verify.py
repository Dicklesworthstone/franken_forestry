"""Verification pass and capture summary (FFOREST-REF-218 / 267, exit 8).

Re-reads every stored object and recomputes its SHA-256 against the receipt and against its own file name. Nothing
is parsed or decoded. Any mismatch is FFOREST-REF-218 DigestMismatch naming every affected path; a registered
object that is missing is FFOREST-REF-267 MissingRegisteredArtifact.
"""

import json
import os
import re

import store

_HEX64 = re.compile(r"^[0-9a-f]{64}$")


def _load(directory, stem):
    path = os.path.join(directory, f"{stem}.json")
    try:
        with open(path, "rb") as f:
            return json.loads(f.read().decode("utf-8")), path
    except FileNotFoundError:
        return None, path
    except (ValueError, UnicodeDecodeError):
        return "corrupt", path


def verify(st, rows):
    """Returns (problems, counts). A problem is {"code", "name", "path", "detail"}; paths are root-relative."""
    problems, seen = [], set()

    def add(code, name, path, detail):
        rel = os.path.relpath(path, st.root)
        if (code, rel) not in seen:
            seen.add((code, rel))
            problems.append({"code": f"FFOREST-REF-{code}", "name": name, "path": rel, "detail": detail})

    def check_object(digest, custody, size, what, owner):
        path = st.object_path(digest, custody)
        if not os.path.exists(path):
            add(267, "MissingRegisteredArtifact", path, f"{what} of {owner} is not on disk")
            return
        actual = store.sha256_file(path)
        if actual != digest:
            add(218, "DigestMismatch", path, f"{what} of {owner}: recorded {digest}, recomputed {actual}")
        elif size is not None and os.path.getsize(path) != size:
            add(218, "DigestMismatch", path, f"{what} of {owner}: size {os.path.getsize(path)} != body_bytes {size}")

    captured = pending = 0
    for row in rows:
        owner = f"{row.source_id}/{row.release}"
        status, spath = _load(st.status, row.stem)
        if status is None or status == "corrupt":
            add(267, "MissingRegisteredArtifact", spath, f"no readable status record for {owner}")
            continue
        has_receipt = status.get("receipt") is not None
        receipt_ok = True
        if has_receipt:
            receipt, rpath = _load(st.receipts, row.stem)
            if receipt is None or receipt == "corrupt" or sorted(receipt) != sorted(store.RECEIPT_KEYS):
                add(267 if receipt is None else 218, "MissingRegisteredArtifact" if receipt is None else "DigestMismatch",
                    rpath, f"receipt of {owner} is missing or not a ten-key MirrorReceipt")
                receipt_ok = False
            else:
                custody = bool(status.get("custody"))
                check_object(receipt["content_sha256"], custody, receipt["body_bytes"], "content", owner)
                check_object(receipt["terms_sha256"], custody, None, "terms bytes", owner)
                check_object(receipt["headers_sha256"], True, None, "raw headers", owner)
        if status.get("status") == "captured":
            if has_receipt and receipt_ok:
                captured += 1
            else:
                add(267, "MissingRegisteredArtifact", os.path.join(st.receipts, f"{row.stem}.json"),
                    f"{owner} is recorded captured but its receipt is not usable")
        elif status.get("status") == "pending":
            pending += 1
        else:
            add(218, "DigestMismatch", spath, f"status of {owner} is neither captured nor pending")

    for custody, directory in ((False, st.raw[False]), (True, st.raw[True])):
        if not os.path.isdir(directory):
            continue
        for name in sorted(os.listdir(directory)):
            path = os.path.join(directory, name)
            if not _HEX64.match(name):
                if ".part." in name:
                    add(218, "DigestMismatch", path, "partial object left behind by an interrupted write")
                continue
            actual = store.sha256_file(path)
            if actual != name:
                add(218, "DigestMismatch", path, f"object named {name} hashes to {actual}")

    counts = {
        "manifest_len": len(rows),
        "captured": captured,
        "pending": pending,
        "identity": captured + pending == len(rows),
    }
    return problems, counts
