"""Verification pass and capture summary (FFOREST-REF-218 / 267, exit 8).

Re-reads every stored object and recomputes its SHA-256 against the receipt and against its own file name. Nothing
is parsed or decoded. Any mismatch is FFOREST-REF-218 DigestMismatch naming every affected path; a registered
object that is missing is FFOREST-REF-267 MissingRegisteredArtifact.
"""

import json
import os
import re
import stat

import store

_HEX64 = re.compile(r"^[0-9a-f]{64}$")


def _load(directory, stem):
    path = os.path.join(directory, f"{stem}.json")
    try:
        with open(path, "rb") as f:
            raw = f.read()
        value = json.loads(raw.decode("utf-8"))
        if isinstance(value, dict) and raw == store.p8(value):
            return value, path
        return "corrupt", path
    except FileNotFoundError:
        return None, path
    except (OSError, ValueError, UnicodeError, RecursionError):
        return "corrupt", path


def _digest(value):
    return isinstance(value, str) and _HEX64.fullmatch(value) is not None


def raw_receipt_error(receipt, source_id):
    if not isinstance(receipt, dict) or receipt.keys() != set(store.RECEIPT_KEYS):
        return "invalid MirrorReceipt field set or P-8 encoding"
    if receipt["source_id"] != source_id or receipt["tool"] != store.TOOL:
        return "source or capture tool differs"
    argv = receipt["argv"]
    if not isinstance(argv, list) or not argv or not all(isinstance(arg, str) for arg in argv):
        return "invalid request arguments"
    if receipt["members"] != [] or type(receipt["http_status"]) is not int or receipt["http_status"] != 200:
        return "expected a successful raw capture"
    if type(receipt["body_bytes"]) is not int or not 0 <= receipt["body_bytes"] < 2**64:
        return "invalid body_bytes"
    if not all(_digest(receipt[key]) for key in ("content_sha256", "terms_sha256", "headers_sha256")):
        return "invalid raw object digest"
    interval = receipt["retrieved"]
    if not isinstance(interval, dict) or interval.keys() != {"lo", "hi", "evidence"}:
        return "invalid retrieval interval"
    lo, hi = interval["lo"], interval["hi"]
    if (type(lo) is not int or type(hi) is not int or not -(2**63) <= lo <= hi < 2**63
            or interval["evidence"] != {"source": "Mirror", "receipt": None}):
        return "invalid mirror retrieval bounds or evidence"

    return None


def _receipt_error(receipt, row, status):
    error = raw_receipt_error(receipt, row.source_id)
    if error:
        return error
    if receipt["argv"][-1] != store.redact_argv([row.url])[0]:
        return "recorded request does not match the manifest URL"
    observed = receipt["terms_sha256"]
    if status["status"] == "captured":
        if observed != row.terms_sha256:
            return "captured terms differ from the manifest pin"
    else:
        expected = {"kind": "TermsChange", "pinned_terms_sha256": row.terms_sha256,
                    "observed_terms_sha256": observed, "snapshot": f"custody/week1/raw/{observed}"}
        if observed == row.terms_sha256 or not status["custody"] or status.get("events") != [expected]:
            return "pending receipt does not match its terms-change record"
    if "receipt_sha256" in status and status["receipt_sha256"] != store.sha256_bytes(store.p8(receipt)):
        return "receipt digest differs from the one recorded for this release"
    return None


def unreceipted_history(status):
    """Older pending records name only the body held on the most recent terms outage."""
    if "unreceipted_history" in status:
        return status["unreceipted_history"]
    return [status["unreceipted_content_sha256"]] if "unreceipted_content_sha256" in status else []


def _status_error(status, row):
    if not isinstance(status, dict) or (status.get("source_id"), status.get("release")) != row.key:
        return "status does not identify the requested source and release"
    if type(status.get("custody")) is not bool or (status.get("tier") not in ("T1", "T2") and not status["custody"]):
        return "invalid custody declaration"
    if "receipt" not in status or status["receipt"] not in (None, f"{row.stem}.json"):
        return "incorrect receipt reference"
    if status.get("status") == "pending":
        refusal = status.get("refusal")
        if not isinstance(refusal, dict) or refusal.get("code") != "FFOREST-REF-268":
            return "pending status lacks its fetch refusal"
    elif status.get("status") != "captured" or status.get("refusal") is not None:
        return "invalid capture status"
    held = unreceipted_history(status)
    if "unreceipted_history" in status:
        if (not isinstance(held, list) or not held or not all(map(_digest, held))
                or len(set(held)) != len(held) or "observations_sha256" not in status):
            return "invalid unreceipted custody history"
    if "unreceipted_content_sha256" in status:
        digest = status["unreceipted_content_sha256"]
        if not _digest(digest) or status["status"] != "pending" or status["receipt"] is not None or digest not in held:
            return "invalid unreceipted content reference"
    return None


def observation_error(observation, source_id):
    if not isinstance(observation, dict) or type(observation.get("custody")) is not bool:
        return "invalid observation record"
    receipt = observation.get("receipt")
    error = raw_receipt_error(receipt, source_id)
    if error:
        return error
    if store.sha256_bytes(store.p8(receipt)) != observation.get("receipt_sha256"):
        return "earlier receipt differs from its stored digest"
    return None


def vintage(receipt):
    return receipt["content_sha256"], receipt["terms_sha256"]


def history_digest(status):
    # Bind both lists to the release so even losing the entire custody list
    # fails verification. Preserve the old digest for receipt-only stores.
    history = status["observations"]
    if "unreceipted_history" in status:
        history = [status["source_id"], status["release"], history, status["unreceipted_history"]]
    return store.sha256_bytes(store.p8(history))


def history_versions(status):
    """Validate before both read-only verification and a replacement fetch."""
    retained = status.get("observations", [])
    if not isinstance(retained, list):
        return None, "invalid observation list"
    # Earlier status files have only per-receipt digests. New ones also
    # commit to order and membership, including across a pending fetch.
    if "observations_sha256" in status and (
            "observations" not in status or status["observations_sha256"] != history_digest(status)):
        return None, "observation history differs from its stored digest"
    versions = set()
    for item in retained:
        error = observation_error(item, status["source_id"])
        if error:
            return None, error
        key = vintage(item["receipt"])
        if key in versions:
            return None, "duplicate retained vintage"
        versions.add(key)
    return versions, None


def verify(st, rows):
    """Always read both status and receipt from disk for the final verdict."""
    return _check(st, rows, None, ())


def resume_problems(st, rows, prepared, prior_histories):
    """Check a proposed repair without publishing it or returning exportable counts."""
    problems, _ = _check(st, rows, prepared, prior_histories)
    return problems


def _check(st, rows, prepared, prior_histories):
    """Returns (problems, counts). A problem is {"code", "name", "path", "detail"}; paths are root-relative."""
    problems, seen = [], set()

    def add(code, name, path, detail):
        rel = os.path.relpath(path, st.root)
        if (code, rel) not in seen:
            seen.add((code, rel))
            problems.append({"code": f"FFOREST-REF-{code}", "name": name, "path": rel, "detail": detail})

    # Large state archives and shared terms need only one hash per stored path in this pass.
    observations = {}

    def check_object(digest, custody, size, what):
        path = st.object_path(digest, custody)
        if path not in observations:
            try:
                info = os.stat(path, follow_symlinks=False)
                if not stat.S_ISREG(info.st_mode):
                    add(218, "DigestMismatch", path, f"{what} is not a regular raw object")
                    return False
                observations[path] = store.sha256_file(path), info.st_size
            except FileNotFoundError:
                add(267, "MissingRegisteredArtifact", path, f"{what} is missing")
                return False
            except OSError as err:
                add(218, "DigestMismatch", path, f"{what} is unreadable: {err.strerror}")
                return False
        actual, actual_size = observations[path]
        if actual != digest:
            add(218, "DigestMismatch", path, f"{what}: expected {digest}, recomputed {actual}")
            return False
        if size is not None and actual_size != size:
            add(218, "DigestMismatch", path, f"{what}: size {actual_size} != body_bytes {size}")
            return False
        return True

    def check_receipt_objects(receipt, custody, owner):
        return all([
            check_object(receipt["content_sha256"], custody, receipt["body_bytes"], f"content of {owner}"),
            check_object(receipt["terms_sha256"], custody, None, f"terms of {owner}"),
            check_object(receipt["headers_sha256"], True, None, f"headers of {owner}"),
        ])

    def check_history(owner, retained, held):
        ok = True
        for digest in held:
            if not check_object(digest, True, None, f"unreceipted content of {owner}"):
                ok = False
        for item in retained:
            if not check_receipt_objects(item["receipt"], item["custody"], owner):
                ok = False
        return ok

    # Unstarted rows in a full refresh can have history under an older pin.
    # Check their retained objects without counting them as fresh captures.
    for row, (retained, held) in prior_histories:
        check_history(f"{row.source_id}/{row.release}", retained, held)

    captured = 0
    current_content = set()
    revised = []
    pending = []
    for row in rows:
        owner = f"{row.source_id}/{row.release}"
        # Only the exclusive resume preflight supplies an unpublished pair.
        # Exports and final verification always reopen both files from disk.
        staged = prepared is not None and row.stem == prepared["stem"]
        status, spath = _load(st.status, row.stem)
        if staged:
            status = prepared["status"]
        if status is None:
            add(267, "MissingRegisteredArtifact", spath, f"no status record for {owner}")
            continue
        error = _status_error(status, row)
        if error:
            add(218, "DigestMismatch", spath, f"{owner}: {error}")
            continue
        versions, error = history_versions(status)
        if error:
            add(218, "DigestMismatch", spath, f"{owner}: {error}")
            continue
        retained = status.get("observations", [])
        if not check_history(owner, retained, unreceipted_history(status)):
            continue
        if status["receipt"] is not None or status["status"] == "captured":
            receipt, rpath = _load(st.receipts, row.stem)
            if staged:
                receipt = prepared["receipt"]
            if receipt is None or status["receipt"] is None:
                add(267, "MissingRegisteredArtifact", rpath, f"missing registered receipt for {owner}")
                continue
            error = _receipt_error(receipt, row, status)
            if error:
                add(218, "DigestMismatch", rpath, f"{owner}: {error}")
                continue
            if "observations" in status and vintage(receipt) not in versions:
                add(218, "DigestMismatch", spath, f"{owner}: current vintage missing from observation history")
                continue
            if not check_receipt_objects(receipt, status["custody"], owner):
                continue
        if len(retained) > 1:
            revised.append({"source_id": row.source_id, "release": row.release, "distinct_vintages": len(retained),
                            "first_receipt_sha256": retained[0]["receipt_sha256"]})
        if status["status"] == "captured":
            captured += 1
            current_content.add(receipt["content_sha256"])
        else:
            pending.append(status)

    for custody, directory in st.raw.items():
        try:
            names = sorted(os.listdir(directory))
        except FileNotFoundError:
            continue
        except OSError as err:
            add(218, "DigestMismatch", directory, f"unable to enumerate raw objects: {err.strerror}")
            continue
        for name in names:
            path = os.path.join(directory, name)
            if _digest(name):
                check_object(name, custody, None, "stored object")
            elif ".part." in name:
                add(218, "DigestMismatch", path, "partial object left behind by an interrupted write")

    counts = {
        "manifest_len": len(rows), "captured": captured, "pending": len(pending),
        "identity": captured + len(pending) == len(rows), "pending_statuses": pending, "revised_rows": revised,
        "content_sha256": sorted(current_content) if not problems and captured == len(rows) else None,
    }
    return problems, counts
