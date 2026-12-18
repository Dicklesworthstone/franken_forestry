"""Fetching with the pinned FF-ORA `curl`: pin check (526), per-publisher rate cap, allowlisted redirects.

Python 3 standard library only. Response bodies are written by curl straight to a file and never decoded:
no `--compressed`, no `--location`, no `--fail`, and `-q` so no curlrc can change that. Redirects are followed here,
by hand, so that each hop can be checked against the publisher's exact `redirect_hosts`.
"""

import hashlib
import os
import subprocess
import time
from urllib.parse import urlparse

import tomlsubset

REDIRECT_STATUSES = (301, 302, 303, 307, 308)
MAX_HOPS = 5
STACK_LOCK_ROW = "FF-ORA-CURL"


class PinError(Exception):
    """FFOREST-REF-526 OracleToolUnpinned (exit 6)."""

    code = 526
    exit_code = 6


class FetchFailure(Exception):
    """A fetch that ends the row Pending/268. `http_status` is 0 when no response was received."""

    def __init__(self, reason, http_status=0):
        super().__init__(reason)
        self.reason = reason
        self.http_status = http_status


class CurlPin:
    __slots__ = ("path", "version", "sha256")

    def __init__(self, path, version, sha256):
        self.path = path
        self.version = version
        self.sha256 = sha256


def _file_sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _clean_env():
    return {"PATH": "/usr/bin:/bin"}


def _find_curl():
    for d in ("/usr/bin", "/bin", "/opt/homebrew/bin", "/usr/local/bin"):
        p = os.path.join(d, "curl")
        if os.access(p, os.X_OK):
            return p
    return None


def _expected_pin(lock_path):
    """(version, binary_sha256) of the FF-ORA-CURL `[[foundation]]` row in franken-stack.lock, read as typed text."""
    try:
        with open(lock_path, "rb") as f:
            data = f.read()
    except OSError as e:
        raise PinError(f"FFOREST-REF-526 OracleToolUnpinned: cannot read the stack lock {lock_path}: {e.strerror}") from None
    try:
        root = tomlsubset.parse(os.path.basename(lock_path), data)
    except tomlsubset.SubsetViolation as v:
        raise PinError(f"FFOREST-REF-526 OracleToolUnpinned: the stack lock is unreadable ({v})") from None
    found = None
    for key, value, _ in root.entries:
        if key != "foundation" or not isinstance(value, list):
            continue
        for table in value:
            if table.get("id") == STACK_LOCK_ROW:
                if found is not None:
                    raise PinError(f"FFOREST-REF-526 OracleToolUnpinned: duplicate {STACK_LOCK_ROW} row")
                version, digest = table.get("version"), table.get("binary_sha256")
                if not (isinstance(version, str) and isinstance(digest, str) and version and len(digest) == 64):
                    raise PinError(f"FFOREST-REF-526 OracleToolUnpinned: row {STACK_LOCK_ROW} lacks version or binary_sha256")
                found = version, digest
    if found is None:
        raise PinError(f"FFOREST-REF-526 OracleToolUnpinned: no {STACK_LOCK_ROW} row in {lock_path}")
    return found


def resolve_pin(lock_path, curl_path=None):
    """The curl to use, proven equal to its FF-ORA row by version and binary SHA-256, else PinError (526, exit 6)."""
    want_version, want_digest = _expected_pin(lock_path)
    path = curl_path or _find_curl()
    if path is None or not os.access(path, os.X_OK):
        raise PinError("FFOREST-REF-526 OracleToolUnpinned: no curl binary found")
    try:
        digest = _file_sha256(path)
    except OSError as e:
        raise PinError(f"FFOREST-REF-526 OracleToolUnpinned: cannot hash curl: {e.strerror}") from None
    if digest != want_digest:
        raise PinError(f"FFOREST-REF-526 OracleToolUnpinned: curl sha256 {digest} differs from {want_digest}")
    try:
        out = subprocess.run([path, "--version"], capture_output=True, env=_clean_env(), timeout=30, check=False)
    except (OSError, subprocess.SubprocessError) as e:
        raise PinError(f"FFOREST-REF-526 OracleToolUnpinned: curl --version failed: {e}") from None
    first = out.stdout.decode("utf-8", "replace").splitlines()[:1]
    tokens = first[0].split() if first else []
    version = tokens[1] if len(tokens) > 1 and tokens[0] == "curl" else ""
    if version != want_version:
        raise PinError(
            "FFOREST-REF-526 OracleToolUnpinned: curl "
            f"version {version or '?'} sha256 {digest} differs from the {STACK_LOCK_ROW} row "
            f"(version {want_version} sha256 {want_digest})"
        )
    return CurlPin(path, version, digest)


class RateLimiter:
    """At most `rate` requests per second per publisher: the next request starts `1/rate` s after the last ended."""

    def __init__(self, clock=time.monotonic, sleep=time.sleep):
        self._clock = clock
        self._sleep = sleep
        self._last_end = {}

    def wait(self, publisher, rate):
        last = self._last_end.get(publisher)
        if last is not None:
            gap = (1.0 / rate) - (self._clock() - last)
            if gap > 0:
                self._sleep(gap)

    def done(self, publisher):
        self._last_end[publisher] = self._clock()


class Fetched:
    __slots__ = ("http_status", "header_bytes", "body_path", "argv", "hops")

    def __init__(self, http_status, header_bytes, body_path, argv, hops):
        self.http_status = http_status
        self.header_bytes = header_bytes
        self.body_path = body_path
        self.argv = argv
        self.hops = hops


def _scrub(text, url):
    return text.replace(url, "<url>") if url else text


def curl_argv(pin, url, user_agent, stall_s, max_time):
    argv = [
        pin.path, "-q", "--silent", "--show-error",
        "--proto", "=http,https", "--globoff",  # one literal request per rate-limited hop
        "--connect-timeout", "30",
        "--speed-limit", "1", "--speed-time", str(stall_s),
        "--user-agent", user_agent,
        "--dump-header", "headers.bin",
        "--output", "body.bin",
        "--write-out", "%{http_code} %{redirect_url}",
    ]
    if max_time:
        argv += ["--max-time", str(max_time)]
    return argv + ["--", url]


def fetch(pin, url, contact, publisher, limiter, workdir, stall_s=60, max_time=None):
    """Fetch `url` as `contact.user_agent`, following redirects only to `contact.redirect_hosts`.

    Returns Fetched for a final HTTP 200. Every other outcome raises FetchFailure (the row is Pending/268).
    The body file is exactly the bytes curl received; header bytes of every hop are kept in order.
    """
    headers = b""
    first_argv = None
    current = url
    for hop in range(MAX_HOPS + 1):
        hop_dir = os.path.join(workdir, f"hop{hop}")
        os.makedirs(hop_dir, mode=0o700, exist_ok=True)
        argv = curl_argv(pin, current, contact.user_agent, stall_s, max_time)
        first_argv = first_argv or argv
        limiter.wait(publisher, contact.max_requests_per_s)
        try:
            proc = subprocess.run(argv, cwd=hop_dir, capture_output=True, env=_clean_env(), check=False)
        except OSError as e:
            raise FetchFailure(f"curl could not be started: {e.strerror}") from None
        finally:
            limiter.done(publisher)
        if proc.returncode != 0:
            err = proc.stderr.decode("utf-8", "replace").strip().splitlines()[:1]
            raise FetchFailure(f"curl exit {proc.returncode}: {_scrub(err[0] if err else '', current)}")
        out = proc.stdout.decode("ascii", "replace").strip().split(" ", 1)
        try:
            status = int(out[0])
        except ValueError:
            raise FetchFailure("curl reported no HTTP status") from None
        with open(os.path.join(hop_dir, "headers.bin"), "rb") as f:
            headers += f.read()
        if status == 200:
            body = os.path.join(hop_dir, "body.bin")
            if not os.path.exists(body):  # curl writes no file for an empty body
                open(body, "wb").close()
            return Fetched(status, headers, body, first_argv, hop)
        if status in REDIRECT_STATUSES:
            target = out[1].strip() if len(out) > 1 else ""
            if not target:
                raise FetchFailure(f"HTTP {status} without a Location", status)
            parsed = urlparse(target)
            host = (parsed.hostname or "").lower()
            if parsed.scheme not in ("http", "https") or host not in contact.redirect_hosts:
                raise FetchFailure(f"redirect to host `{host}` is not in redirect_hosts; not followed", status)
            if urlparse(current).scheme == "https" and parsed.scheme == "http":
                raise FetchFailure("redirect downgrades https to http; not followed", status)
            current = target
            continue
        raise FetchFailure(f"HTTP {status}", status)
    raise FetchFailure(f"more than {MAX_HOPS} redirects")

