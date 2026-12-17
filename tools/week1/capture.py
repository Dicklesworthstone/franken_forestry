"""BD-115 Week-1 raw capture of at-risk federal downloads (FMT-MIRROR-WEEK1-1). Python 3 standard library only.

Run as the `fforest-mirror` OS account, from the repository root:

    python3 -I tools/week1/capture.py --manifest registries/m0_week1_mirror.toml

Bytes are stored as received, named by their SHA-256. Each status/<source>__<release>.json record
retains the earliest complete receipt for each distinct content/terms pair, in observation order. These are mirror
observation times. Publisher release times require separate evidence. The per-row receipt still describes the current
retrieval when the status references it. A pending fetch leaves the observation history available for verification.
New status records include a checksum of the ordered observations. This detects accidental changes, without
providing independent attestation of retrieval times.

Exit codes: 0 every row captured and verified; 4 degraded (verified, at least one row Pending/268); 5 the tool could not
write custody; 6 FF-ORA curl pin mismatch (526); 7 not the mirror role (330); 8 verification or manifest failure
(218, 267, 527, empty or unreviewed manifest). Never 1.
"""

import argparse
import json
import os
import pwd
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:  # `python3 -I` does not put the script directory on sys.path
    sys.path.insert(0, HERE)

import fetch  # noqa: E402
import manifest  # noqa: E402
import store  # noqa: E402
import verify as verifier  # noqa: E402

REPO = os.path.dirname(os.path.dirname(HERE))
MIRROR_ACCOUNT = "fforest-mirror"
FIX_HINT = "log missed-release event; check KILL-DATA-01/02"
_LOOKUP = object()


def refusal(code, name, exit_code, reason, **extra):
    r = {"code": f"FFOREST-REF-{code}", "name": name, "exit": exit_code, "reason": reason}
    r.update(extra)
    return r


def pending_refusal(reason):
    return refusal(268, "ResolverEndpointUnavailable", 5, reason, retryable=True, fix_hint=FIX_HINT)


def mirror_uid():
    try:
        return pwd.getpwnam(MIRROR_ACCOUNT).pw_uid
    except KeyError:
        return None


class Run:
    def __init__(self, args, out, err):
        self.args = args
        self.out = out
        self.err = err

    def emit(self, obj):
        self.out.write(json.dumps(obj, sort_keys=True, separators=(",", ":")) + "\n")
        self.out.flush()

    def fail(self, r):
        self.err.write(f"{r['code']} {r['name']}: {r['reason']}\n")
        self.emit({"refusal": r})
        return r["exit"]


def _status(row, sel, state, custody, receipt, refusal_rec, events, **extra):
    s = {
        "source_id": row.source_id, "release": row.release, "status": state,
        "tier": sel.tier or "UNSET", "custody": custody,
        "receipt": receipt, "refusal": refusal_rec, "events": events,
    }
    s.update(extra)
    return s


def capture_row(row, sel, contact, ctx):
    """Capture one row. Return the status and receipt after storing their raw objects."""
    st, pin, limiter, args = ctx["store"], ctx["pin"], ctx["limiter"], ctx["args"]

    def pending(reason, **extra):
        return _status(row, sel, "pending", sel.protected, None, pending_refusal(reason), [], **extra), None

    if contact is None or contact.user_agent is None:
        return pending(f"no declared User-Agent for publisher `{row.publisher}` in mirror_identity.toml; no request made")
    if sel.verified is None:
        return pending("no Data-Lead verification date on the rationale line for this URL; no request made")
    if not sel.terms_url:
        return pending("no terms URL recorded on the rationale line; no request made")

    lo = store.now_us_floor()
    work = st.workdir(row.stem)
    try:
        try:
            got = fetch.fetch(pin, row.url, contact, row.publisher, limiter, work, args.stall_timeout, args.max_time)
        except fetch.FetchFailure as f:
            return pending(f.reason, http_status=f.http_status)
        try:
            terms = fetch.fetch(pin, sel.terms_url, contact, row.publisher, limiter, os.path.join(work, "terms"),
                                args.stall_timeout, args.max_time)
        except fetch.FetchFailure as f:
            # Unverified terms make the bytes T3: keep the content in custody, unregistered, and hold the row.
            digest, _, _ = st.put_file(got.body_path, True)
            return pending(f"terms fetch failed: {f.reason}", http_status=f.http_status, unreceipted_content_sha256=digest)

        terms_digest = store.sha256_file(terms.body_path)
        match = terms_digest == row.terms_sha256
        custody = sel.protected or not match
        content_digest, size, _ = st.put_file(got.body_path, custody)
        hi = store.now_us_ceil()
        st.put_file(terms.body_path, custody)
        headers_digest, _, _ = st.put_bytes(got.header_bytes, True)
        receipt = store.build_receipt(row.source_id, got.argv, got.http_status, headers_digest, size,
                                      content_digest, terms_digest, lo, hi)
        receipt_digest = store.sha256_bytes(store.p8(receipt))
        if match:
            return _status(row, sel, "captured", custody, f"{row.stem}.json", None, [], receipt_sha256=receipt_digest), receipt
        event = {
            "kind": "TermsChange", "pinned_terms_sha256": row.terms_sha256, "observed_terms_sha256": terms_digest,
            "snapshot": f"custody/week1/raw/{terms_digest}",
        }
        return _status(row, sel, "pending", True, f"{row.stem}.json",
                       pending_refusal("terms changed since the pin; content held in custody until the owner re-pins terms_sha256"),
                       [event], receipt_sha256=receipt_digest), receipt
    finally:
        shutil.rmtree(work, ignore_errors=True)


class ObservationError(Exception):
    """An existing capture record cannot be used as trustworthy history."""


def observation(receipt, custody):
    return {"receipt": receipt, "custody": custody, "receipt_sha256": store.sha256_bytes(store.p8(receipt))}


def retained_observations(st, row):
    """Migrate older stores before replacing their only copy of the original receipt."""
    previous, spath = verifier._load(st.status, row.stem)
    receipt, rpath = verifier._load(st.receipts, row.stem)
    if previous is None:
        if receipt is not None:
            raise ObservationError(f"{spath}: existing receipt has no status")
        return []
    error = verifier._status_error(previous, row)
    if error:
        raise ObservationError(f"{spath}: {error}")
    versions, error = verifier.history_versions(previous)
    if error:
        raise ObservationError(f"{spath}: {error}")
    if "observations" in previous:
        # The side file can lag the status after interruption or an outage.
        # Its vintage must still be accounted for before we overwrite it.
        if receipt is not None:
            error = verifier.raw_receipt_error(receipt, row.source_id)
            if error:
                raise ObservationError(f"{rpath}: {error}")
            if verifier.vintage(receipt) not in versions:
                raise ObservationError(f"{spath}: previous receipt missing from observation history")
        if previous["receipt"] is not None and not versions:
            raise ObservationError(f"{spath}: missing observation for registered receipt")
        return previous["observations"]
    if previous["receipt"] is None:
        if receipt is not None:
            # A pre-history outage can leave a prior receipt with no record of
            # where the original terms and object were held. Never guess custody.
            raise ObservationError(f"{rpath}: legacy receipt has no custody record")
        return []
    error = verifier.raw_receipt_error(receipt, row.source_id)
    if error:
        raise ObservationError(f"{rpath}: {error}")
    first = observation(receipt, previous["custody"])
    if previous.get("receipt_sha256", first["receipt_sha256"]) != first["receipt_sha256"]:
        raise ObservationError(f"{rpath}: previous receipt digest differs")
    return [first]


def publish_row(st, row, retained, status, receipt):
    # Each distinct content-and-terms pair keeps its first complete receipt, including a quarantined
    # observation. A later retrieval time or different HTTP Date alone does not create a new vintage.
    if receipt is not None:
        version = verifier.vintage(receipt)
        if not any(verifier.vintage(r["receipt"]) == version for r in retained):
            retained.append(observation(receipt, status["custody"]))
    status["observations"] = retained
    status["observations_sha256"] = store.sha256_bytes(store.p8(retained))
    # Publish the self-contained history first. If updating the current receipt is interrupted, a
    # subsequent capture can recover every observed version from status alone.
    st.write_status(row.stem, status)
    if receipt is not None:
        st.write_receipt(row.stem, receipt)


def build_summary(counts, problems, pin):
    pending_rows, held = [], set()
    for status in counts["pending_statuses"]:
        gates = manifest.dependents_held(status["source_id"])
        held.update(gates)
        pending_rows.append({
            "source_id": status["source_id"], "release": status["release"], "refusal": status["refusal"],
            "events": status.get("events", []), "dependents_held": gates,
        })
    summary = {
        "manifest_len": counts["manifest_len"], "captured": counts["captured"], "pending": counts["pending"],
        "identity": {"captured_plus_pending": counts["captured"] + counts["pending"],
                     "manifest_len": counts["manifest_len"], "holds": counts["identity"]},
        "pending_rows": pending_rows, "dependent_gates_held": sorted(held),
        "digest_mismatches": [p for p in problems if p["code"] == "FFOREST-REF-218"],
        "missing_objects": [p for p in problems if p["code"] == "FFOREST-REF-267"],
        "revised_rows": counts["revised_rows"],
        "tool": {"id": store.TOOL, "version": pin.version if pin else None, "binary_sha256": pin.sha256 if pin else None},
    }
    return summary


def parse_args(argv):
    p = argparse.ArgumentParser(prog="capture.py", description="BD-115 Week-1 raw capture (no parsing).")
    p.add_argument("--manifest", required=True, help="registries/m0_week1_mirror.toml")
    p.add_argument("--identity", default=os.path.join(REPO, "registries", "mirror_identity.toml"))
    p.add_argument("--selection", default=os.path.join(REPO, "docs", "delivery", "m0_week1_selection.md"))
    p.add_argument("--stack-lock", default=os.path.join(REPO, "franken-stack.lock"))
    p.add_argument("--root", default=REPO, help="directory holding mirror/ and custody/")
    p.add_argument("--curl", default=None, help="curl binary to use; it must match the FF-ORA-CURL pin")
    p.add_argument("--stall-timeout", type=int, default=60, help="seconds below 1 B/s before a transfer is abandoned")
    p.add_argument("--max-time", type=int, default=None, help="optional total seconds per request")
    p.add_argument("--verify-only", action="store_true", help="re-hash what is stored; fetch nothing")
    export = p.add_mutually_exclusive_group()
    export.add_argument("--bootchain-inputs", action="store_true",
                   help="verify only, emitting the current content SHA-256 array for --bd115-receipts on success")
    export.add_argument("--handoff", action="store_true", help="verify and export reviewed release bindings for BD-114")
    p.add_argument("--sources", default=os.path.join(REPO, "registries", "sources.toml"))
    p.add_argument("--resolvers", default=os.path.join(REPO, "registries", "resolvers.toml"))
    p.add_argument("--consumers", default=os.path.join(REPO, "docs", "delivery", "data", "source_consumers.csv"))
    p.add_argument("--require-expected-issues", action="store_true",
                   help="require the TTPT and LDAF expected-issue rows to be present (B3D-WP-03-37)")
    args = p.parse_args(argv)
    if args.bootchain_inputs or args.handoff:
        args.verify_only = True
    return args


def main(argv=None, *, expected_uid=_LOOKUP, euid=None, stdout=None, stderr=None):
    """Run the capture. `expected_uid` and `euid` exist so tests can inject the role; the CLI has no way to set them."""
    args = parse_args(sys.argv[1:] if argv is None else argv)
    run = Run(args, stdout or sys.stdout, stderr or sys.stderr)

    # 1. Role check: before any file or network I/O. Only the effective uid of the process counts.
    want = mirror_uid() if expected_uid is _LOOKUP else expected_uid
    have = os.geteuid() if euid is None else euid
    if want is None or have != want:
        return run.fail(refusal(330, "RoleRequired", 7,
                                f"this command runs only as the `{MIRROR_ACCOUNT}` OS account; no request made, nothing written"))

    # 2. Registries, selection rationale, expected issues.
    try:
        if args.handoff:
            args.manifest_sha = store.sha256_file(args.manifest)
        rows = manifest.load_manifest(args.manifest)
        contacts = manifest.load_identity(args.identity)
        selection = manifest.load_selection(args.selection)
        if args.handoff:
            roster = manifest.reconcile(rows, selection, args.sources, args.resolvers, args.consumers)
            if roster["problems"] or args.manifest_sha != store.sha256_file(args.manifest):
                return run.fail(refusal(218, "ReleaseBindingMismatch", 8, "review the release bindings",
                                        problems=roster["problems"], missing=roster["missing"]))
            args.bindings = roster["bindings"]
    except ValueError as e:
        return run.fail(refusal(218, "RegistryUnreadable", 8, str(e)))
    except manifest.RegistryError as e:
        return run.fail(refusal(e.code, "RegistryRefusal", e.exit_code, str(e)))
    except OSError as e:
        return run.fail(refusal(218, "RegistryUnreadable", 8, f"{e.filename}: {e.strerror}"))
    if not rows:
        return run.fail(refusal(218, "ManifestEmpty", 8, "the manifest has no [[source]] rows; nothing to capture"))
    missing = manifest.rows_without_rationale(rows, selection)
    if missing:
        names = ", ".join(f"{r.source_id}/{r.release} (manifest line {r.line})" for r in missing)
        return run.fail(refusal(267, "MissingRegisteredArtifact", 8,
                                f"no rationale line in {os.path.basename(args.selection)} for: {names}", rows=[
                                    {"source_id": r.source_id, "release": r.release} for r in missing]))
    issues = manifest.expected_issue_errors(rows, args.require_expected_issues)
    if issues:
        return run.fail(refusal(218, "ExpectedIssuesMissing", 8, "; ".join(issues)))

    st = store.Store(args.root)
    pin = None
    if not args.verify_only:
        # 3. Tool pin, then the tree: no row is fetched before both hold.
        try:
            pin = fetch.resolve_pin(args.stack_lock, args.curl)
        except fetch.PinError as e:
            return run.fail(refusal(526, "OracleToolUnpinned", 6, str(e).split(": ", 1)[-1]))
        try:
            st.ensure_layout()
        except store.StoreError as e:
            return run.fail(refusal(5, "FoundationIoFailure", 5, str(e)))

    try:
        with st.run_lock(exclusive=not args.verify_only):
            return run_locked(run, args, st, rows, selection, contacts, pin)
    except (OSError, store.StoreError) as e:
        return run.fail(refusal(5, "FoundationIoFailure", 5, str(e)))
    except ObservationError as e:
        return run.fail(refusal(218, "DigestMismatch", 8, str(e)))


def run_locked(run, args, st, rows, selection, contacts, pin):
    if not args.verify_only:
        ctx = {"store": st, "pin": pin, "limiter": fetch.RateLimiter(), "args": args}
        for row in rows:
            retained = retained_observations(st, row)
            status, receipt = capture_row(row, selection[row.key], contacts.get(row.publisher), ctx)
            publish_row(st, row, retained, status, receipt)

    # 4. Verification pass, summary, exit code.
    problems, counts = verifier.verify(st, rows)
    if args.handoff and not problems and counts["identity"]:
        by_key = {r.key: r for r in rows}
        for binding in args.bindings:
            row = by_key[binding["publisher"], binding["release"]]
            status = st.read_json(st.status, row.stem)
            binding["status_sha256"] = store.sha256_bytes(store.p8(status))
            if status["status"] == "pending":
                reason = status["refusal"]
                if (reason.get("retryable") is not True or reason.get("exit") != 5
                        or not isinstance(reason.get("reason"), str) or not reason["reason"].strip()):
                    return run.fail(refusal(218, "PendingMismatch", 8, row.stem))
                binding["pending"] = reason["reason"]
            else:
                if len(status.get("observations", [])) > 1:
                    return run.fail(refusal(218, "AmbiguousVintage", 8, row.stem))
                sel = selection[row.key]
                if (not sel.verified or not sel.terms_url or status["tier"] != (sel.tier or "UNSET")
                        or status["custody"] != binding["protected"] or not status.get("receipt_sha256")):
                    return run.fail(refusal(218, "ReceiptMismatch", 8, row.stem))
                binding["receipt_sha256"] = status["receipt_sha256"]
        run.out.write(store.p8(dict(manifest_sha256=args.manifest_sha, bindings=args.bindings)).decode() + "\n")
        return 4 if counts["pending"] else 0
    # Export exactly the current receipts checked under this shared lock.
    # Pending or damaged stores retain the usual diagnostics and nonzero exit.
    if args.bootchain_inputs and counts["content_sha256"] is not None:
        run.emit(counts["content_sha256"])
        return 0
    summary = build_summary(counts, problems, pin)
    code = 8 if (problems or not counts["identity"]) else (4 if counts["pending"] else 0)
    summary["exit_code"] = code
    if not args.verify_only and os.path.isdir(st.mirror):
        try:
            st._write(st.mirror, "summary.json", store.p8(summary), 0o444)
        except store.StoreError as e:
            return run.fail(refusal(5, "FoundationIoFailure", 5, str(e)))
    if problems:
        for p in problems:
            run.err.write(f"{p['code']} {p['name']}: {p['path']}: {p['detail']}\n")
    run.emit({"summary": summary})
    return code


if __name__ == "__main__":
    sys.exit(main())
