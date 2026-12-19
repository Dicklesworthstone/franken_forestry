"""BD-115 Week-1 raw capture of at-risk federal downloads (FMT-MIRROR-WEEK1-1). Python 3 standard library only.

Run as the `fforest-mirror` OS account, from the repository root:

    python3 -I tools/week1/capture.py --observe-terms SOURCE_ID RELEASE
    python3 -I tools/week1/capture.py --manifest registries/m0_week1_mirror.toml
    python3 -I tools/week1/capture.py --manifest registries/m0_week1_mirror.toml --resume
    python3 -I tools/week1/capture.py --manifest registries/m0_week1_mirror.toml --retry-pending

Observation returns a proposed terms digest for one reviewed selection before activation. It never writes a
release receipt. Exit 5 also covers a terms observation that could not obtain the selected terms (268).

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
import stat
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:  # `python3 -I` does not put the script directory on sys.path
    sys.path.insert(0, HERE)

import fetch  # noqa: E402
import manifest  # noqa: E402
import store  # noqa: E402
import verify as verifier  # noqa: E402

REPO = os.path.dirname(os.path.dirname(HERE))
DEFAULT_CONSUMERS = os.path.join(REPO, "docs", "delivery", "data", "source_consumers.csv")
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


def request_problem(sel, contact):
    if contact is None or contact.user_agent is None:
        publisher = sel.source_id.split(".", 1)[0]
        return f"no declared User-Agent for publisher `{publisher}` in mirror_identity.toml; no request made"
    if not sel.verified:
        return "no Data-Lead verification date on the rationale line for this URL; no request made"
    if not sel.terms_url:
        return "no valid HTTP(S) terms URL recorded on the rationale line; no request made"
    return None


def tool_identity(pin):
    return {"id": store.TOOL, "version": pin.version if pin else None, "binary_sha256": pin.sha256 if pin else None}


def observe_terms(run, st, pin, sel, contacts):
    """Collect only the terms under the same lock and transport policy as normal capture."""
    publisher = sel.source_id.split(".", 1)[0]
    contact = contacts.get(publisher)
    problem = request_problem(sel, contact)
    if problem:
        return run.fail(pending_refusal(problem))
    with tempfile.TemporaryDirectory(dir=st.tmp) as work:
        lo = store.now_us_floor()
        try:
            got = fetch.fetch(pin, sel.terms_url, contact, publisher, fetch.RateLimiter(), work,
                              run.args.stall_timeout, run.args.max_time)
        except fetch.FetchFailure as error:
            reason = f"HTTP {error.http_status}" if error.http_status else "transport failure"
            return run.fail(pending_refusal(f"terms unavailable ({reason})"))
        hi = store.now_us_ceil()
        if not os.path.getsize(got.body_path):
            return run.fail(pending_refusal("empty terms response"))
        digest, size, path = st.put_file(got.body_path, True)
        headers, _, header_path = st.put_bytes(got.header_bytes, True)
        if store.sha256_file(path) != digest or store.sha256_file(header_path) != headers:
            raise ObservationError("stored terms or headers differ from the response")
    run.emit({"source_id": sel.source_id, "release": sel.release, "terms_sha256": digest,
              "body_bytes": size, "headers_sha256": headers, "tool": tool_identity(pin),
              "retrieved": {"lo": lo, "hi": max(lo, hi)}})
    return 0


def capture_row(row, sel, contact, ctx):
    """Capture one row. Return the status and receipt after storing their raw objects."""
    st, pin, limiter, args = ctx["store"], ctx["pin"], ctx["limiter"], ctx["args"]

    def pending(reason, **extra):
        return _status(row, sel, "pending", sel.protected, None, pending_refusal(reason), [], **extra), None

    problem = request_problem(sel, contact)
    if problem:
        return pending(problem)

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


def retained_history(st, row):
    """Preserve completed observations and separately held bodies before replacing status."""
    previous, spath = verifier._load(st.status, row.stem)
    receipt, rpath = verifier._load(st.receipts, row.stem)
    if previous is None:
        if receipt is not None:
            raise ObservationError(f"{spath}: existing receipt has no status")
        return [], []
    error = verifier._status_error(previous, row)
    if error:
        raise ObservationError(f"{spath}: {error}")
    held = verifier.unreceipted_history(previous)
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
        return previous["observations"], held
    if previous["receipt"] is None:
        if receipt is not None:
            # A pre-history outage can leave a prior receipt with no record of
            # where the original terms and object were held. Never guess custody.
            raise ObservationError(f"{rpath}: legacy receipt has no custody record")
        return [], held
    error = verifier.raw_receipt_error(receipt, row.source_id)
    if error:
        raise ObservationError(f"{rpath}: {error}")
    first = observation(receipt, previous["custody"])
    if previous.get("receipt_sha256", first["receipt_sha256"]) != first["receipt_sha256"]:
        raise ObservationError(f"{rpath}: previous receipt digest differs")
    return [first], held


def attach_history(history, status, receipt):
    retained, held = history
    # A terms outage has no receipt. Even a later public copy of the same
    # content cannot stand in for the original object in protected custody.
    digest = status.get("unreceipted_content_sha256")
    if digest and digest not in held:
        held.append(digest)
    if held:
        status["unreceipted_history"] = held
    # Each distinct content-and-terms pair keeps its first complete receipt, including a quarantined
    # observation. A later retrieval time or different HTTP Date alone does not create a new vintage.
    if receipt is not None:
        version = verifier.vintage(receipt)
        if not any(verifier.vintage(r["receipt"]) == version for r in retained):
            retained.append(observation(receipt, status["custody"]))
    status["observations"] = retained
    status["observations_sha256"] = verifier.history_digest(status)


def digest_json(value):
    return store.sha256_bytes(store.p8(value))


def record_exists(directory, stem):
    path = os.path.join(directory, stem + ".json")
    try:
        info = os.lstat(path)
    except FileNotFoundError:
        return False
    if not stat.S_ISREG(info.st_mode):
        raise ObservationError(f"{path}: expected a regular record")
    return True


def record_digest(directory, stem):
    if record_exists(directory, stem):
        return store.sha256_file(os.path.join(directory, stem + ".json"))
    return None


class CaptureProgress:
    """Keep one prepared publication until its successor or the verified summary is installed.

    The first observation of a vintage need not be its current receipt. Preserve the exact
    pair, including this request's timestamps, across either of the two atomic renames.
    """

    name = "capture-progress"

    def __init__(self, st, rows, selection, contacts, pin, args):
        self.st = st
        self.rows = rows
        self.retry = args.retry_pending
        self.targets = [row.stem for row in rows]
        # Bind the parsed request without copying unredacted arguments into the checkpoint.
        requests = []
        for row in rows:
            sel = selection[row.key]
            contact = contacts.get(row.publisher)
            requests.append([row.source_id, row.release, row.url, row.terms_sha256,
                             sel.tier, sel.verified, sel.terms_url, sel.note, sel.rationale,
                             sel.catalog, sel.stream, sel.vintage, sel.state,
                             sorted(args.consumer_holds.get(row.source_id, ())),
                             [contact.user_agent, contact.redirect_hosts, contact.max_requests_per_s]
                             if contact else None])
        self.request = digest_json([requests, tool_identity(pin), self.retry])
        self.records = {r.stem: [record_digest(st.status, r.stem), record_digest(st.receipts, r.stem)]
                        for r in rows}
        if record_exists(st.custody, self.name):
            checkpoint, path = verifier._load(st.custody, self.name)
            saved = checkpoint.get("row") if isinstance(checkpoint, dict) else None
            if (not isinstance(saved, dict) or checkpoint.get("sha256") != digest_json(saved)
                    or not isinstance(saved.get("stem"), str) or not isinstance(saved.get("status"), dict)
                    or not isinstance(saved.get("targets"), list) or not isinstance(saved.get("before"), list)
                    or len(saved["before"]) != 2 or not verifier._digest(saved.get("records"))
                    or "receipt" not in saved or (saved["receipt"] is None) != (saved["status"].get("receipt") is None)):
                raise ObservationError(f"{path}: damaged capture checkpoint")
            self.saved = saved
            # A fresh pass may supersede a published status (as before), but never
            # discard the only copy of a prepared observation.
            if not args.resume:
                current = self.records.get(saved["stem"])
                if not current or current[0] != digest_json(saved["status"]):
                    raise ObservationError("unpublished capture row; use --resume with the original inputs")
        elif args.resume:
            raise ObservationError("no interrupted capture to resume")

    def publish(self, row, status, receipt, *, resume=False):
        stem = row.stem
        current = self.records[stem]
        if not resume:
            prepared = dict(request=self.request, targets=self.targets, stem=stem,
                            before=current, records=digest_json(self.records), status=status, receipt=receipt)
            data = store.p8(dict(row=prepared, sha256=digest_json(prepared)))
            self.st._write(self.st.custody, self.name + ".json", data, 0o400)
        # Publish history first. Leave a previous side receipt alone on a fetch failure.
        status_hash = digest_json(status)
        if current[0] != status_hash:
            self.st.write_status(stem, status)
            current[0] = status_hash
        receipt_hash = digest_json(receipt) if receipt is not None else None
        if receipt_hash is not None and current[1] != receipt_hash:
            self.st.write_receipt(stem, receipt)
            current[1] = receipt_hash

    def resume(self):
        saved = self.saved
        if saved.get("request") != self.request:
            raise ObservationError("capture inputs changed; restore the original manifest, selection, contacts, tool and mode")
        self.targets = saved["targets"]
        targets = [r for r in self.rows if r.stem in self.targets]
        if ([r.stem for r in targets] != self.targets or saved["stem"] not in self.targets
                or (not self.retry and targets != self.rows)):
            raise ObservationError("inconsistent capture targets")
        index = self.targets.index(saved["stem"])
        row = targets[index]
        before = saved["before"]
        status, receipt = saved["status"], saved["receipt"]
        after_status = [digest_json(status), before[1]]
        after = [after_status[0], digest_json(receipt)] if receipt is not None else after_status
        # Accept precisely the three possible interruption points. No missing
        # record outside this pair can be mistaken for an unstarted download.
        prior = dict(self.records)
        prior[row.stem] = before
        if (digest_json(prior) != saved["records"]
                or self.records[row.stem] not in (before, after_status, after)):
            raise ObservationError("stored status or receipt changed since interruption")
        remaining = targets[index + 1:]
        checked = [r for r in self.rows if r not in remaining]
        if self.retry:
            checked.extend(before_repin(self.st, r) for r in remaining)
        todo = [(r, retained_history(self.st, r)) for r in remaining]
        problems = verifier.resume_problems(self.st, checked, saved, () if self.retry else todo)
        if problems:
            return None, problems
        self.publish(row, status, receipt, resume=True)
        return todo, []


def build_summary(counts, problems, pin, consumer_holds):
    pending_rows, held = [], set()
    for status in counts["pending_statuses"]:
        source_id = status["source_id"]
        gates = sorted(set(manifest.dependents_held(source_id)).union(consumer_holds.get(source_id, ())))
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
        "tool": tool_identity(pin),
    }
    return summary


def parse_args(argv):
    p = argparse.ArgumentParser(prog="capture.py", description="BD-115 Week-1 raw capture (no parsing).")
    source = p.add_mutually_exclusive_group(required=True)
    source.add_argument("--manifest", help="registries/m0_week1_mirror.toml")
    source.add_argument("--observe-terms", nargs=2, metavar=("SOURCE_ID", "RELEASE"),
                        help="fetch only this reviewed selection's terms into custody and print their SHA-256")
    p.add_argument("--identity", default=os.path.join(REPO, "registries", "mirror_identity.toml"))
    p.add_argument("--selection", default=os.path.join(REPO, "docs", "delivery", "m0_week1_selection.md"))
    p.add_argument("--stack-lock", default=os.path.join(REPO, "franken-stack.lock"))
    p.add_argument("--root", default=REPO, help="directory holding mirror/ and custody/")
    p.add_argument("--curl", default=None, help="curl binary to use; it must match the FF-ORA-CURL pin")
    p.add_argument("--stall-timeout", type=int, default=60, help="seconds below 1 B/s before a transfer is abandoned")
    p.add_argument("--max-time", type=int, default=None, help="optional total seconds per request")
    p.add_argument("--verify-only", action="store_true", help="re-hash what is stored; fetch nothing")
    p.add_argument("--retry-pending", action="store_true",
                   help="verify a previous pass, then fetch only its pending releases")
    p.add_argument("--resume", action="store_true",
                   help="finish an interrupted capture with the same inputs and --retry-pending setting")
    export = p.add_mutually_exclusive_group()
    export.add_argument("--bootchain-inputs", action="store_true",
                   help="verify only, emitting the current content SHA-256 array for --bd115-receipts on success")
    export.add_argument("--handoff", action="store_true", help="verify and export reviewed release bindings for BD-114")
    p.add_argument("--sources", default=os.path.join(REPO, "registries", "sources.toml"))
    p.add_argument("--resolvers", default=os.path.join(REPO, "registries", "resolvers.toml"))
    p.add_argument("--consumers", help="include the reviewed consumer map in pending holds (required for handoff,"
                                      " which defaults to docs/delivery/data/source_consumers.csv)")
    p.add_argument("--require-expected-issues", action="store_true",
                   help="require the TTPT and LDAF expected-issue rows to be present (B3D-WP-03-37)")
    args = p.parse_args(argv)
    if args.bootchain_inputs or args.handoff:
        args.verify_only = True
    if (args.retry_pending or args.resume) and (args.verify_only or args.observe_terms):
        p.error("--retry-pending and --resume require a capture with --manifest and cannot verify or export only")
    if args.observe_terms and (args.verify_only or args.require_expected_issues):
        p.error("verification, export and expected-issue checks require --manifest")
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
        rows = manifest.load_manifest(args.manifest) if args.manifest is not None else []
        contacts = manifest.load_identity(args.identity)
        selection = manifest.load_selection(args.selection)
        args.consumer_holds = {}
        if args.observe_terms:
            selected = selection.for_terms(*args.observe_terms)
        elif args.handoff:
            consumers = DEFAULT_CONSUMERS if args.consumers is None else args.consumers
            roster = manifest.reconcile(rows, selection, args.sources, args.resolvers, consumers)
            if roster["problems"] or args.manifest_sha != store.sha256_file(args.manifest):
                return run.fail(refusal(218, "ReleaseBindingMismatch", 8, "review the release bindings",
                                        problems=roster["problems"], missing=roster["missing"]))
            args.bindings = roster["bindings"]
        elif args.consumers is not None:
            args.consumer_holds, errors = manifest.consumer_holds(args.consumers)
            for source_id in sorted({row.source_id for row in rows}):
                if "BD-110" not in args.consumer_holds[source_id]:
                    errors.append(f"missing exact consumer holds {source_id}")
            if errors:
                return run.fail(refusal(218, "ReleaseBindingMismatch", 8, "review the consumer map", problems=errors))
    except ValueError as e:
        return run.fail(refusal(218, "RegistryUnreadable", 8, str(e)))
    except manifest.RegistryError as e:
        return run.fail(refusal(e.code, "RegistryRefusal", e.exit_code, str(e)))
    except OSError as e:
        return run.fail(refusal(218, "RegistryUnreadable", 8, f"{e.filename}: {e.strerror}"))
    if not rows and not args.observe_terms:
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
    if not selection.reviewed and (not args.verify_only or args.bootchain_inputs):
        return run.fail(refusal(218, "SelectionUnreviewed", 8,
                                "expected one recorded owner approval with a reference in the selection"))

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
            if args.observe_terms:
                return observe_terms(run, st, pin, selected, contacts)
            return run_locked(run, args, st, rows, selection, contacts, pin)
    except (OSError, store.StoreError) as e:
        return run.fail(refusal(5, "FoundationIoFailure", 5, str(e)))
    except ObservationError as e:
        return run.fail(refusal(218, "DigestMismatch", 8, str(e)))


def matches_selection(status, sel):
    """Both exports require today's verified selection and the recorded storage tier to agree."""
    return (sel.verified is not None and sel.terms_url is not None
            and status.get("tier") == (sel.tier or "UNSET") and status["custody"] == sel.protected)


def before_repin(st, row):
    """Verify a pending terms-change receipt against the pin it actually failed."""
    status, _ = verifier._load(st.status, row.stem)
    if isinstance(status, dict) and status.get("status") == "pending" and status.get("receipt"):
        events = status.get("events")
        if isinstance(events, list) and len(events) == 1 and isinstance(events[0], dict):
            previous = events[0].get("pinned_terms_sha256")
            if verifier._digest(previous) and events[0].get("observed_terms_sha256") == row.terms_sha256:
                # Only the preflight sees this row. Both the fresh fetch and the final
                # verification use the operator's manifest, even on another outage.
                return manifest.Row(row.source_id, row.url, row.release, previous, row.line)
    return row


def retry_rows(st, rows, selection, counts):
    pending = {(s["source_id"], s["release"]) for s in counts["pending_statuses"]}
    retry = []
    for row in rows:
        if row.key in pending:
            # A prior outage can leave a receipt beside a pending status. Check
            # every such history before the first retry can modify the store.
            retry.append((row, retained_history(st, row)))
            continue
        status = st.read_json(st.status, row.stem)
        # A redacted argument cannot establish that the requested URL stayed the same.
        if (not matches_selection(status, selection[row.key]) or not status.get("receipt_sha256")
                or store.redact_argv([row.url])[0] == store.REDACTED):
            raise ObservationError(f"{row.stem}: cannot bind completed receipt to the current selection")
    return retry


def run_locked(run, args, st, rows, selection, contacts, pin):
    retried = None
    resumed = None
    # During a refresh the previous pass can still supply valid receipts for
    # every unfinished row. Do not export that mixture as a completed pass.
    if args.retry_pending and not args.resume and record_exists(st.custody, CaptureProgress.name):
        raise ObservationError("unfinished capture; use --resume before retry")
    if not args.verify_only:
        progress = CaptureProgress(st, rows, selection, contacts, pin, args)
    if args.resume:
        targets, problems = progress.resume()
        if targets is None:
            problem = problems[0]
            return run.fail(refusal(int(problem["code"].split("-")[-1]), problem["name"], 8,
                                    f'{problem["path"]}: {problem["detail"]}', problems=problems))
        resumed = [row for row, _ in targets]
        if args.retry_pending:
            retried = [row for row in rows if row.stem in progress.targets]
    elif args.retry_pending:
        problems, counts = verifier.verify(st, [before_repin(st, row) for row in rows])
        if problems or not counts["identity"]:
            return report(run, st, counts, problems, pin, write=False)
        targets = retry_rows(st, rows, selection, counts)
        if not targets:
            return report(run, st, counts, problems, pin, write=False, retried=[])
        retried = [row for row, _ in targets]
        progress.targets = [row.stem for row in retried]
    elif not args.verify_only:
        targets = ((row, retained_history(st, row)) for row in rows)

    if not args.verify_only:
        ctx = {"store": st, "pin": pin, "limiter": fetch.RateLimiter(), "args": args}
        for row, retained in targets:
            status, receipt = capture_row(row, selection[row.key], contacts.get(row.publisher), ctx)
            attach_history(retained, status, receipt)
            progress.publish(row, status, receipt)

    # 4. Verification pass, summary, exit code.
    problems, counts = verifier.verify(st, rows)
    if args.verify_only and not problems and record_exists(st.custody, CaptureProgress.name):
        raise ObservationError("unfinished capture; use --resume before verification or export")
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
                if not matches_selection(status, selection[row.key]) or not status.get("receipt_sha256"):
                    return run.fail(refusal(218, "ReceiptMismatch", 8, row.stem))
                binding["receipt_sha256"] = status["receipt_sha256"]
        run.out.write(store.p8(dict(manifest_sha256=args.manifest_sha, bindings=args.bindings)).decode() + "\n")
        return 4 if counts["pending"] else 0
    # Export exactly the current receipts checked under this shared lock.
    # Pending or damaged stores retain the usual diagnostics and nonzero exit.
    if args.bootchain_inputs and counts["content_sha256"] is not None:
        for row in rows:
            status = st.read_json(st.status, row.stem)
            if not matches_selection(status, selection[row.key]):
                return run.fail(refusal(218, "ReceiptMismatch", 8, row.stem))
        run.emit(counts["content_sha256"])
        return 0
    return report(run, st, counts, problems, pin, write=not args.verify_only, retried=retried, resumed=resumed)


def report(run, st, counts, problems, pin, *, write, retried=None, resumed=None):
    summary = build_summary(counts, problems, pin, run.args.consumer_holds)
    if retried is not None:
        summary["retried_rows"] = [{"source_id": r.source_id, "release": r.release} for r in retried]
    if resumed is not None:
        summary["resumed_rows"] = [{"source_id": r.source_id, "release": r.release} for r in resumed]
    code = 8 if (problems or not counts["identity"]) else (4 if counts["pending"] else 0)
    summary["exit_code"] = code
    if write and os.path.isdir(st.mirror):
        try:
            st._write(st.mirror, "summary.json", store.p8(summary), 0o444)
            if code != 8:
                os.unlink(os.path.join(st.custody, CaptureProgress.name + ".json"))
        except store.StoreError as e:
            return run.fail(refusal(5, "FoundationIoFailure", 5, str(e)))
    if problems:
        for p in problems:
            run.err.write(f"{p['code']} {p['name']}: {p['path']}: {p['detail']}\n")
    run.emit({"summary": summary})
    return code


if __name__ == "__main__":
    sys.exit(main())
