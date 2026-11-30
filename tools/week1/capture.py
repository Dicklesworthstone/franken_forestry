"""BD-115 Week-1 raw capture of at-risk federal downloads (FMT-MIRROR-WEEK1-1). Python 3 standard library only.

Run as the `fforest-mirror` OS account, from the repository root:

    python3 -I tools/week1/capture.py --manifest registries/m0_week1_mirror.toml

Nothing is parsed, decompressed or transformed: bytes are stored as received, named by their SHA-256.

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
    """Capture one row. Returns its status record; writes receipt and objects as a side effect."""
    st, pin, limiter, args = ctx["store"], ctx["pin"], ctx["limiter"], ctx["args"]

    def pending(reason, **extra):
        return _status(row, sel, "pending", sel.protected, None, pending_refusal(reason), [], **extra)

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
        st.write_receipt(row.stem, receipt)
        if match:
            return _status(row, sel, "captured", custody, f"{row.stem}.json", None, [])
        event = {
            "kind": "TermsChange", "pinned_terms_sha256": row.terms_sha256, "observed_terms_sha256": terms_digest,
            "snapshot": f"custody/week1/raw/{terms_digest}",
        }
        return _status(row, sel, "pending", True, f"{row.stem}.json",
                       pending_refusal("terms changed since the pin; content held in custody until the owner re-pins terms_sha256"),
                       [event])
    finally:
        shutil.rmtree(work, ignore_errors=True)


def build_summary(st, rows, counts, problems, pin):
    pending_rows, held = [], set()
    for row in rows:
        status, _ = verifier._load(st.status, row.stem)
        if isinstance(status, dict) and status.get("status") == "pending":
            gates = manifest.dependents_held(row.source_id)
            held.update(gates)
            pending_rows.append({
                "source_id": row.source_id, "release": row.release, "refusal": status["refusal"],
                "events": status.get("events", []), "dependents_held": gates,
            })
    summary = {
        "manifest_len": counts["manifest_len"], "captured": counts["captured"], "pending": counts["pending"],
        "identity": {"captured_plus_pending": counts["captured"] + counts["pending"],
                     "manifest_len": counts["manifest_len"], "holds": counts["identity"]},
        "pending_rows": pending_rows, "dependent_gates_held": sorted(held),
        "digest_mismatches": [p for p in problems if p["code"] == "FFOREST-REF-218"],
        "missing_objects": [p for p in problems if p["code"] == "FFOREST-REF-267"],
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
    p.add_argument("--require-expected-issues", action="store_true",
                   help="require the TTPT and LDAF expected-issue rows to be present (B3D-WP-03-37)")
    return p.parse_args(argv)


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
        rows = manifest.load_manifest(args.manifest)
        contacts = manifest.load_identity(args.identity)
    except manifest.RegistryError as e:
        return run.fail(refusal(e.code, "RegistryRefusal", e.exit_code, str(e)))
    except OSError as e:
        return run.fail(refusal(218, "RegistryUnreadable", 8, f"{e.filename}: {e.strerror}"))
    if not rows:
        return run.fail(refusal(218, "ManifestEmpty", 8, "the manifest has no [[source]] rows; nothing to capture"))
    selection = manifest.load_selection(args.selection)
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
        ctx = {"store": st, "pin": pin, "limiter": fetch.RateLimiter(), "args": args}
        try:
            for row in rows:
                status = capture_row(row, selection[row.key], contacts.get(row.publisher), ctx)
                st.write_status(row.stem, status)
        except store.StoreError as e:
            return run.fail(refusal(5, "FoundationIoFailure", 5, str(e)))

    # 4. Verification pass, summary, exit code.
    problems, counts = verifier.verify(st, rows)
    summary = build_summary(st, rows, counts, problems, pin)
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
