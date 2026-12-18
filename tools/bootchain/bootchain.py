#!/usr/bin/env python3
"""Owner-run M0 week-2 bootstrap forecast registrar (BD-116, FMT-BOOTCHAIN-1).

Pure Python 3 standard library outside every Cargo graph; run with `python3 -I`
(B3D-WP-03-08, -09, -10, -11, -52, B3D-WP-03F-15, B3D-WP-08-20).

Never hand-rolls Ed25519: checks digests, chain links, canonical P-8 bytes,
info_set files, same-transaction baselines, status_p contracts, and the
BD-068 GitReceiveToken binary manifest binding (`u16le(1) || manifest(32B) || ...`).
Full Ed25519 signature verification runs at import inside BD-289 (`fforest-ledger`).
"""

from __future__ import annotations

import argparse
import fcntl
from fractions import Fraction
import hashlib
import json
import math
import os
from pathlib import Path
from random import Random
import re
import stat
import struct
import subprocess
import sys
import tempfile
import unicodedata
from typing import Any

# Isolated mode (`python3 -I`) omits the script directory from sys.path.
_HERE = str(Path(__file__).resolve().parent)
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)

from blake3_ref import derive_key, derive_key_hex, verify_vectors
from fpivot import (
    balance_by_quarter,
    compute_out_of_span_rate,
    compute_rho_hat,
    compute_rho_upper,
    f_lower_quantile,
    load_archive_stream_csv,
    parse_ids_csv,
    run_lane_drill,
)
from p8 import (
    P8_GOLDEN_SHA256,
    QuotedInt,
    RefusalError,
    _reject_duplicate_keys,
    decode_input,
    decode_strict,
    encode_bytes,
    encode_str,
    format_ratio,
    parse_ratio,
    ref218,
    ref239,
)

CTX_LINE = "FMT-BOOTCHAIN-1/line"
CTX_INFO = "FMT-BOOTCHAIN-1/info"
CTX_RECEIPT = "FMT-BOOTCHAIN-1/receipt"
CTX_QUESTION = "FMT-FCST-2/question"
ZERO_DIGEST = "0" * 64
GIT_RECEIVE_TOKEN_VERSION = 1

_HEX64_RE = re.compile(r"^[0-9a-f]{64}$")
_HEX_EVEN_RE = re.compile(r"^(?:[0-9a-f]{2})*$")
_COMMIT_HEX_RE = re.compile(r"^(?:[0-9a-f]{40}|[0-9a-f]{64})$")

AUCTION_STATUSES = ("AwardPriced", "AwardUnpriced", "NoAward", "Withdrawn")
RECORD_KEYS_SANS_WORLD = (
    "author",
    "baselines",
    "dist",
    "estimand",
    "info_set",
    "lane",
    "question",
    "resolver",
    "rule",
    "scoring",
    "segment",
    "status_p",
    "support",
    "vintage",
    "window",
)


def line_digest_hex(raw_without_lf: bytes) -> str:
    """BLAKE3 derive_key('FMT-BOOTCHAIN-1/line') over raw line bytes without trailing LF."""
    verify_vectors()
    if raw_without_lf.endswith(b"\n"):
        raise ref218("bootchain.line.trailing_lf", "line_digest takes bytes without trailing LF")
    return derive_key_hex(CTX_LINE, raw_without_lf)


def question_id_hex(source: str, series: str, start_us: int, end_us: int) -> str:
    """BLAKE3 derive_key('FMT-FCST-2/question') over P-8 question object."""
    verify_vectors()
    q_bytes = encode_bytes(
        {
            "series": series,
            "source": source,
            "target": {"end": end_us, "start": start_us},
        }
    )
    return derive_key_hex(CTX_QUESTION, q_bytes)


def read_bd115_receipts(path: Path) -> set[str]:
    """Load the Week-1 content array. Never interpret object keys as receipts."""
    try:
        values = decode_strict(path.read_bytes().strip())
    except OSError as exc:
        raise ref218("bootchain.bd115.unreadable", f"{path}: {exc.strerror}") from exc
    if not isinstance(values, list) or not all(
        isinstance(h, str) and _HEX64_RE.fullmatch(h) for h in values
    ):
        raise ref218("bootchain.bd115.contents", "expected an array of lowercase SHA-256 content digests")
    return set(values)


def _batch_file(directory: Path, batch: int) -> Path:
    """One operator-supplied capture per validated u64 batch, outside the witness commit."""
    path = directory / f"{batch}.json"
    if (directory.exists() and not directory.is_dir()) or path.is_symlink() or (path.exists() and not path.is_file()):
        raise ref218("bootchain.bd115.path", f"expected regular capture file {path}")
    return path


def encode_info_set(sha256_list: list[str], allowed_bd115: set[str] | None = None) -> tuple[str, bytes]:
    """Encode sorted unique lowercase-hex BD-115 content_sha256 values and return (hex, bytes)."""
    verify_vectors()
    for h in sha256_list:
        if not isinstance(h, str) or not _HEX64_RE.fullmatch(h):
            raise ref218("bootchain.info_set.bad_hex", f"invalid sha256 {h!r}")
        if allowed_bd115 is not None and h not in allowed_bd115:
            raise ref218("bootchain.info_set.not_bd115", f"digest {h} not in BD-115 receipts")
    sorted_unique = sorted(set(sha256_list))
    if len(sorted_unique) != len(sha256_list):
        raise ref218("bootchain.info_set.duplicate", "duplicate sha256 in info_set")
    raw = encode_bytes(sorted_unique)
    return derive_key_hex(CTX_INFO, raw), raw


def receipt_info_sets_hex(info_set_digests: list[str]) -> str:
    """BLAKE3 derive_key('FMT-BOOTCHAIN-1/info') over P-8 sorted unique info_set digests."""
    verify_vectors()
    sorted_unique = sorted(set(info_set_digests))
    for h in sorted_unique:
        if not _HEX64_RE.fullmatch(h):
            raise ref218("bootchain.receipt.bad_info_set", f"invalid digest {h!r}")
    return derive_key_hex(CTX_INFO, encode_bytes(sorted_unique))


def receipt_manifest_hex(head_seq: int, head_hex: str, info_sets_hex: str) -> str:
    """BLAKE3 derive_key('FMT-BOOTCHAIN-1/receipt') over P-8 [head_seq, head, info_sets]."""
    verify_vectors()
    if not _HEX64_RE.fullmatch(head_hex) or not _HEX64_RE.fullmatch(info_sets_hex):
        raise ref218("bootchain.receipt.bad_digest", "head and info_sets must be 64-hex")
    payload = encode_bytes([head_seq, head_hex, info_sets_hex])
    return derive_key_hex(CTX_RECEIPT, payload)


def encode_git_receive_token(
    manifest_hex: str,
    commit_id: str,
    refname: str,
    received_us: int,
    key_id_hex: str,
    signature_bytes: bytes,
) -> bytes:
    """Encode BD-068 GitReceiveToken binary format (crates/fforest-ledger/src/witness.rs:188).

    Layout: u16le(1) || manifest(32B) || u32le+commit_id || u32le+refname ||
            i64le(received_us) || key_id(32B) || signature(64B).
    Never performs Ed25519 signing; caller passes signature bytes returned by remote hook
    (or synthetic fixture bytes for offline golden/manifest-binding tests).
    """
    if not _HEX64_RE.fullmatch(manifest_hex) or not _HEX64_RE.fullmatch(key_id_hex):
        raise ref218("bootchain.token.hex", "manifest and key_id must be 64-hex")
    if not _COMMIT_HEX_RE.fullmatch(commit_id):
        raise ref218("bootchain.token.commit_id", "commit_id must be 40- or 64-char lower hex")
    if not refname:
        raise ref218("bootchain.token.refname", "refname must be non-empty")
    if len(signature_bytes) != 64:
        raise ref218("bootchain.token.sig_len", "signature must be exactly 64 bytes")
    cid_b = commit_id.encode("utf-8")
    ref_b = refname.encode("utf-8")
    return (
        struct.pack("<H", GIT_RECEIVE_TOKEN_VERSION)
        + bytes.fromhex(manifest_hex)
        + struct.pack("<I", len(cid_b))
        + cid_b
        + struct.pack("<I", len(ref_b))
        + ref_b
        + struct.pack("<q", received_us)
        + bytes.fromhex(key_id_hex)
        + signature_bytes
    )


def _token_text(raw: bytes, field: str) -> str:
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ref218(f"bootchain.token.{field}", "invalid UTF-8 in GitReceive token") from exc


def decode_git_receive_token(token_bytes: bytes) -> dict[str, Any]:
    """Decode BD-068 GitReceiveToken binary format and expose its manifest field for 218 check."""
    min_len = 2 + 32 + 4 + 4 + 8 + 32 + 64
    if len(token_bytes) < min_len:
        raise ref218("bootchain.token.short", "GitReceiveToken too short")
    off = 0
    (ver,) = struct.unpack_from("<H", token_bytes, off)
    off += 2
    if ver != GIT_RECEIVE_TOKEN_VERSION:
        raise ref218("bootchain.token.version", f"unsupported GitReceiveToken version {ver}")
    manifest_hex = token_bytes[off : off + 32].hex()
    off += 32
    (cid_len,) = struct.unpack_from("<I", token_bytes, off)
    off += 4
    if off + cid_len + 4 > len(token_bytes) - (8 + 32 + 64):
        raise ref218("bootchain.token.commit_bounds", "truncated commit_id")
    commit_id = _token_text(token_bytes[off : off + cid_len], "commit_id")
    off += cid_len
    if not _COMMIT_HEX_RE.fullmatch(commit_id):
        raise ref218("bootchain.token.commit_hex", f"bad commit_id {commit_id!r}")
    (ref_len,) = struct.unpack_from("<I", token_bytes, off)
    off += 4
    if off + ref_len + 8 + 32 + 64 != len(token_bytes):
        raise ref218("bootchain.token.length", "GitReceiveToken trailing/missing bytes")
    refname = _token_text(token_bytes[off : off + ref_len], "refname")
    off += ref_len
    if not refname:
        raise ref218("bootchain.token.refname", "empty refname")
    (received_us,) = struct.unpack_from("<q", token_bytes, off)
    off += 8
    key_id_hex = token_bytes[off : off + 32].hex()
    off += 32
    signature_hex = token_bytes[off : off + 64].hex()
    return {
        "commit_id": commit_id,
        "key_id": key_id_hex,
        "manifest": manifest_hex,
        "received_us": received_us,
        "refname": refname,
        "signature": signature_hex,
        "version": ver,
    }


def _check_witness_time(at: Any, received_us: int, where: str) -> None:
    """BD-068 GitReceive is a point witness. Bounds outside the token cannot establish eligibility."""
    if (not isinstance(at, dict) or set(at) != {"evidence", "hi", "lo"}
            or any(type(at[k]) is not int or at[k] != received_us for k in ("lo", "hi"))):
        raise ref218(where, "both receipt bounds must equal the GitReceive token time")
    ev = at["evidence"]
    if (not isinstance(ev, dict) or set(ev) != {"source", "receipt"} or ev["source"] != "Witness"
            or (ev["receipt"] is not None and
                (not isinstance(ev["receipt"], str) or not _HEX64_RE.fullmatch(ev["receipt"])))):
        raise ref218(where, "invalid GitReceive witness evidence")


def _is_time(value: Any) -> bool:
    return type(value) is int and -(1 << 63) <= value < (1 << 63)


def validate_record_sans_world(
    rec: dict[str, Any],
    ids_table: dict[str, dict[str, str]] | None = None,
) -> None:
    """Validate §10.6 FMT-FCST-2 record sans `world`, including status_p (B3D-WP-08-20)."""
    if not isinstance(rec, dict):
        raise ref218("bootchain.record.type", "record must be a JSON object")
    if "world" in rec:
        raise ref218("bootchain.record.world_forbidden", "bootstrap record must omit `world`")
    if tuple(sorted(rec.keys())) != RECORD_KEYS_SANS_WORLD:
        raise ref218(
            "bootchain.record.keys",
            f"record keys mismatch: got {sorted(rec.keys())}",
        )
    if not isinstance(rec["question"], str) or not _HEX64_RE.fullmatch(rec["question"]):
        raise ref218("bootchain.record.question", "question must be 64-hex")
    if not isinstance(rec["info_set"], str) or not _HEX64_RE.fullmatch(rec["info_set"]):
        raise ref218("bootchain.record.info_set", "info_set must be 64-hex")
    if rec["rule"] not in ("Strict", "Availability"):
        raise ref218("bootchain.record.rule", f"invalid rule {rec['rule']!r}")
    window = rec["window"]
    if (not isinstance(window, dict) or set(window) != {"lo", "hi"}
            or not all(_is_time(t) for t in window.values()) or window["hi"] < window["lo"]):
        raise ref218("bootchain.record.window", "invalid registration window")
    if not isinstance(rec["baselines"], list):
        raise ref218("bootchain.record.baselines", "baselines must be an array")
    for b in rec["baselines"]:
        if not isinstance(b, str) or not _HEX64_RE.fullmatch(b):
            raise ref218("bootchain.record.baseline_hex", f"bad baseline digest {b!r}")

    # Validate segment.correction matches Rust CorrectionTag canonical schema
    # (`{"kind":"Raw"}` or `{"correction":"<64-hex>","kind":"Corrected"}`).
    seg = rec["segment"]
    if not isinstance(seg, dict):
        raise ref218("bootchain.record.segment", "segment must be a JSON object")
    corr = seg.get("correction")
    if not isinstance(corr, dict) or corr.get("kind") not in ("Raw", "Corrected"):
        raise ref218(
            "bootchain.record.segment_correction",
            "segment.correction must be {'kind':'Raw'} or {'correction':hex,'kind':'Corrected'}",
        )
    if corr["kind"] == "Raw" and set(corr.keys()) != {"kind"}:
        raise ref218("bootchain.record.segment_correction", "Raw CorrectionTag allows only `kind`")
    if corr["kind"] == "Corrected" and (
        set(corr.keys()) != {"correction", "kind"}
        or not isinstance(corr.get("correction"), str)
        or not _HEX64_RE.fullmatch(corr["correction"])
    ):
        raise ref218(
            "bootchain.record.segment_correction",
            "Corrected CorrectionTag requires 64-hex `correction`",
        )

    # Distribution must be a Representation object (never a bare number).
    dist = rec["dist"]
    if not isinstance(dist, dict) or len(dist) != 1:
        raise ref239("bootchain.record.dist_bare", "bare number is never a predictive distribution")
    if "Projected" in dist:
        raise ref239("bootchain.record.dist_projected", "Projected is not a predictive law")

    # Validate status_p contract (B3D-WP-08-20).
    scoring = rec["scoring"]
    status_p = rec["status_p"]
    if isinstance(scoring, dict) and "AuctionOutcome" in scoring:
        ao = scoring["AuctionOutcome"]
        if not isinstance(ao, dict):
            raise ref239("bootchain.record.auction", "expected an auction scoring rule")
        statuses = ao.get("statuses")
        if not isinstance(statuses, list) or not statuses:
            raise ref239("bootchain.record.statuses", "AuctionOutcome requires non-empty statuses")
        parse_ratio(ao.get("w"), "bootchain.record.auction_w")
        if not isinstance(status_p, list):
            raise ref239("bootchain.record.status_p_missing", "AuctionOutcome requires status_p")
        if len(status_p) != len(statuses):
            raise ref239(
                "bootchain.record.status_p_len",
                f"status_p length {len(status_p)} != StatusSet length {len(statuses)}",
            )
        total = Fraction(0, 1)
        for idx, (entry, expected_status) in enumerate(zip(status_p, statuses)):
            if not isinstance(entry, list) or len(entry) != 2:
                raise ref239("bootchain.record.status_p_pair", f"status_p[{idx}] must be [status, ratio]")
            st, ratio_str = entry
            if st != expected_status:
                raise ref239(
                    "bootchain.record.status_p_order",
                    f"status_p[{idx}] status {st!r} != declared {expected_status!r}",
                )
            p = parse_ratio(ratio_str, f"bootchain.record.status_p[{idx}]")
            if p < 0 or p > 1:
                raise ref239("bootchain.record.status_p_range", f"status_p[{idx}] out of [0,1]")
            total += p
        if total != Fraction(1, 1):
            raise ref239("bootchain.record.status_p_sum", f"status_p must sum to 1, got {total}")
        if "Closed" not in dist:
            raise ref239("bootchain.record.auction_dist", "AuctionOutcome requires Closed dist")
    else:
        if status_p is not None:
            raise ref239("bootchain.record.status_p_unexpected", "status_p must be null off-auction")
        if isinstance(scoring, dict) and "Interval" in scoring:
            if not isinstance(scoring["Interval"], dict):
                raise ref239("bootchain.record.interval", "expected an interval scoring rule")
            parse_ratio(scoring["Interval"].get("level"), "bootchain.record.interval_level")

    # Optional frozen ids.csv membership check (B3D-WP-03-52, -11).
    if ids_table is not None:
        identity = (rec["resolver"], rec["lane"], seg.get("region"))
        if seg.get("lane") != rec["lane"] or not any(
            identity == (r["resolver_id"], r["lane_id"], r["region_id"]) for r in ids_table.values()
        ):
            raise ref218("bootchain.ids.stream", "resolver, lane and region must match one frozen row")


def is_baseline_author(author: Any) -> bool:
    """Recognize the same two comparator principals as fforest-verify."""
    if not isinstance(author, dict) or not ({"Baseline", "Reference"} & author.keys()):
        return False
    tag = "Baseline" if "Baseline" in author else "Reference"
    keys = {"id"} if tag == "Baseline" else {"institution", "series"}
    fields = author[tag]
    if (len(author) != 1 or not isinstance(fields, dict) or fields.keys() != keys
            or not all(map(_identifier, fields.values()))):
        raise ref218("bootchain.record.author", f"invalid {tag} principal")
    return True


# Only comparators enter this index, never candidates or later records.
_Baselines = dict[str, tuple[int, dict[str, Any]]]


def _check_baselines(rec: dict[str, Any], earlier: _Baselines, where: str) -> bool:
    if is_baseline_author(rec["author"]):
        if rec["baselines"]:
            raise ref218(f"{where}.self_ref", "a baseline cannot cite other baselines")
        return True
    if not rec["baselines"]:
        raise ref218(f"{where}.no_baseline", "forecast lacks same-batch baseline (INV-FCST-4)")
    for digest in rec["baselines"]:
        if digest not in earlier:
            raise ref218(f"{where}.baseline_batch", f"{digest} is not an earlier baseline in this batch")
        if earlier[digest][1]["info_set"] != rec["info_set"]:
            raise ref218(f"{where}.baseline_info", "baseline info_set mismatch")
    return False


def _check_info_set(info_dir: Path, digest: str, allowed: set[str] | None, where: str) -> None:
    path = info_dir / f"{digest}.json"
    if not path.is_file():
        raise ref218(f"{where}.info_missing", f"missing {path.name}")
    raw = path.read_bytes()
    values = decode_strict(raw)
    if not isinstance(values, list):
        raise ref218(f"{where}.info_type", "info set must be array")
    if encode_info_set(values, allowed_bd115=allowed) != (digest, raw):
        raise ref218(f"{where}.info_digest", "info_set rehash mismatch")


def _existing_lines(raw: bytes) -> list[tuple[bytes, dict[str, Any], str]]:
    if not raw:
        return []
    if not raw.endswith(b"\n"):
        raise ref218("bootchain.chain.no_trailing_lf", "chain NDJSON must end with LF")
    out: list[tuple[bytes, dict[str, Any], str]] = []
    for ln in raw[:-1].split(b"\n"):
        obj = decode_strict(ln)
        out.append((ln, obj, line_digest_hex(ln)))
    return out


def _chain_file(path: Path) -> os.stat_result | None:
    """Replacing one name must never fork an aliased forecast history."""
    try:
        current = path.lstat()
    except FileNotFoundError:
        return None
    if not stat.S_ISREG(current.st_mode) or current.st_nlink != 1:
        raise ref218("bootchain.append.path", "expected a regular chain file with a single link")
    return current


def _append_if_current(path: Path, expected: bytes, lines: list[bytes],
                       info_files: dict[Path, bytes] | None = None) -> None:
    """Serialize the final comparison and append, without holding a lock across Git or the hook."""
    _chain_file(path)
    with path.open("r+b" if expected else "a+b") as fh:
        fcntl.flock(fh, fcntl.LOCK_EX)

        def check_predecessor() -> os.stat_result:
            # A writer waiting on the old inode must lose after another writer
            # publishes a successor, even if its open descriptor still matches.
            fh.seek(0)
            current = _chain_file(path)
            if (current is None or not os.path.samestat(os.fstat(fh.fileno()), current)
                    or fh.read() != expected):
                raise ref218("bootchain.append.changed", "chain changed before append")
            return current

        predecessor = check_predecessor()
        for target, raw in (info_files or {}).items():
            target.parent.mkdir(parents=True, exist_ok=True)
            # An interrupted write must never leave a partial file at a write-once
            # name. Link within this directory so an existing file still wins.
            with tempfile.NamedTemporaryFile(dir=target.parent) as info:
                info.write(raw)
                info.flush()
                os.fsync(info.fileno())
                try:
                    os.link(info.name, target)
                except FileExistsError as exc:
                    raise ref218("bootchain.append.changed", f"{target.name} appeared before append") from exc
        # A failed write directly to the chain can strand a partial final
        # line. Keep the previous prefix readable until all new bytes sync.
        with tempfile.TemporaryDirectory(dir=path.parent, prefix=".bootchain-") as work:
            successor = Path(work) / "chain"
            with successor.open("xb") as staged:
                staged.write(expected)
                for line in lines:
                    staged.write(line + b"\n")
                staged.flush()
                os.fchmod(staged.fileno(), stat.S_IMODE(predecessor.st_mode) & 0o777)
                os.fsync(staged.fileno())
            check_predecessor()
            os.replace(successor, path)


def append_batch(
    chain_path: Path,
    info_dir: Path,
    batch_num: int,
    records: list[dict[str, Any]],
    info_sets_map: dict[str, list[str]],
    allowed_bd115: set[str] | None = None,
    ids_table: dict[str, dict[str, str]] | None = None,
    *,
    baseline_rows: list[list[int]] | None = None,
    expected_head: str | None = None,
    batch_receipts: Path | None = None,
) -> list[str]:
    """Append one atomic registration batch enforcing INV-FCST-4 same-tx baselines."""
    verify_vectors()
    if type(batch_num) is not int or not 0 <= batch_num < 2**64 or not records:
        raise ref218("bootchain.append.batch", "expected a u64 batch number and at least one record")
    before = chain_path.read_bytes() if _chain_file(chain_path) else b""
    existing = _existing_lines(before)
    if existing:
        # A publisher may have revised a release. Check old information files
        # against their committed digests, new inputs against today's capture.
        _verify_lines(existing, info_dir, ids_table=ids_table, batch_receipts=batch_receipts)
    previous = [i for i, (_, obj, _) in enumerate(existing)
                if obj["body"].get("Forecast", {}).get("batch") == batch_num]
    seq = previous[0] if previous else len(existing)
    prev = existing[seq - 1][2] if seq else ZERO_DIGEST
    if expected_head is not None and prev != expected_head:
        raise ref218("bootchain.append.head_pin", "batch predecessor differs from pinned head")

    # Prepare info/<hex>.json files and verify digests before touching the chain.
    info_payloads: dict[Path, bytes] = {}
    if batch_receipts is not None:
        if allowed_bd115 is None:
            raise ref218("bootchain.bd115.missing", "registration needs the current capture")
        capture = _batch_file(batch_receipts, batch_num)
        if capture.resolve().is_relative_to(chain_path.resolve()):
            raise ref218("bootchain.bd115.path", "keep batch captures separate from the chain file")
        if capture.exists():
            # Even an identical forecast cannot replace its original input population.
            if read_bd115_receipts(capture) != allowed_bd115:
                raise ref218("bootchain.bd115.conflict", f"capture differs for batch {batch_num}")
        elif previous:
            raise ref218("bootchain.bd115.missing", f"missing capture for batch {batch_num}")
        else:
            info_payloads[capture] = encode_bytes(sorted(allowed_bd115)) + b"\n"
    for expected_hex, shas in info_sets_map.items():
        computed, raw = encode_info_set(shas, allowed_bd115=allowed_bd115)
        if computed != expected_hex:
            raise ref218("bootchain.info_set.mismatch", f"{computed} != {expected_hex}")
        path = info_dir / f"{computed}.json"
        if path.exists():
            if not path.is_file() or path.read_bytes() != raw:
                raise ref218("bootchain.info_set.mismatch", f"existing bytes differ for {computed}")
        else:
            info_payloads[path] = raw

    checked_info = set(info_sets_map)
    batch_baselines: _Baselines = {}
    new_lines: list[bytes] = []
    new_digests: list[str] = []

    for i, rec in enumerate(records):
        if baseline_rows is not None:
            # The line identities depend on the chain tip, sequence and batch.
            rec = dict(rec, baselines=[new_digests[j] for j in baseline_rows[i]])
        validate_record_sans_world(rec, ids_table=ids_table)
        iset = rec["info_set"]
        if iset not in checked_info:
            _check_info_set(info_dir, iset, allowed_bd115, "bootchain.info_set")
            checked_info.add(iset)
        comparator = _check_baselines(rec, batch_baselines, f"bootchain.line_{seq}")
        rec_bytes = encode_bytes(rec)
        line_obj = {
            "body": {"Forecast": {"batch": batch_num, "record": rec_bytes.hex()}},
            "prev": prev,
            "seq": seq,
        }
        line_bytes = encode_bytes(line_obj)
        dig = line_digest_hex(line_bytes)
        if comparator:
            batch_baselines[dig] = (seq, rec)
        new_lines.append(line_bytes)
        new_digests.append(dig)
        prev = dig
        seq += 1

    if previous:
        if new_lines != [existing[i][0] for i in previous]:
            raise ref218("bootchain.append.conflict", f"batch {batch_num} already has different records")
        return new_digests
    chain_path.parent.mkdir(parents=True, exist_ok=True)
    _append_if_current(chain_path, before, new_lines, info_payloads)
    return new_digests


def _fields(obj: Any, keys: str, where: str) -> None:
    if not isinstance(obj, dict) or obj.keys() != set(keys.split()):
        raise ref218(where, f"expected exactly {keys}")


def _identifier(value: Any) -> bool:
    return (isinstance(value, str) and bool(value) and value == value.strip()
            and not any(unicodedata.category(c) == "Cc" for c in value))


def _candidate(author: Any, where: str) -> None:
    if not isinstance(author, dict) or len(author) != 1:
        raise ref218(where, "expected one forecast author")
    tag, fields = next(iter(author.items()))
    keys = {"Human": "person role", "Agent": "program model version session", "Model": "id version"}
    if tag not in keys:
        raise ref218(where, "expected a Human, Agent or Model")
    _fields(fields, keys[tag], where)
    if tag == "Model":
        _fields(fields["version"], "major minor patch", where)
        if any(type(v) is not int or not 0 <= v < 2**16 for v in fields["version"].values()):
            raise ref218(where, "invalid model version")
        fields = {"id": fields["id"]}
    if not all(map(_identifier, fields.values())):
        raise ref218(where, "empty or invalid author identifier")


def _number(x: Any) -> bool:
    return type(x) is float and math.isfinite(x) or type(x) is int and abs(x) <= 2**53


def _check_price_law(dist: Any, scoring: Any, where: str) -> None:
    """Week-2 closed laws accepted by the native predictive-law guard."""
    if not isinstance(dist, dict) or len(dist) != 1:
        raise ref239(where, "expected one closed price law")
    tag, params = next(iter(dist.items()))
    if "Brier" in scoring and tag != "Bernoulli":
        raise ref239(where, "Brier requires Bernoulli")
    if tag == "Dirac":
        _fields(params, "at basis", where)
        at, basis = params["at"], params["basis"]
        _fields(at, "mantissa scale unit", where)
        m = at["mantissa"]
        if not (isinstance(m, str) and re.fullmatch(r"0|-?[1-9][0-9]{0,38}", m)
                and -(2**127) <= int(m) < 2**127
                and type(at["scale"]) is int and 0 <= at["scale"] < 256
                and type(at["unit"]) is int and 0 <= at["unit"] < 2**32
                and isinstance(basis, str) and _HEX64_RE.fullmatch(basis) and basis != ZERO_DIGEST):
            raise ref239(where, "Dirac needs an exact quantity and a nonzero basis digest")
    elif tag == "Bernoulli":
        _fields(params, "p", where)
        if not 0 <= parse_ratio(params["p"], where) <= 1:
            raise ref239(where, "invalid Bernoulli probability")
    elif tag in ("Normal", "LogNormal", "Uniform"):
        names = {"Normal": "mu sd", "LogNormal": "mu sigma", "Uniform": "lo hi"}
        _fields(params, names[tag], where)
        lower, upper = (params[k] for k in names[tag].split())
        if not (_number(lower) and _number(upper) and upper > (lower if tag == "Uniform" else 0)):
            raise ref239(where, "expected a finite, nondegenerate price distribution")
    else:
        raise ref239(where, "unsupported Week-2 price law")


def _check_price_rule(rule: Any, where: str) -> None:
    if not isinstance(rule, dict) or len(rule) != 1:
        raise ref239(where, "expected one price scoring rule")
    tag, args = next(iter(rule.items()))
    if tag == "Interval":
        _fields(args, "level", where)
        if not 0 < parse_ratio(args["level"], where) < 1:
            raise ref239(where, "invalid interval level")
        return
    if tag == "AuctionOutcome":
        _fields(args, "norm span statuses w weights", where)
        statuses = args["statuses"]
        if (not isinstance(statuses, list) or not statuses
                or [s for s in AUCTION_STATUSES if s in statuses] != statuses
                or args["norm"] not in ("UpsetRate", "PublishedAppraisal")
                or parse_ratio(args["w"], where) < 0):
            raise ref239(where, "invalid auction scoring rule or status order")
    elif tag in ("Brier", "Crps"):
        _fields(args, "span weights", where)
    else:
        raise ref239(where, "unsupported Week-2 price scoring rule")
    span = args["span"]
    if span != "PerSlot":
        _fields(span, "Constant", where)
        if not _number(span["Constant"]) or span["Constant"] <= 0:
            raise ref239(where, "expected a positive loss span")
    if args["weights"] not in ("Equal", "Volume"):
        raise ref239(where, "unknown slot weights")


def register(chain: Path, info: Path, batch: Any, ids: dict[str, dict[str, str]],
             allowed: set[str], expected_head: str | None = None, *, batch_receipts: Path | None = None) -> dict[str, Any]:
    """Compile regional price questions and their comparators into one FMT-BOOTCHAIN-1 batch."""
    _fields(batch, "batch questions", "bootchain.register")
    if not isinstance(batch["questions"], list) or not batch["questions"]:
        raise ref218("bootchain.register", "expected at least one question")
    inputs = {}
    records = []
    baseline_rows = []
    questions = []
    for i, group in enumerate(batch["questions"]):
        where = f"bootchain.register.questions[{i}]"
        _fields(group, "stream_id source method window horizon_days rule scoring inputs records", where)
        stream = group["stream_id"]
        if not _identifier(stream) or stream not in ids:
            raise ref218(where, "unknown stream in ids.csv")
        row = ids[stream]
        if not all(map(_identifier, [*row.values(), group["source"], group["method"]])):
            raise ref218(where, "invalid market, source or method identifier")
        window, horizon = group["window"], group["horizon_days"]
        _fields(window, "lo hi", where)
        if (not all(map(_is_time, window.values())) or window["lo"] >= window["hi"]
                or type(horizon) is not int or not 0 <= horizon < 2**32):
            raise ref218(where, "invalid target window or horizon")
        question = question_id_hex(group["source"], row["series_id"], window["lo"], window["hi"])
        questions.append(question)
        if not isinstance(group["inputs"], list) or not group["inputs"]:
            raise ref218(where, "expected captured SHA-256 inputs")
        digest, _ = encode_info_set(group["inputs"], allowed)
        inputs[digest] = group["inputs"]
        _check_price_rule(group["scoring"], where)
        lane, region = row["lane_id"], row["region_id"]
        estimand = {"kind": "Price", "method": group["method"], "bases": []}
        comparators = []
        if not isinstance(group["records"], list):
            raise ref218(where, "expected records in forecast order")
        candidates = 0
        for j, item in enumerate(group["records"]):
            loc = f"{where}.records[{j}]"
            _fields(item, "author procedure dist status_p", loc)
            if not isinstance(item["procedure"], str) or not _HEX64_RE.fullmatch(item["procedure"]):
                raise ref218(loc, "invalid procedure digest")
            _check_price_law(item["dist"], group["scoring"], loc)
            if is_baseline_author(item["author"]):
                if candidates:
                    raise RefusalError(224, 3, loc, "put every comparator before the candidates")
                baseline_rows.append([])
                comparators.append(len(records))
            else:
                _candidate(item["author"], loc)
                if not comparators:
                    raise RefusalError(224, 3, loc, "missing earlier comparator for this question")
                baseline_rows.append(comparators)
                candidates += 1
            records.append(dict(
                question=question, lane=lane, resolver=row["resolver_id"], info_set=digest, window=window,
                estimand=estimand, scoring=group["scoring"], rule=group["rule"], vintage="FirstPublicationHashed",
                support=dict(cluster=None, landbase=None, space={"Region": region}, time={"Span": window}),
                segment=dict(correction={"kind": "Raw"}, estimand=estimand, family="World", horizon=horizon,
                             lane=lane, procedure=item["procedure"], region=region),
                author=item["author"], dist={"Closed": item["dist"]}, status_p=item["status_p"],
            ))
        if not candidates:
            raise RefusalError(224, 3, where, "expected at least one candidate after the comparators")

    digests = append_batch(chain, info, batch["batch"], records, inputs, allowed, ids,
                           baseline_rows=baseline_rows, expected_head=expected_head, batch_receipts=batch_receipts)
    return {"batch": batch["batch"], "questions": questions, "info_sets": sorted(inputs), "line_digests": digests}


def compute_pending_receipt_inputs(chain_path: Path) -> tuple[int, str, str, str]:
    """Return (head_seq, head_digest, info_sets_digest, manifest_digest) for next Receipt."""
    return _pending_inputs(_existing_lines(chain_path.read_bytes() if chain_path.exists() else b""))


def _pending_inputs(existing: list[tuple[bytes, dict[str, Any], str]],
                    head_seq: int | None = None) -> tuple[int, str, str, str]:
    if not existing:
        raise ref218("bootchain.receipt.empty_chain", "cannot witness an empty chain")
    if head_seq is None:
        head_seq = len(existing) - 1
    if type(head_seq) is not int or not 0 <= head_seq < len(existing):
        raise ref218("bootchain.receipt.head_seq", "witness head is outside the chain")
    if any("Receipt" in obj["body"] for _, obj, _ in existing[head_seq + 1:]):
        raise ref218("bootchain.receipt.intervening", "a receipt already follows the received prefix")
    head_dig = existing[head_seq][2]
    since_info_sets: list[str] = []
    # A receipt may cover a prefix ending before the receipt line itself.
    previous = next((obj["body"]["Receipt"]["head_seq"] for _, obj, _ in reversed(existing)
                     if "Receipt" in obj["body"]), -1)
    for _, obj, _ in existing[previous + 1:head_seq + 1]:
        body = obj["body"]
        if "Receipt" in body:
            continue
        rec_bytes = bytes.fromhex(body["Forecast"]["record"])
        rec = decode_strict(rec_bytes)
        since_info_sets.append(rec["info_set"])
    isets_hex = receipt_info_sets_hex(since_info_sets)
    manifest_hex = receipt_manifest_hex(head_seq, head_dig, isets_hex)
    return head_seq, head_dig, isets_hex, manifest_hex


def append_receipt(
    chain_path: Path,
    token_bytes: bytes,
    at_lo_us: int,
    at_hi_us: int,
    time_source: str = "Witness",
    evidence_receipt: str | None = None,
    *,
    expected_chain: bytes | None = None,
    covered_head_seq: int | None = None,
) -> str:
    """Validate token manifest binding and append a canonical GitReceive Receipt line."""
    verify_vectors()
    tok = decode_git_receive_token(token_bytes)
    at = {"evidence": {"receipt": evidence_receipt, "source": time_source}, "hi": at_hi_us, "lo": at_lo_us}
    _check_witness_time(at, tok["received_us"], "bootchain.receipt.at")
    if expected_chain is None:
        expected_chain = chain_path.read_bytes() if _chain_file(chain_path) else b""
    existing = _existing_lines(expected_chain)
    head_seq, head_dig, isets_hex, expected_manifest = _pending_inputs(existing, covered_head_seq)
    if tok["manifest"] != expected_manifest:
        raise ref218(
            "bootchain.receipt.manifest_mismatch",
            f"token manifest {tok['manifest']} != expected {expected_manifest}",
        )
    # Registration may have advanced while a previously received token was missing.
    # The token covers its old prefix, but the new line extends the full current chain.
    line_obj = {
        "body": {
            "Receipt": {
                "at": at,
                "head": head_dig,
                "head_seq": head_seq,
                "info_sets": isets_hex,
                "token": token_bytes.hex(),
                "witness": "GitReceive",
            }
        },
        "prev": existing[-1][2],
        "seq": len(existing),
    }
    line_bytes = encode_bytes(line_obj)
    dig = line_digest_hex(line_bytes)
    _append_if_current(chain_path, expected_chain, [line_bytes])
    return dig


def _cutoff(fc: dict[str, Any], availability: dict[str, dict[str, int]]) -> int | None:
    # The committed start is binding even before the first publication is known.
    # A later external date must never extend that window.
    strict = fc["rule"] == "Strict"
    bounds = [fc["window_lo"]] if strict else []
    for key in (str(fc["seq"]), fc["digest"], fc["question"]):
        if key not in availability:
            continue
        row = availability[key]
        if (not isinstance(row, dict) or not _is_time(row.get("available_lo"))
                or ("valid_lo" in row and not _is_time(row["valid_lo"]))):
            raise ref218("bootchain.availability", f"invalid availability for line {fc['seq']}")
        bounds.append(row["available_lo"])
        if strict and "valid_lo" in row:
            bounds.append(row["valid_lo"])
    return min(bounds, default=None)


def verify_chain(
    chain_path: Path,
    info_dir: Path,
    availability: dict[str, dict[str, int]] | None = None,
    allowed_bd115: set[str] | None = None,
    ids_table: dict[str, dict[str, str]] | None = None,
    expected_head: str | None = None,
    require_pairable: bool = False,
    *,
    batch_receipts: Path | None = None,
) -> dict[str, Any]:
    """Check BD-116 §7 integrity and report incompatible pairs and late receipts."""
    verify_vectors()
    return _verify_lines(_existing_lines(chain_path.read_bytes()), info_dir, availability, allowed_bd115,
                         ids_table, expected_head, require_pairable, batch_receipts=batch_receipts)


def _verify_lines(
    lines: list[tuple[bytes, dict[str, Any], str]],
    info_dir: Path,
    availability: dict[str, dict[str, int]] | None = None,
    allowed_bd115: set[str] | None = None,
    ids_table: dict[str, dict[str, str]] | None = None,
    expected_head: str | None = None,
    require_pairable: bool = False,
    *,
    batch_receipts: Path | None = None,
) -> dict[str, Any]:
    if not lines:
        raise ref218("bootchain.verify.empty", "chain file is empty")
    if batch_receipts is not None and allowed_bd115 is not None:
        raise ref218("bootchain.bd115.scope", "choose a single capture or per-batch captures")

    # Pass 1: strict P-8 canonical framing, contiguous seq, and prev digest links (always 218).
    digests: list[str] = []
    expected_prev = ZERO_DIGEST
    for idx, (_, obj, dig) in enumerate(lines):
        if not isinstance(obj, dict) or tuple(obj.keys()) != ("body", "prev", "seq"):
            raise ref218(f"bootchain.line_{idx}.keys", "BootLine keys must be body, prev, seq")
        seq = obj["seq"]
        prev = obj["prev"]
        if not isinstance(seq, int) or isinstance(seq, bool) or seq != idx:
            raise ref218(f"bootchain.line_{idx}.seq", f"expected seq {idx}, got {seq!r}")
        if not isinstance(prev, str) or prev != expected_prev:
            raise ref218(f"bootchain.line_{idx}.prev", f"prev mismatch at seq {idx}")
        digests.append(dig)
        expected_prev = dig

    batch_baselines: dict[int, _Baselines] = {}
    captures: dict[int, set[str]] = {}
    unpairable_224: list[dict[str, Any]] = []
    forecasts: list[dict[str, Any]] = []
    receipts: list[dict[str, Any]] = []
    covered_forecasts = 0

    for idx, (_, obj, dig) in enumerate(lines):
        seq = obj["seq"]
        body = obj["body"]
        if not isinstance(body, dict) or len(body) != 1:
            raise ref218(f"bootchain.line_{idx}.body", "BootBody must be single-key variant")

        if "Forecast" in body:
            fc = body["Forecast"]
            if not isinstance(fc, dict) or tuple(sorted(fc.keys())) != ("batch", "record"):
                raise ref218(f"bootchain.line_{idx}.forecast_keys", "bad Forecast keys")
            batch = fc["batch"]
            rec_hex = fc["record"]
            if type(batch) is not int or not 0 <= batch < 2**64:
                raise ref218(f"bootchain.line_{idx}.batch", "bad batch number")
            if not isinstance(rec_hex, str) or not _HEX_EVEN_RE.match(rec_hex):
                raise ref218(f"bootchain.line_{idx}.record_hex", "record must be lower hex")
            rec_bytes = bytes.fromhex(rec_hex)
            rec = decode_strict(rec_bytes)
            try:
                validate_record_sans_world(rec, ids_table=ids_table)
            except RefusalError as exc:
                raise ref218(f"bootchain.line_{idx}.record", exc.detail) from exc

            # 6. info/<hex>.json exists, is strict P-8 sorted unique sha256s, and rehashes.
            iset_hex = rec["info_set"]
            where = f"bootchain.line_{idx}"
            allowed = allowed_bd115
            if batch_receipts is not None:
                if batch not in captures:
                    captures[batch] = read_bd115_receipts(_batch_file(batch_receipts, batch))
                allowed = captures[batch]
            try:
                _check_info_set(info_dir, iset_hex, allowed, where)
            except RefusalError as exc:
                if batch_receipts is None:
                    raise
                raise ref218(where, f"batch {batch}: {exc.detail}") from exc

            # 7. Check the links before evaluating the comparisons. Historical
            # chains can be intact even when a pair cannot be scored together.
            earlier = batch_baselines.setdefault(batch, {})
            if _check_baselines(rec, earlier, where):
                earlier[dig] = (idx, rec)
            for cited in rec["baselines"]:
                base_seq, baseline = earlier[cited]
                mismatches = [key for key in ("question", "scoring")
                              if encode_bytes(rec[key]) != encode_bytes(baseline[key])]
                if mismatches:
                    unpairable_224.append({
                        "code": "FFOREST-REF-224", "exit": 3, "seq": idx,
                        "baseline_seq": base_seq, "mismatches": mismatches,
                    })
            forecasts.append(
                {
                    "batch": batch,
                    "digest": dig,
                    "info_set": iset_hex,
                    "question": rec["question"],
                    "rule": rec["rule"],
                    "window_lo": rec["window"]["lo"],
                    "seq": seq,
                }
            )
        elif "Receipt" in body:
            rc = body["Receipt"]
            req_keys = ("at", "head", "head_seq", "info_sets", "token", "witness")
            if not isinstance(rc, dict) or tuple(sorted(rc.keys())) != req_keys:
                raise ref218(f"bootchain.line_{idx}.receipt_keys", "bad Receipt keys")
            if rc["witness"] != "GitReceive":
                raise ref218(f"bootchain.line_{idx}.witness", "witness must be GitReceive")
            h_seq = rc["head_seq"]
            if not isinstance(h_seq, int) or isinstance(h_seq, bool) or not (0 <= h_seq < idx):
                raise ref218(f"bootchain.line_{idx}.head_seq", f"invalid head_seq {h_seq!r}")
            # 4. receipt head equals digest of line head_seq.
            if rc["head"] != digests[h_seq]:
                raise ref218(f"bootchain.line_{idx}.head", "receipt head digest mismatch")
            # 5. Use the newly covered prefix, as BD-289 does. A deferred
            # forecast stays uncovered until a later receipt reaches it.
            if receipts and h_seq < receipts[-1]["head_seq"]:
                raise ref218(f"bootchain.line_{idx}.head_seq", "receipt head regressed")
            newly_covered = []
            while covered_forecasts < len(forecasts) and forecasts[covered_forecasts]["seq"] <= h_seq:
                newly_covered.append(forecasts[covered_forecasts]["info_set"])
                covered_forecasts += 1
            expected_isets = receipt_info_sets_hex(newly_covered)
            if rc["info_sets"] != expected_isets:
                raise ref218(f"bootchain.line_{idx}.info_sets", "receipt info_sets digest mismatch")
            # 8. receipt token manifest equals derive_key("FMT-BOOTCHAIN-1/receipt", [head_seq, head, info_sets]).
            tok_hex = rc["token"]
            if not isinstance(tok_hex, str) or not _HEX_EVEN_RE.fullmatch(tok_hex):
                raise ref218(f"bootchain.line_{idx}.token_hex", "token must be lower hex")
            tok = decode_git_receive_token(bytes.fromhex(tok_hex))
            expected_manifest = receipt_manifest_hex(h_seq, rc["head"], rc["info_sets"])
            if tok["manifest"] != expected_manifest:
                raise ref218(f"bootchain.line_{idx}.manifest", "token manifest binding mismatch")
            at = rc["at"]
            _check_witness_time(at, tok["received_us"], f"bootchain.line_{idx}.at")
            receipts.append({"at_hi": at["hi"], "at_lo": at["lo"], "digest": dig, "head_seq": h_seq, "seq": seq})
        else:
            raise ref218(f"bootchain.line_{idx}.variant", "unknown BootBody variant")

    # Report FFOREST-REF-225 ineligible forecasts (exit 0; kept and never deleted).
    ineligible_225: list[dict[str, Any]] = []
    if availability is not None and not isinstance(availability, dict):
        raise ref218("bootchain.availability", "expected a map keyed by sequence, line digest or question")
    missing_availability = []
    receipt_index = 0
    for fc in forecasts[:covered_forecasts]:
        while receipts[receipt_index]["head_seq"] < fc["seq"]:
            receipt_index += 1
        covering = receipts[receipt_index]
        cutoff = _cutoff(fc, availability or {})
        if cutoff is None:
            missing_availability.append(fc["seq"])
        elif covering["at_hi"] >= cutoff:
            ineligible_225.append({
                "code": "FFOREST-REF-225",
                "cutoff_us": cutoff,
                "exit": 3,
                "line_digest": fc["digest"],
                "receipt_at_hi_us": covering["at_hi"],
                "rule": fc["rule"],
                "seq": fc["seq"],
            })

    if expected_head is not None and digests[-1] != expected_head:
        last_idx = len(digests) - 1
        raise ref218(
            f"bootchain.line_{last_idx}.head_pin",
            f"head digest {digests[-1]} != pinned {expected_head}",
        )

    if require_pairable and unpairable_224:
        pair = unpairable_224[0]
        raise RefusalError(
            224, 3, f"bootchain.line_{pair['seq']}.baseline",
            f"baseline at line {pair['baseline_seq']} differs in {', '.join(pair['mismatches'])}",
        )

    return {
        **({"verified_capture_batches": sorted(captures)} if batch_receipts is not None else {}),
        "forecasts": len(forecasts),
        "deferred_seqs": [fc["seq"] for fc in forecasts[covered_forecasts:]],
        "missing_availability": missing_availability,
        "unpairable_224": unpairable_224,
        "head_digest": digests[-1],
        "head_seq": len(digests) - 1,
        "ineligible_225": ineligible_225,
        "lines": len(digests),
        "receipts": len(receipts),
        "status": "ok",
    }


def _sample_record(
    *,
    author: dict[str, Any],
    baselines: list[str],
    dist: dict[str, Any],
    info_set: str,
    lane: str,
    region: str,
    resolver: str,
    series: str,
    source: str,
    scoring: dict[str, Any],
    status_p: list[list[str]] | None,
    start_us: int,
    end_us: int,
    rule: str = "Availability",
    horizon_days: int = 60,
) -> dict[str, Any]:
    estimand = {
        "bases": [],
        "kind": "Price",
        "method": "tamu.ttpt.volwt.2026" if "ttpt" in lane else "auction.norm.2026",
    }
    proc_hex = derive_key_hex("FMT-FCST-2/procedure", f"{lane}:{resolver}".encode("utf-8"))
    qid = question_id_hex(source, series, start_us, end_us)
    win = {"hi": end_us, "lo": start_us}
    return {
        "author": author,
        "baselines": baselines,
        "dist": dist,
        "estimand": estimand,
        "info_set": info_set,
        "lane": lane,
        "question": qid,
        "resolver": resolver,
        "rule": rule,
        "scoring": scoring,
        "segment": {
            "correction": {"kind": "Raw"},
            "estimand": estimand,
            "family": "World",
            "horizon": horizon_days,
            "lane": lane,
            "procedure": proc_hex,
            "region": region,
        },
        "status_p": status_p,
        "support": {
            "cluster": None,
            "landbase": None,
            "space": {"Region": region},
            "time": {"Span": win},
        },
        "vintage": "FirstPublicationHashed",
        "window": win,
    }


def build_golden_bundle(out_dir: Path) -> dict[str, Any]:
    """Generate the deterministic two-batch + receipt golden chain, 4 negative goldens,
    fixture archive-drill inputs/report, and SHA256SUMS (BD-116 §9)."""
    verify_vectors()
    out_dir.mkdir(parents=True, exist_ok=True)
    info_dir = out_dir / "info"
    info_dir.mkdir(parents=True, exist_ok=True)
    for old in info_dir.glob("*.json"):
        old.unlink()

    bd115_ttpt_sha = hashlib.sha256(b"fixture-bd115-ttpt-2026-01").hexdigest()
    bd115_bcts_sha = hashlib.sha256(b"fixture-bd115-bcts-2026-01").hexdigest()
    bd115_ppi_sha = hashlib.sha256(b"fixture-bd115-ppi-wpu0811-2026-01").hexdigest()
    allowed_bd115 = {bd115_ttpt_sha, bd115_bcts_sha, bd115_ppi_sha}
    (out_dir / "bd115_receipts.json").write_bytes(
        encode_bytes(sorted(allowed_bd115)) + b"\n"
    )

    ids_csv_text = (
        "stream_id,resolver_id,lane_id,series_id,region_id\n"
        "tx.ttpt.pine_saw,tx.ttpt.pine_saw,tx.ttpt.pine_saw,pine-saw-east,tx-east\n"
        "bc.bcts.auction,bc.bcts.auction,bc.bcts.auction,bcts-lot-norm,bc-interior\n"
        "us.bls.wpu0811,us.bls.wpu0811,us.bls.wpu0811,wpu0811-softwood,us-national\n"
    )
    (out_dir / "ids.csv").write_text(ids_csv_text, encoding="utf-8", newline="\n")
    ids_table = parse_ids_csv(ids_csv_text)

    iset0_hex, _ = encode_info_set([bd115_ttpt_sha], allowed_bd115=allowed_bd115)
    iset1_hex, _ = encode_info_set(sorted([bd115_bcts_sha, bd115_ppi_sha]), allowed_bd115=allowed_bd115)

    chain_path = out_dir / "golden.ndjson"
    if chain_path.exists():
        chain_path.unlink()

    basis_hex = derive_key_hex("FMT-CAS-1/leaf", b"fixture-carry-basis-v1")
    t_start = 1_772_323_200_000_000  # 2026-03-01T00:00:00Z
    t_end = 1_777_593_600_000_000    # 2026-05-01T00:00:00Z

    # Batch 0: persistence baseline + TTPT forecast citing it.
    b0_base = _sample_record(
        author={"Baseline": {"id": "persistence"}},
        baselines=[],
        dist={"Closed": {"Dirac": {"at": {"mantissa": QuotedInt(315), "scale": 1, "unit": 21}, "basis": basis_hex}}},
        info_set=iset0_hex,
        lane="tx.ttpt.pine_saw",
        region="tx-east",
        resolver="tx.ttpt.pine_saw",
        series="pine-saw-east",
        source="tamu.ttpt",
        scoring={"Crps": {"span": {"Constant": 20.0}, "weights": "Equal"}},
        status_p=None,
        start_us=t_start,
        end_us=t_end,
    )
    b0_base_bytes = encode_bytes(
        {
            "body": {"Forecast": {"batch": 0, "record": encode_bytes(b0_base).hex()}},
            "prev": ZERO_DIGEST,
            "seq": 0,
        }
    )
    b0_base_dig = line_digest_hex(b0_base_bytes)
    b0_fcst = _sample_record(
        author={"Human": {"person": "owner-lead", "role": "forecaster"}},
        baselines=[b0_base_dig],
        dist={"Closed": {"Normal": {"mu": 32.5, "sd": 4.0}}},
        info_set=iset0_hex,
        lane="tx.ttpt.pine_saw",
        region="tx-east",
        resolver="tx.ttpt.pine_saw",
        series="pine-saw-east",
        source="tamu.ttpt",
        scoring={"Crps": {"span": {"Constant": 20.0}, "weights": "Equal"}},
        status_p=None,
        start_us=t_start,
        end_us=t_end,
    )
    b0_digs = append_batch(
        chain_path,
        info_dir,
        0,
        [b0_base, b0_fcst],
        {iset0_hex: [bd115_ttpt_sha]},
        allowed_bd115=allowed_bd115,
        ids_table=ids_table,
    )
    assert b0_digs[0] == b0_base_dig

    # Batch 1: BCTS upset-rate baseline + auction lot (with status_p) + PPI forecast (with Ratio & status_p: null).
    b1_base = _sample_record(
        author={"Baseline": {"id": "bcts-upset-rate"}},
        baselines=[],
        dist={"Closed": {"Dirac": {"at": {"mantissa": QuotedInt(1), "scale": 0, "unit": 21}, "basis": basis_hex}}},
        info_set=iset1_hex,
        lane="bc.bcts.auction",
        region="bc-interior",
        resolver="bc.bcts.auction",
        series="bcts-lot-norm",
        source="bcgov.bcts",
        scoring={
            "AuctionOutcome": {
                "norm": "UpsetRate",
                "span": "PerSlot",
                "statuses": list(AUCTION_STATUSES),
                "w": "1/1",
                "weights": "Equal",
            }
        },
        status_p=[
            ["AwardPriced", "1/2"],
            ["AwardUnpriced", "1/10"],
            ["NoAward", "3/10"],
            ["Withdrawn", "1/10"],
        ],
        start_us=t_start,
        end_us=t_end,
        rule="Strict",
    )
    b1_base_dig = line_digest_hex(
        encode_bytes(
            {
                "body": {"Forecast": {"batch": 1, "record": encode_bytes(b1_base).hex()}},
                "prev": b0_digs[-1],
                "seq": 2,
            }
        )
    )
    b1_auction = _sample_record(
        author={"Human": {"person": "owner-lead", "role": "forecaster"}},
        baselines=[b1_base_dig],
        dist={"Closed": {"Normal": {"mu": 1.125, "sd": 0.25}}},
        info_set=iset1_hex,
        lane="bc.bcts.auction",
        region="bc-interior",
        resolver="bc.bcts.auction",
        series="bcts-lot-norm",
        source="bcgov.bcts",
        scoring={
            "AuctionOutcome": {
                "norm": "UpsetRate",
                "span": "PerSlot",
                "statuses": list(AUCTION_STATUSES),
                "w": "1/1",
                "weights": "Equal",
            }
        },
        status_p=[
            ["AwardPriced", "3/5"],
            ["AwardUnpriced", "1/10"],
            ["NoAward", "1/5"],
            ["Withdrawn", "1/10"],
        ],
        start_us=t_start,
        end_us=t_end,
        rule="Strict",
    )
    b1_ppi = _sample_record(
        author={"Human": {"person": "owner-lead", "role": "forecaster"}},
        baselines=[b1_base_dig],
        dist={"Closed": {"Bernoulli": {"p": format_ratio(8, 10)}}},
        info_set=iset1_hex,
        lane="us.bls.wpu0811",
        region="us-national",
        resolver="us.bls.wpu0811",
        series="wpu0811-softwood",
        source="bls.ppi_wpu0811",
        scoring={"Interval": {"level": "4/5"}},
        status_p=None,
        start_us=t_start,
        end_us=t_end,
        rule="Availability",
    )
    append_batch(
        chain_path,
        info_dir,
        1,
        [b1_base, b1_auction, b1_ppi],
        {iset1_hex: sorted([bd115_bcts_sha, bd115_ppi_sha])},
        allowed_bd115=allowed_bd115,
        ids_table=ids_table,
    )

    # Receipt covering lines 0..=4 with deterministic synthetic fixture GitReceiveToken.
    _, _, _, m_hex = compute_pending_receipt_inputs(chain_path)
    tok = encode_git_receive_token(
        manifest_hex=m_hex,
        commit_id="a" * 40,
        refname="refs/heads/bootchain",
        received_us=t_start - 3_600_000_000,  # 1 hour before window start
        key_id_hex=hashlib.sha256(b"fixture-receive-pubkey").hexdigest(),
        signature_bytes=b"\x42" * 64,
    )
    append_receipt(
        chain_path,
        tok,
        at_lo_us=t_start - 3_600_000_000,
        at_hi_us=t_start - 3_600_000_000,
    )

    golden_lines = chain_path.read_bytes()[:-1].split(b"\n")

    # Negative golden 1: seq_gap (drop seq 2 so seq jumps 0, 1, 3, ...).
    (out_dir / "neg_seq_gap.ndjson").write_bytes(
        b"\n".join([golden_lines[0], golden_lines[1], golden_lines[3]]) + b"\n"
    )
    # Negative golden 2: broken_prev (flip one nibble in seq 1's prev).
    l1 = decode_strict(golden_lines[1])
    bad_first = "1" if l1["prev"][0] == "0" else "0"
    l1["prev"] = bad_first + l1["prev"][1:]
    (out_dir / "neg_broken_prev.ndjson").write_bytes(
        b"\n".join([golden_lines[0], encode_bytes(l1)] + golden_lines[2:]) + b"\n"
    )
    # Negative golden 3: edited_line (flip one hex byte inside seq 1's record, breaking seq 2 prev).
    l1e = decode_strict(golden_lines[1])
    rec_edit = decode_strict(bytes.fromhex(l1e["body"]["Forecast"]["record"]))
    rec_edit["dist"]["Closed"]["Normal"]["mu"] = 33.0
    l1e["body"]["Forecast"]["record"] = encode_bytes(rec_edit).hex()
    (out_dir / "neg_edited_line.ndjson").write_bytes(
        b"\n".join([golden_lines[0], encode_bytes(l1e)] + golden_lines[2:]) + b"\n"
    )
    # Negative golden 4: late_receipt (valid chain digest-wise, but receipt at.hi >= available.lo -> 225).
    late_path = out_dir / "neg_late_receipt.ndjson"
    late_path.write_bytes(b"\n".join(golden_lines[:-1]) + b"\n")
    late_at = t_end + 86_400_000_000
    late_tok = encode_git_receive_token(
        manifest_hex=m_hex,
        commit_id="b" * 40,
        refname="refs/heads/bootchain",
        received_us=late_at,
        key_id_hex=hashlib.sha256(b"fixture-receive-pubkey").hexdigest(),
        signature_bytes=b"\x43" * 64,
    )
    append_receipt(late_path, late_tok, at_lo_us=late_at, at_hi_us=late_at)
    availability = {
        "1": {"available_lo": t_end, "valid_lo": t_start},
        "3": {"available_lo": t_end, "valid_lo": t_start},
        "4": {"available_lo": t_end, "valid_lo": t_start},
    }
    (out_dir / "availability.json").write_bytes(encode_bytes(availability) + b"\n")

    # Fixture archive-drill CSVs (synthetic) across the 3 lanes + frozen report.
    arch_dir = out_dir / "archive"
    arch_dir.mkdir(parents=True, exist_ok=True)
    stream_csvs = {
        "tx.ttpt.pine_saw": (
            "stream_id,quarter,outcome_id,date,value,unit,content_sha256,locator,baseline_score,forecast_score,span\n"
            f"tx.ttpt.pine_saw,2024Q1,ttpt-1,2024-01-15,30.1,USD/ton,{bd115_ttpt_sha},p1,2.1,1.8,5.0\n"
            f"tx.ttpt.pine_saw,2024Q1,ttpt-2,2024-03-15,31.0,USD/ton,{bd115_ttpt_sha},p1,1.9,1.2,5.0\n"
            f"tx.ttpt.pine_saw,2024Q1,ttpt-3,2024-03-28,31.4,USD/ton,{bd115_ttpt_sha},p1,2.0,1.6,5.0\n"
            f"tx.ttpt.pine_saw,2024Q2,ttpt-4,2024-05-15,29.8,USD/ton,{bd115_ttpt_sha},p2,1.6,1.9,5.0\n"
            f"tx.ttpt.pine_saw,2024Q2,ttpt-5,2024-06-20,30.5,USD/ton,{bd115_ttpt_sha},p2,2.4,1.5,5.0\n"
            f"tx.ttpt.pine_saw,2024Q3,ttpt-6,2024-07-15,32.0,USD/ton,{bd115_ttpt_sha},p3,2.2,1.7,5.0\n"
            f"tx.ttpt.pine_saw,2024Q3,ttpt-7,2024-09-15,31.2,USD/ton,{bd115_ttpt_sha},p3,1.5,1.4,5.0\n"
        ),
        "bc.bcts.auction": (
            "stream_id,quarter,outcome_id,date,value,unit,content_sha256,locator,baseline_score,forecast_score,span\n"
            f"bc.bcts.auction,2024Q1,lot-1,2024-01-10,1.12,ratio,{bd115_bcts_sha},t1,0.42,0.31,1.0\n"
            f"bc.bcts.auction,2024Q1,lot-2,2024-02-12,1.05,ratio,{bd115_bcts_sha},t1,0.38,0.29,1.0\n"
            f"bc.bcts.auction,2024Q1,lot-3,2024-03-18,1.21,ratio,{bd115_bcts_sha},t1,0.50,0.44,1.0\n"
            f"bc.bcts.auction,2024Q2,lot-4,2024-04-11,0.98,ratio,{bd115_bcts_sha},t2,0.35,0.40,1.0\n"
            f"bc.bcts.auction,2024Q2,lot-5,2024-05-19,1.18,ratio,{bd115_bcts_sha},t2,0.61,0.39,1.0\n"
            f"bc.bcts.auction,2024Q2,lot-6,2024-06-22,1.09,ratio,{bd115_bcts_sha},t2,0.41,0.33,1.0\n"
        ),
        "us.bls.wpu0811": (
            "stream_id,quarter,outcome_id,date,value,unit,content_sha256,locator,baseline_score,forecast_score,span\n"
            f"us.bls.wpu0811,2024Q1,ppi-1,2024-01-31,260.2,index,{bd115_ppi_sha},r1,8.0,6.5,10.0\n"
            f"us.bls.wpu0811,2024Q1,ppi-2,2024-02-28,263.5,index,{bd115_ppi_sha},r2,7.2,7.8,10.0\n"
            f"us.bls.wpu0811,2024Q2,ppi-3,2024-04-30,258.0,index,{bd115_ppi_sha},r4,9.1,6.0,10.0\n"
            f"us.bls.wpu0811,2024Q2,ppi-4,2024-05-31,261.4,index,{bd115_ppi_sha},r5,6.4,5.9,10.0\n"
        ),
    }
    for sid, txt in stream_csvs.items():
        (arch_dir / f"{sid}.csv").write_text(txt, encoding="utf-8", newline="\n")

    drill_report = run_archive_drill_dir(
        arch_dir,
        out_dir / "ids.csv",
        allowed_bd115,
        constant_spans={"tx.ttpt.pine_saw": 5.0, "bc.bcts.auction": 1.0, "us.bls.wpu0811": 10.0},
    )
    (out_dir / "archive_drill_report.golden.json").write_bytes(encode_bytes(drill_report) + b"\n")

    # Write sorted SHA256SUMS across all golden artifacts.
    rel_files: list[str] = []
    for p in sorted(out_dir.rglob("*")):
        if p.is_file() and p.name != "SHA256SUMS":
            rel_files.append(p.relative_to(out_dir).as_posix())
    rel_files.sort()
    sums = [f"{hashlib.sha256((out_dir / r).read_bytes()).hexdigest()}  {r}" for r in rel_files]
    (out_dir / "SHA256SUMS").write_text("\n".join(sums) + "\n", encoding="utf-8", newline="\n")
    return {"files": len(rel_files), "golden_chain_sha256": hashlib.sha256(chain_path.read_bytes()).hexdigest()}


def _csv_text(raw: bytes) -> str:
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ref218("bootchain.archive.csv_utf8", str(exc)) from exc


def run_archive_drill_dir(
    archive_dir: Path,
    ids_csv_path: Path,
    bd115_sha256s: set[str],
    constant_spans: dict[str, float] | None = None,
) -> dict[str, Any]:
    """Run archive drill strictly over transcribed CSVs; never opens or spends any chain file."""
    ids_raw = ids_csv_path.read_bytes()
    ids_table = parse_ids_csv(_csv_text(ids_raw))
    spans = {} if constant_spans is None else constant_spans
    if not isinstance(spans, dict) or not spans.keys() <= ids_table.keys():
        raise ref218("bootchain.archive.bad_span", "expected spans keyed by a frozen stream id")
    for sid, span in spans.items():
        if type(span) not in (int, float) or span <= 0 or not math.isfinite(span):
            raise ref218("bootchain.archive.bad_span", f"expected a positive finite span for {sid!r}")
    by_lane: dict[str, list[dict[str, Any]]] = {}
    input_digests: dict[str, str] = {"ids.csv": hashlib.sha256(ids_raw).hexdigest()}
    used_constants = False
    for sid in sorted(ids_table):
        csv_path = archive_dir / f"{sid}.csv"
        if not csv_path.is_file():
            raise ref218("bootchain.archive.missing_stream", f"missing archive for {sid!r}")
        raw = csv_path.read_bytes()
        input_digests[f"{sid}.csv"] = hashlib.sha256(raw).hexdigest()
        rows = load_archive_stream_csv(_csv_text(raw), bd115_sha256s, expected_stream=sid)
        if sid in spans:
            for row in rows:
                if "span" not in row:
                    row["span"] = spans[sid]
                    used_constants = True
        by_lane.setdefault(ids_table[sid]["lane_id"], []).extend(rows)

    # A lane can span markets (WA DNR and BCTS). Choose m across the
    # complete lane only after each stream has supplied its own evidence.
    if used_constants:
        input_digests["spans.json"] = hashlib.sha256(encode_bytes(spans)).hexdigest()
    try:
        lanes = {name: run_lane_drill(name, rows) for name, rows in by_lane.items()}
    except OverflowError as exc:
        raise ref218("bootchain.archive.overflow", "archive statistics exceed the numeric range") from exc
    return {
        "input_digests": input_digests,
        "lanes": lanes,
        "prospective_resolutions_spent": 0,
    }


def _receive_target(git: list[str], remote: str, refname: str) -> tuple[str, str | None]:
    """Read the exact push destination, even when a named remote fetches elsewhere."""
    def output(*args: str) -> list[str]:
        return subprocess.check_output(git + list(args), text=True, stderr=subprocess.DEVNULL).splitlines()

    if remote in output("remote"):
        targets = output("remote", "get-url", "--push", "--all", "--", remote)
        if len(targets) != 1:
            raise ref218("bootchain.daily_push.remote", "expected one witness push destination")
        remote = targets[0]
    refs = output("ls-remote", "--refs", "--", remote, refname)
    if not refs:
        return remote, None
    tip, _, name = refs[0].partition("\t")
    if len(refs) != 1 or name != refname or not _COMMIT_HEX_RE.fullmatch(tip):
        raise ref218("bootchain.daily_push.remote", "ambiguous witness ref")
    return remote, tip


def _pending_prefix(git: list[str], tip: str | None, refname: str, chain_rel: str,
                    snapshot: bytes, lines: list[tuple[bytes, dict[str, Any], str]],
                    resume: str | None) -> int | None:
    """Return the previously pushed head to witness, or None for a new push."""
    if resume is not None and resume != tip:
        raise ref218("bootchain.daily_push.resume", "expected the full commit at the witness ref")
    if tip is None:
        return None
    blob = subprocess.check_output(git + ["cat-file", "blob", f"{tip}:{chain_rel}"],
                                   stderr=subprocess.DEVNULL)
    if not blob.endswith(b"\n") or not snapshot.startswith(blob):
        raise ref218("bootchain.daily_push.prefix", "received chain is not a prefix of the verified chain")
    end = blob.count(b"\n")
    for _, obj, _ in lines[end:]:
        receipt = obj["body"].get("Receipt")
        if receipt is None:
            continue
        token = decode_git_receive_token(bytes.fromhex(receipt["token"]))
        if (receipt["head_seq"], token["commit_id"], token["refname"]) != (end - 1, tip, refname):
            raise ref218("bootchain.daily_push.prefix", "next receipt does not match the received commit")
        if resume is not None:
            raise ref218("bootchain.daily_push.receipted", "this commit already has a receipt")
        return None
    if end < len(lines) and resume is None:
        raise ref218("bootchain.daily_push.pending",
                     f"recover the first witness with --resume-commit {tip} before pushing newer forecasts")
    return end - 1


def _push_snapshot(git: list[str], target: str, tip: str | None, refname: str, chain_rel: str,
                   chain_path: Path, snapshot: bytes, head_seq: int) -> str:
    """Send only a single chain commit directly following the last witnessed push."""
    def read(*args: str) -> bytes:
        return subprocess.check_output(git + list(args), stderr=subprocess.DEVNULL)

    # An unchanged local commit may be a retry after the network failed. Never
    # push an operator's other commits, even if their files were later removed.
    local = subprocess.run(git + ["rev-parse", "--verify", "--quiet", "HEAD"],
                           stdout=subprocess.PIPE, text=True, check=False)
    if local.returncode not in (0, 1):
        raise ref218("bootchain.daily_push.git", "cannot determine the local head")
    commit = local.stdout.strip() or None
    if commit == tip:
        if commit is None:
            subprocess.run(git + ["add", "--intent-to-add", "--", chain_rel],
                           check=True, stderr=subprocess.DEVNULL)
        subprocess.run(git + ["commit", "--only", "-m", f"bootchain: head_seq {head_seq}", "--", chain_rel],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        commit = read("rev-parse", "HEAD").decode().strip()
    if not commit:
        raise ref218("bootchain.daily_push.history", "missing local witness history")
    headers = read("cat-file", "commit", commit).split(b"\n\n", 1)[0].splitlines()
    parents = [line[7:] for line in headers if line.startswith(b"parent ")]
    if (parents != ([tip.encode()] if tip else [])
            or read("ls-tree", "-r", "-z", "--name-only", commit) != os.fsencode(chain_rel) + b"\0"):
        raise ref218("bootchain.daily_push.history", "use a dedicated repository containing only the chain")
    if read("cat-file", "blob", f"{commit}:{chain_rel}") != snapshot or chain_path.read_bytes() != snapshot:
        raise ref218("bootchain.daily_push.blob", "committed chain differs from verified bytes")
    subprocess.run(git + ["push", "--no-follow-tags", "--recurse-submodules=no", "--", target,
                          f"{commit}:{refname}"], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return commit


def daily_push(
    repo_dir: Path,
    chain_rel: str,
    remote: str,
    refname: str,
    token_hook_cmd: list[str],
    info_dir: Path | None = None,
    *,
    expected_head: str | None = None,
    resume_commit: str | None = None,
    batch_receipts: Path | None = None,
) -> dict[str, Any]:
    """Commit chain file, push to agent-unwritable remote, collect GitReceive token, append Receipt."""
    repo_dir = repo_dir.resolve()
    rel = Path(chain_rel)
    chain_path = repo_dir / rel
    if (rel.is_absolute() or ".." in rel.parts or chain_path.resolve() != chain_path
            or not _chain_file(chain_path)):
        raise ref218("bootchain.daily_push.path", "expected a regular chain file relative to the repository")
    if not token_hook_cmd:
        raise ref218("bootchain.daily_push.hook", "empty --token-hook command")
    chain_rel = rel.as_posix()
    git = ["git", "-C", str(repo_dir), "--literal-pathspecs", "--no-replace-objects"]
    verify_vectors()
    snapshot = chain_path.read_bytes()
    lines = _existing_lines(snapshot)
    report = _verify_lines(lines, info_dir or chain_path.parent / "info", expected_head=expected_head,
                           batch_receipts=batch_receipts)
    try:
        subprocess.run(git + ["check-ref-format", refname], check=True, stderr=subprocess.DEVNULL)
        target, tip = _receive_target(git, remote, refname)
        pending = _pending_prefix(git, tip, refname, chain_rel, snapshot, lines, resume_commit)
        head_seq, _, isets_hex, manifest_hex = _pending_inputs(lines, pending)
        if chain_path.read_bytes() != snapshot:
            raise ref218("bootchain.daily_push.changed", "chain changed during verification")
        if pending is None:
            commit_id = _push_snapshot(git, target, tip, refname, chain_rel, chain_path, snapshot, head_seq)
        else:
            commit_id = tip
    except subprocess.CalledProcessError as exc:
        raise ref218("bootchain.daily_push.git", f"Git {exc.cmd[len(git)]} failed, no receipt appended") from exc
    try:
        hook_out = subprocess.check_output(token_hook_cmd + [manifest_hex, commit_id, refname])
        resp = json.loads(hook_out, object_pairs_hook=_reject_duplicate_keys)
    except (subprocess.CalledProcessError, OSError, ValueError) as exc:
        raise ref218("bootchain.daily_push.hook",
                     f"hook failed or sent invalid JSON, retry with --resume-commit {commit_id}") from exc
    if (not isinstance(resp, dict) or not isinstance(resp.get("token_hex"), str)
            or not _HEX_EVEN_RE.fullmatch(resp["token_hex"])):
        raise ref218("bootchain.daily_push.hook", "missing or malformed GitReceive token")
    token_bytes = bytes.fromhex(resp["token_hex"])
    token = decode_git_receive_token(token_bytes)
    if token["commit_id"] != commit_id or token["refname"] != refname:
        raise ref218("bootchain.daily_push.target", "GitReceive token does not match the pushed commit and ref")
    try:
        rec_dig = append_receipt(chain_path, token_bytes, resp.get("at_lo_us"), resp.get("at_hi_us"),
                                 expected_chain=snapshot, covered_head_seq=head_seq)
    except OSError as exc:
        raise RefusalError(5, 5, "bootchain.io",
                           f"{exc.strerror or 'I/O failure'} storing receipt. "
                           f"Check the chain and recover with --resume-commit {commit_id}") from exc
    return {
        "commit_id": commit_id,
        "deferred_seqs": [seq for seq in report["deferred_seqs"] if seq > head_seq],
        "head_seq": head_seq,
        "info_sets": isets_hex,
        "manifest": manifest_hex,
        "receipt_digest": rec_dig,
    }


# ------------------------------------------------------------------ Self-tests (all BD-116 cases)

def _expect_refusal(fn: Any, expected_code: int) -> None:
    try:
        fn()
    except RefusalError as exc:
        assert exc.code == expected_code, f"expected {expected_code}, got {exc.code}: {exc}"
        return
    raise AssertionError(f"expected FFOREST-REF-{expected_code}, succeeded instead")


def _selftest_cases() -> dict[str, Any]:
    def p8_golden_137b() -> None:
        val = {
            "ä": 'line\n"q"\\/\x01',
            "z": -0.0,
            "big": QuotedInt((1 << 127) - 1),
            "b": [1e-6, 1e-7, 1e20, 1e21],
            "a": 1,
        }
        raw = encode_bytes(val)
        expected = (
            '{"a":1,"b":[0.000001,1e-7,100000000000000000000,1e+21],'
            '"big":"170141183460469231731687303715884105727","z":0,'
            '"ä":"line\\n\\"q\\"\\\\/\\u0001"}'
        ).encode("utf-8")
        assert len(raw) == 137, f"len={len(raw)}"
        assert raw == expected, f"{raw!r} != {expected!r}"
        assert hashlib.sha256(raw).hexdigest() == P8_GOLDEN_SHA256
        assert encode_bytes(decode_strict(raw)) == raw

    def ratio_lowest_terms() -> None:
        assert format_ratio(8, 10) == "4/5"
        assert format_ratio(0, 7) == "0/1"
        assert format_ratio(-3, 20) == "-3/20"
        assert format_ratio(3, -20) == "-3/20"
        assert parse_ratio("4/5") == Fraction(4, 5)
        for bad in ("8/10", "+4/5", "4/-5", "04/5", "4/05", "4/0", "0/2"):
            _expect_refusal(lambda b=bad: parse_ratio(b), 218)

    def neg_zero_and_nan() -> None:
        assert encode_str(-0.0) == "0"
        _expect_refusal(lambda: encode_bytes(float("nan")), 218)
        _expect_refusal(lambda: encode_bytes(float("inf")), 218)
        _expect_refusal(lambda: decode_strict(b'{"x":-0}'), 218)
        _expect_refusal(lambda: decode_strict(b'{"x":NaN}'), 218)

    def blake3_derive_key_vectors() -> None:
        verify_vectors(force=True)

    def receipt_manifest_binding() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            raw_lines = (d / "golden.ndjson").read_bytes()[:-1].split(b"\n")
            rc = decode_strict(raw_lines[-1])["body"]["Receipt"]
            expected = receipt_manifest_hex(rc["head_seq"], rc["head"], rc["info_sets"])
            tok = decode_git_receive_token(bytes.fromhex(rc["token"]))
            assert tok["manifest"] == expected
            # Flip manifest byte -> refuses 218.
            bad_manifest = ("1" if expected[0] == "0" else "0") + expected[1:]
            bad_tok = encode_git_receive_token(
                bad_manifest,
                tok["commit_id"],
                tok["refname"],
                tok["received_us"],
                tok["key_id"],
                bytes.fromhex(tok["signature"]),
            )
            bad_line = decode_strict(raw_lines[-1])
            bad_line["body"]["Receipt"]["token"] = bad_tok.hex()
            bad_path = d / "bad_manifest.ndjson"
            bad_path.write_bytes(b"\n".join(raw_lines[:-1] + [encode_bytes(bad_line)]) + b"\n")
            _expect_refusal(lambda: verify_chain(bad_path, d / "info"), 218)

    def status_p_forms() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            lines = (d / "golden.ndjson").read_bytes()[:-1].split(b"\n")
            ttpt = decode_strict(bytes.fromhex(decode_strict(lines[1])["body"]["Forecast"]["record"]))
            assert ttpt["status_p"] is None
            auc = decode_strict(bytes.fromhex(decode_strict(lines[3])["body"]["Forecast"]["record"]))
            assert auc["status_p"] == [
                ["AwardPriced", "3/5"],
                ["AwardUnpriced", "1/10"],
                ["NoAward", "1/5"],
                ["Withdrawn", "1/10"],
            ]
            # Sum 9/10 refused 239.
            bad_sum = json.loads(json.dumps(auc))
            bad_sum["status_p"][0][1] = "1/2"
            _expect_refusal(lambda: validate_record_sans_world(bad_sum), 239)
            # Missing status refused 239.
            bad_len = json.loads(json.dumps(auc))
            bad_len["status_p"].pop()
            _expect_refusal(lambda: validate_record_sans_world(bad_len), 239)
            # status_p on Crps refused 239.
            bad_crps = json.loads(json.dumps(ttpt))
            bad_crps["status_p"] = [["AwardPriced", "1/1"]]
            _expect_refusal(lambda: validate_record_sans_world(bad_crps), 239)

    def info_set_is_content_sha256() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            allowed = set(decode_strict((d / "bd115_receipts.json").read_bytes().strip()))
            rep = verify_chain(d / "golden.ndjson", d / "info", allowed_bd115=allowed)
            assert rep["status"] == "ok"
            _expect_refusal(
                lambda: verify_chain(d / "golden.ndjson", d / "info", allowed_bd115=set()),
                218,
            )

    def archive_digest_not_bd115_218() -> None:
        good = "a" * 64
        bad = "b" * 64
        txt = (
            "stream_id,quarter,outcome_id,date,value,unit,content_sha256,locator\n"
            f"tx.ttpt.pine_saw,2024Q1,o1,2024-01-01,30.0,USD/ton,{bad},p1\n"
        )
        _expect_refusal(lambda: load_archive_stream_csv(txt, {good}), 218)

    def archive_truncate_min_m() -> None:
        sha = "c" * 64
        rows = []
        for q, cnt in [("2024Q1", 5), ("2024Q2", 3), ("2024Q3", 4)]:
            for i in range(cnt):
                rows.append(
                    {
                        "content_sha256": sha,
                        "date": f"2024-0{int(q[-1])}-{cnt - i:02d}",
                        "locator": "p1",
                        "outcome_id": f"{q}-{i}",
                        "quarter": q,
                        "stream_id": "s",
                        "unit": "u",
                        "value": float(i),
                    }
                )
        kept, dropped, q_cnt, m = balance_by_quarter(rows)
        assert (q_cnt, m) == (3, 3)
        assert len(dropped) == 3
        assert all(len(v) == 3 for v in kept.values())
        assert [r["date"] for r in kept["2024Q1"]] == ["2024-01-01", "2024-01-02", "2024-01-03"]
        # Q = 1 or m = 1 -> descriptive.
        d_q1 = run_lane_drill("lane", rows[:5], 1.0)
        assert d_q1["status"] == "descriptive"
        d_m1 = run_lane_drill("lane", [rows[0], rows[5]], 1.0)
        assert d_m1["status"] == "descriptive"

    def tool_home_bootchain() -> None:
        here = Path(__file__).resolve().parent
        assert here.name == "bootchain" and here.parent.name == "tools"
        assert (here / "bootchain.py").is_file()
        assert (here / "blake3_ref.py").is_file()
        week1 = here.parent / "week1"
        if week1.is_dir():
            assert not (week1 / "bootchain.py").exists()
            assert not (week1 / "blake3_ref.py").exists()

    def ids_from_ids_csv() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            ids_table = parse_ids_csv((d / "ids.csv").read_text(encoding="utf-8"))
            verify_chain(d / "golden.ndjson", d / "info", ids_table=ids_table)
            ids_table.pop("us.bls.wpu0811")
            _expect_refusal(lambda: verify_chain(d / "golden.ndjson", d / "info", ids_table=ids_table), 218)
            bad_ids = "stream_id,resolver_id,lane_id,series_id,region_id\ns1,r1,,ser1,reg1\n"
            _expect_refusal(lambda: parse_ids_csv(bad_ids), 218)

    def line_digest_context() -> None:
        raw = b'{"a":1}'
        assert line_digest_hex(raw) == derive_key_hex("FMT-BOOTCHAIN-1/line", raw)
        assert line_digest_hex(raw) != derive_key_hex("FMT-BOOTCHAIN-1/line", raw + b"\n")
        _expect_refusal(lambda: line_digest_hex(raw + b"\n"), 218)

    def seq0_prev_zero() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            first = decode_strict((d / "golden.ndjson").read_bytes().splitlines()[0])
            assert first["seq"] == 0 and first["prev"] == "0" * 64

    def bootrecord_is_hex() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            first = decode_strict((d / "golden.ndjson").read_bytes().splitlines()[0])
            rec_hex = first["body"]["Forecast"]["record"]
            assert isinstance(rec_hex, str) and _HEX_EVEN_RE.match(rec_hex)
            rec_bytes = bytes.fromhex(rec_hex)
            assert encode_bytes(decode_strict(rec_bytes)) == rec_bytes

    def bootline_key_order() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            for ln in (d / "golden.ndjson").read_bytes().splitlines():
                assert tuple(decode_strict(ln).keys()) == ("body", "prev", "seq")

    def replay_baseline_authors_and_pairing() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            chain, info = d / "golden.ndjson", d / "info"
            lines = chain.read_bytes().splitlines()
            base, candidate = [decode_strict(bytes.fromhex(decode_strict(line)["body"]["Forecast"]["record"]))
                               for line in lines[:2]]
            assert verify_chain(chain, info)["unpairable_224"] == [{
                "code": "FFOREST-REF-224", "exit": 3, "seq": 4, "baseline_seq": 2,
                "mismatches": ["question", "scoring"],
            }]
            _expect_refusal(lambda: verify_chain(chain, info, require_pairable=True), 224)
            _expect_refusal(lambda: verify_chain(chain, info, expected_head=ZERO_DIGEST, require_pairable=True), 218)

            # Use a valid prev and seq so each refusal exercises the link itself.
            prior = line_digest_hex(lines[1])
            trial = d / "trial.ndjson"

            def add_third(record: dict[str, Any]) -> None:
                body = {"Forecast": {"batch": 0, "record": encode_bytes(record).hex()}}
                third = encode_bytes({"body": body, "prev": prior, "seq": 2})
                trial.write_bytes(b"\n".join([*lines[:2], third]) + b"\n")

            for bad in (
                dict(candidate, baselines=[prior]),
                dict(base, baselines=candidate["baselines"]),
                dict(base, author={"Baseline": {}}),
                dict(base, author={"Baseline": {"id": " invalid"}}),
                dict(base, author={"Reference": {"institution": "a", "series": "x\ny"}}),
            ):
                add_third(bad)
                _expect_refusal(lambda: verify_chain(trial, info), 218)

            for field, value in (("question", ZERO_DIGEST),
                                 ("scoring", {"Crps": {"span": {"Constant": 30}, "weights": "Equal"}})):
                add_third(dict(candidate, **{field: value}))
                pairs = verify_chain(trial, info)["unpairable_224"]
                assert len(pairs) == 1 and pairs[0]["mismatches"] == [field]
                _expect_refusal(lambda: verify_chain(trial, info, require_pairable=True), 224)

            reference = dict(base, author={"Reference": {"institution": "agency", "series": "prices"}})
            target = d / "reference.ndjson"
            digest, = append_batch(d / "preview", info, 0, [reference], {})
            append_batch(target, info, 0, [reference, dict(candidate, baselines=[digest])], {})
            assert verify_chain(target, info, require_pairable=True)["unpairable_224"] == []

    def append_checks_reused_inputs() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            chain, info = d / "golden.ndjson", d / "info"
            before = chain.read_bytes()
            line = decode_strict(before.splitlines()[0])
            base = decode_strict(bytes.fromhex(line["body"]["Forecast"]["record"]))
            digest = base["info_set"]
            path = info / f"{digest}.json"
            inputs = decode_strict(path.read_bytes())
            _expect_refusal(lambda: append_batch(chain, info, 2, [base], {}, allowed_bd115=set()), 218)
            path.write_bytes(b"[]")
            _expect_refusal(lambda: append_batch(chain, info, 2, [base], {}), 218)
            _expect_refusal(lambda: append_batch(chain, info, 2, [base], {digest: inputs}), 218)
            assert path.read_bytes() == b"[]" and chain.read_bytes() == before

    def baseline_same_batch_same_info() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            lines = (d / "golden.ndjson").read_bytes().splitlines()
            b0_base_dig = line_digest_hex(lines[0])
            rec1 = decode_strict(bytes.fromhex(decode_strict(lines[1])["body"]["Forecast"]["record"]))
            # Cross-batch baseline refused.
            rec_cross = json.loads(json.dumps(rec1))
            rec_cross["baselines"] = [b0_base_dig]
            _expect_refusal(
                lambda: append_batch(d / "golden.ndjson", d / "info", 2, [rec_cross], {}),
                218,
            )
            # Different info_set baseline in same batch refused.
            s_a = hashlib.sha256(b"A").hexdigest()
            s_b = hashlib.sha256(b"B").hexdigest()
            ia, _ = encode_info_set([s_a])
            ib, _ = encode_info_set([s_b])
            c2 = d / "c2.ndjson"
            base_a = json.loads(json.dumps(decode_strict(bytes.fromhex(decode_strict(lines[0])["body"]["Forecast"]["record"]))))
            base_a["info_set"] = ia
            base_a_dig = line_digest_hex(
                encode_bytes({"body": {"Forecast": {"batch": 0, "record": encode_bytes(base_a).hex()}}, "prev": ZERO_DIGEST, "seq": 0})
            )
            fc_b = json.loads(json.dumps(rec1))
            fc_b["info_set"] = ib
            fc_b["baselines"] = [base_a_dig]
            _expect_refusal(
                lambda: append_batch(c2, d / "info2", 0, [base_a, fc_b], {ia: [s_a], ib: [s_b]}),
                218,
            )

    def receipt_binds_head() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            lines = (d / "golden.ndjson").read_bytes().splitlines()
            rc = decode_strict(lines[-1])["body"]["Receipt"]
            assert rc["head_seq"] == 4
            assert rc["head"] == line_digest_hex(lines[4])
            isets = [
                decode_strict(bytes.fromhex(decode_strict(ln)["body"]["Forecast"]["record"]))["info_set"]
                for ln in lines[:5]
            ]
            assert rc["info_sets"] == receipt_info_sets_hex(isets)

    def question_id_context() -> None:
        got = question_id_hex("tx.tfs.ttpt", "pine-saw-east", 1_704_067_200_000_000, 1_709_251_200_000_000)
        raw = b'{"series":"pine-saw-east","source":"tx.tfs.ttpt","target":{"end":1709251200000000,"start":1704067200000000}}'
        assert got == derive_key_hex("FMT-FCST-2/question", raw)

    def verify_seq_gap_218() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            _expect_refusal(lambda: verify_chain(d / "neg_seq_gap.ndjson", d / "info"), 218)

    def verify_broken_prev_218() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            _expect_refusal(lambda: verify_chain(d / "neg_broken_prev.ndjson", d / "info"), 218)

    def verify_edited_line_218() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            _expect_refusal(lambda: verify_chain(d / "neg_edited_line.ndjson", d / "info"), 218)

    def late_receipt_225() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            avail = decode_strict((d / "availability.json").read_bytes().strip())
            rep = verify_chain(d / "neg_late_receipt.ndjson", d / "info", availability=avail)
            assert rep["status"] == "ok"
            # The three supplied publication checks plus the Strict baseline
            # whose committed window opened before the receipt (no lookup row).
            assert [row["seq"] for row in rep["ineligible_225"]] == [1, 2, 3, 4]
            assert all(x["code"] == "FFOREST-REF-225" for x in rep["ineligible_225"])

    def fpivot_kat_q40() -> None:
        f_crit, rho_u = compute_rho_upper(1.0, q=40, m=72, alpha=0.05)
        assert abs(f_crit - 0.657551) < 1e-6, f"f_crit={f_crit}"
        assert abs(rho_u - 0.007181) < 1e-6, f"rho_u={rho_u}"

    def fpivot_kat_q50() -> None:
        f_crit, rho_u = compute_rho_upper(1.0, q=50, m=72, alpha=0.05)
        assert abs(f_crit - 0.691187) < 1e-6, f"f_crit={f_crit}"
        assert abs(rho_u - 0.006167) < 1e-6, f"rho_u={rho_u}"

    def rho_hat_form() -> None:
        got = compute_rho_hat(2.0, 72)
        assert abs(got - (1.0 / 73.0)) < 1e-12

    def out_of_span_rate() -> None:
        got = compute_out_of_span_rate([0.2, 1.5, -0.1, -2.0], [1.0, 1.0, 1.0, 1.0])
        assert got == 0.5

    def prop_byte_identical_reencode() -> None:
        rng = Random(0x5EED_0116)
        for _ in range(100):
            num = rng.randint(-50, 50)
            den = rng.randint(1, 50)
            obj = {
                "ratio": format_ratio(num, den),
                "opt": None if rng.random() < 0.5 else rng.randint(-1000, 1000),
                "f": 0.0 if rng.random() < 0.1 else round(rng.uniform(-1e6, 1e6), 4),
                "hex": bytes(rng.randrange(256) for _ in range(16)).hex(),
                "ä_utf8": rng.choice(["plain", "line\nbreak", '"quoted"', "ctrl\x02"]),
                "nested": {"k2": True, "k1": [1, 2, rng.choice([None, False])]},
            }
            b1 = encode_bytes(obj)
            assert encode_bytes(decode_strict(b1)) == b1

    def prop_tamper_localisation() -> None:
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            build_golden_bundle(d)
            lines = (d / "golden.ndjson").read_bytes().splitlines()
            pinned_head = line_digest_hex(lines[-1])
            rng = Random(0x5EED_7A49)
            for k in range(len(lines)):
                ln = bytearray(lines[k])
                # Interior lines (0..len-1) are checked strictly without expected_head;
                # the trailing Receipt line uses expected_head because Ed25519 signature
                # verification is delegated to BD-289 (B3D-WP-03-09).
                head_arg = pinned_head if k == len(lines) - 1 else None
                for _ in range(8):
                    pos = rng.randrange(len(ln))
                    orig = ln[pos]
                    ln[pos] = orig ^ 0x01
                    if ln[pos] == ord("\n"):
                        ln[pos] = orig ^ 0x02
                    p = d / "tamper.ndjson"
                    mod = list(lines)
                    mod[k] = bytes(ln)
                    p.write_bytes(b"\n".join(mod) + b"\n")
                    try:
                        verify_chain(p, d / "info", expected_head=head_arg)
                        raise AssertionError(f"tamper at line {k} pos {pos} was accepted")
                    except RefusalError as exc:
                        assert exc.code == 218
                        m_line = re.search(r"line_(\d+)", exc.locator)
                        if m_line:
                            fail_line = int(m_line.group(1))
                            assert fail_line in (k, k + 1), f"tamper {k} failed at {fail_line}"
                    ln[pos] = orig

    def prop_pivot_monotonicity() -> None:
        for q, m in [(5, 4), (12, 10), (40, 72)]:
            f_crit = f_lower_quantile(0.05, q - 1, q * (m - 1))
            _, r_zero = compute_rho_upper(f_crit * 0.5, q, m)
            _, r_edge = compute_rho_upper(f_crit, q, m)
            assert r_zero == 0.0 and r_edge == 0.0
            prev_r = 0.0
            for step in range(1, 25):
                f_val = f_crit * (1.0 + step * 0.25)
                _, r_cur = compute_rho_upper(f_val, q, m)
                assert r_cur >= prev_r, f"non-monotone at q={q} m={m} f={f_val}"
                prev_r = r_cur

    return {
        "p8_golden_137b": p8_golden_137b,
        "ratio_lowest_terms": ratio_lowest_terms,
        "neg_zero_and_nan": neg_zero_and_nan,
        "blake3_derive_key_vectors": blake3_derive_key_vectors,
        "receipt_manifest_binding": receipt_manifest_binding,
        "status_p_forms": status_p_forms,
        "info_set_is_content_sha256": info_set_is_content_sha256,
        "archive_digest_not_bd115_218": archive_digest_not_bd115_218,
        "archive_truncate_min_m": archive_truncate_min_m,
        "tool_home_bootchain": tool_home_bootchain,
        "ids_from_ids_csv": ids_from_ids_csv,
        "line_digest_context": line_digest_context,
        "seq0_prev_zero": seq0_prev_zero,
        "bootrecord_is_hex": bootrecord_is_hex,
        "bootline_key_order": bootline_key_order,
        "replay_baseline_authors_and_pairing": replay_baseline_authors_and_pairing,
        "append_checks_reused_inputs": append_checks_reused_inputs,
        "baseline_same_batch_same_info": baseline_same_batch_same_info,
        "receipt_binds_head": receipt_binds_head,
        "question_id_context": question_id_context,
        "verify_seq_gap_218": verify_seq_gap_218,
        "verify_broken_prev_218": verify_broken_prev_218,
        "verify_edited_line_218": verify_edited_line_218,
        "late_receipt_225": late_receipt_225,
        "fpivot_kat_q40": fpivot_kat_q40,
        "fpivot_kat_q50": fpivot_kat_q50,
        "rho_hat_form": rho_hat_form,
        "out_of_span_rate": out_of_span_rate,
        "prop_byte_identical_reencode": prop_byte_identical_reencode,
        "prop_tamper_localisation": prop_tamper_localisation,
        "prop_pivot_monotonicity": prop_pivot_monotonicity,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="BD-116 FMT-BOOTCHAIN-1 stdlib registrar")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_st = sub.add_parser("selftest", help="Run one named self-test or 'all'")
    p_st.add_argument("case", nargs="?", default="all")

    p_wg = sub.add_parser("write-goldens", help="Generate deterministic golden bundle")
    p_wg.add_argument("--out", required=True, type=Path)

    p_reg = sub.add_parser("register", help="Register a batch of paired Week-2 price forecasts locally")
    p_reg.add_argument("--chain", required=True, type=Path)
    p_reg.add_argument("--info-dir", type=Path, help="default: info beside the chain")
    p_reg.add_argument("--batch", required=True, type=Path, help="operator batch JSON")
    p_reg.add_argument("--ids-csv", required=True, type=Path)
    p_reg.add_argument("--bd115-receipts", required=True, type=Path)
    p_reg.add_argument("--batch-receipts", type=Path, metavar="DIR",
                       help="check earlier captures and retain this batch's Week-1 array in DIR/<batch>.json")
    p_reg.add_argument("--expected-head", help="pin the digest immediately before this batch")

    p_ver = sub.add_parser("verify", help="Verify an FMT-BOOTCHAIN-1 NDJSON chain")
    p_ver.add_argument("--chain", required=True, type=Path)
    p_ver.add_argument("--info-dir", required=True, type=Path)
    p_ver.add_argument("--availability", type=Path)
    membership = p_ver.add_mutually_exclusive_group()
    membership.add_argument("--bd115-receipts", type=Path)
    membership.add_argument("--batch-receipts", type=Path, metavar="DIR",
                            help="check each batch against its own Week-1 array in DIR/<batch>.json")
    p_ver.add_argument("--ids-csv", type=Path)
    p_ver.add_argument("--expected-head")
    p_ver.add_argument("--require-pairable", action="store_true",
                       help="refuse mismatched questions or scoring rules (FFOREST-REF-224)")

    p_ad = sub.add_parser("archive-drill", help="Run exact F-pivot archive drill")
    p_ad.add_argument("--archive-dir", required=True, type=Path)
    p_ad.add_argument("--ids-csv", required=True, type=Path)
    p_ad.add_argument("--bd115-receipts", required=True, type=Path)
    p_ad.add_argument("--spans-json", type=Path)
    p_ad.add_argument("--out", type=Path)

    p_dp = sub.add_parser("daily-push", help="Commit/push chain and append GitReceive Receipt")
    p_dp.add_argument("--repo", required=True, type=Path)
    p_dp.add_argument("--chain-rel", required=True)
    p_dp.add_argument("--info-dir", type=Path, help="information files (default: info beside the chain)")
    p_dp.add_argument("--batch-receipts", type=Path, metavar="DIR",
                      help="check all batch captures in DIR before contacting the witness")
    p_dp.add_argument("--remote", default="origin")
    p_dp.add_argument("--refname", default="refs/heads/bootchain")
    p_dp.add_argument("--expected-head", help="pin the current local chain digest, including any later batches")
    p_dp.add_argument("--resume-commit", help="collect the token for this full remote commit without pushing")
    p_dp.add_argument("--token-hook", required=True, nargs=argparse.REMAINDER)

    args = parser.parse_args(argv)
    try:
        if args.cmd == "selftest":
            cases = _selftest_cases()
            if args.case == "all":
                for name, fn in cases.items():
                    fn()
                    print(f"ok {name}")
                print(f"selftest result: ok. {len(cases)} passed; 0 failed")
                return 0
            if args.case not in cases:
                print(f"unknown selftest case: {args.case}", file=sys.stderr)
                return 2
            cases[args.case]()
            print(f"ok {args.case}")
            return 0

        if args.cmd == "write-goldens":
            res = build_golden_bundle(args.out)
            print(encode_str(res))
            return 0

        if args.cmd == "register":
            result = register(args.chain, args.info_dir or args.chain.parent / "info",
                              decode_input(args.batch.read_bytes()),
                              parse_ids_csv(_csv_text(args.ids_csv.read_bytes())),
                              read_bd115_receipts(args.bd115_receipts), args.expected_head,
                              batch_receipts=args.batch_receipts)
            print(encode_str(result))
            return 0

        if args.cmd == "verify":
            avail = decode_strict(args.availability.read_bytes().strip()) if args.availability else None
            allowed = read_bd115_receipts(args.bd115_receipts) if args.bd115_receipts else None
            ids_tbl = parse_ids_csv(_csv_text(args.ids_csv.read_bytes())) if args.ids_csv else None
            res = verify_chain(
                args.chain,
                args.info_dir,
                availability=avail,
                allowed_bd115=allowed,
                ids_table=ids_tbl,
                expected_head=args.expected_head,
                require_pairable=args.require_pairable,
                batch_receipts=args.batch_receipts,
            )
            print(encode_str(res))
            return 0

        if args.cmd == "archive-drill":
            allowed = read_bd115_receipts(args.bd115_receipts)
            spans = decode_strict(args.spans_json.read_bytes().strip()) if args.spans_json else {}
            if spans is None:
                raise ref218("bootchain.archive.bad_span", "expected a stream-to-span map")
            res = run_archive_drill_dir(args.archive_dir, args.ids_csv, allowed, constant_spans=spans)
            payload = encode_bytes(res) + b"\n"
            if args.out:
                args.out.parent.mkdir(parents=True, exist_ok=True)
                args.out.write_bytes(payload)
            sys.stdout.buffer.write(payload)
            return 0

        if args.cmd == "daily-push":
            hook_cmd = list(args.token_hook)
            if hook_cmd and hook_cmd[0] == "--":
                hook_cmd = hook_cmd[1:]
            if not hook_cmd:
                raise ref218("bootchain.daily_push.hook", "empty --token-hook command")
            res = daily_push(args.repo, args.chain_rel, args.remote, args.refname, hook_cmd, args.info_dir,
                             expected_head=args.expected_head, resume_commit=args.resume_commit,
                             batch_receipts=args.batch_receipts)
            print(encode_str(res))
            return 0
    except RefusalError as exc:
        print(encode_str(exc.to_dict()), file=sys.stderr)
        return exc.exit_code
    except OSError as exc:
        err = RefusalError(5, 5, "bootchain.io", exc.strerror or "I/O failure")
        print(encode_str(err.to_dict()), file=sys.stderr)
        return err.exit_code
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
