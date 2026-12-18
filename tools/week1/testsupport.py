"""Test support: a local in-process HTTP server and a fixture environment builder.

This is an INTEGRATION TEST of the fetch logic against `http.server` on 127.0.0.1. It is NOT the live capture: no
publisher is contacted and no real dataset or terms page is fetched.
"""

import gzip
import hashlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import capture  # noqa: E402
import fetch  # noqa: E402

TERMS_BODY = b"Fixture terms of use, version 1.\n"
BODY = b"fixture raw bytes: not parsed, not decoded\x00\x01\x02\xff\n"
GZ_BODY = gzip.compress(b"fixture gzip payload that must stay compressed\n", mtime=0)
FIXED_DATE = "Thu, 01 Jan 1970 00:00:00 GMT"


def sha(b):
    return hashlib.sha256(b).hexdigest()


class FixtureServer:
    """Serves `routes` {path: spec}. spec keys: body, status, headers, stall. Logs (monotonic, wall_us, path, UA)."""

    def __init__(self, routes):
        self.routes = dict(routes)
        self.log = []
        self.release = threading.Event()
        outer = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def date_time_string(self, timestamp=None):
                return FIXED_DATE

            def version_string(self):
                return "fixture"

            def log_message(self, *a):
                pass

            def do_GET(self):
                outer.log.append((time.monotonic(), time.time_ns() // 1000, self.path, self.headers.get("User-Agent")))
                spec = outer.routes.get(self.path.split("?")[0])
                if spec is None:
                    spec = {"status": 404, "body": b"not here"}
                if spec.get("stall"):
                    outer.release.wait(30)
                    self.close_connection = True
                    return
                body = spec.get("body", b"")
                self.send_response(spec.get("status", 200))
                for k, v in spec.get("headers", {}).items():
                    self.send_header(k, v)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

        self.httpd = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.httpd.daemon_threads = True
        self.port = self.httpd.server_address[1]
        self.base = f"http://127.0.0.1:{self.port}"
        self.alt_base = f"http://localhost:{self.port}"
        self.thread = threading.Thread(target=self.httpd.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *a):
        self.release.set()
        self.httpd.shutdown()
        self.httpd.server_close()
        self.thread.join(5)

    @property
    def requests(self):
        return len(self.log)


def default_routes():
    return {
        "/data.bin": {"body": BODY},
        "/data.csv.gz": {"body": GZ_BODY, "headers": {"Content-Type": "application/gzip", "Content-Encoding": "gzip"}},
        "/terms.html": {"body": TERMS_BODY},
        "/gone": {"status": 404, "body": b"gone"},
        "/stall": {"stall": True},
    }


def real_curl_pin_lines(digest=None, version=None):
    path = fetch._find_curl()
    out = subprocess.run([path, "--version"], capture_output=True, check=True, timeout=30).stdout.decode().split()
    return (
        "[[foundation]]\n"
        'id = "FF-ORA-CURL"\n'
        f'version = "{version or out[1]}"\n'
        f'binary_sha256 = "{digest or fetch._file_sha256(path)}"\n'
    )


class Env:
    """A scratch tree with manifest, identity, selection, stack lock and an output root."""

    def __init__(self, server):
        base = os.environ.get("BUILD_SSD")
        parent = os.path.join(base, "tmp") if base and os.path.isdir(os.path.join(base, "tmp")) else None
        self.dir = tempfile.mkdtemp(prefix="w1test.", dir=parent)
        self.server = server
        self.root = os.path.join(self.dir, "root")
        os.makedirs(self.root)
        self.manifest = os.path.join(self.dir, "m.toml")
        self.identity = os.path.join(self.dir, "id.toml")
        self.selection = os.path.join(self.dir, "sel.md")
        self.lock = os.path.join(self.dir, "stack.lock")
        with open(self.lock, "w") as f:
            f.write(real_curl_pin_lines())

    def cleanup(self):
        for dirpath, dirs, files in os.walk(self.dir):
            for n in dirs + files:
                try:
                    os.chmod(os.path.join(dirpath, n), 0o700)
                except OSError:
                    pass
        shutil.rmtree(self.dir, ignore_errors=True)

    def write(self, rows, contacts, selection_lines=None):
        """rows: dicts source_id, release, path, [terms_sha, tier, verified, terms_path, rationale, note, url]."""
        man, sel = [], ["# selection\n"]
        if selection_lines is None:
            sel.append("**Owner review: approved** synthetic test only\n")
        for r in rows:
            url = r.get("url") or self.server.base + r["path"]
            terms_sha = r.get("terms_sha") or sha(TERMS_BODY)
            man.append(
                f'[[source]]\nsource_id = "{r["source_id"]}"\nurl = "{url}"\nrelease = "{r["release"]}"\n'
                f'terms_sha256 = "{terms_sha}"\n'
            )
            if selection_lines is None and r.get("rationale", True):
                parts = [f'{r["source_id"]} {r["release"]}']
                if r.get("tier", "T1"):
                    parts.append(f'tier={r.get("tier", "T1")}')
                if r.get("verified", "2026-11-28"):
                    parts.append(f'verified={r.get("verified", "2026-11-28")}')
                if r.get("terms_path", "/terms.html"):
                    parts.append(f'terms={self.server.base}{r.get("terms_path", "/terms.html")}')
                if r.get("note"):
                    parts.append(f'note={r["note"]}')
                parts.append("fixture rationale")
                sel.append("- " + " | ".join(parts) + "\n")
        if selection_lines is not None:
            sel += selection_lines
        ids = []
        for pub, c in contacts.items():
            ids.append("[[contact]]\n" f'publisher = "{pub}"\n')
            if c.get("ua") is not None:
                ids.append(f'user_agent = "{c["ua"]}"\n')
            hosts = ", ".join(f'"{h}"' for h in c.get("hosts", []))
            ids.append(f"redirect_hosts = [{hosts}]\n")
            ids.append(f'max_requests_per_s = {c.get("rate", 1000)}\n\n')
        for path, text in ((self.manifest, "\n".join(man)), (self.selection, "".join(sel)), (self.identity, "".join(ids))):
            with open(path, "w") as f:
                f.write(text)

    def args(self, *extra):
        mode = [] if "--observe-terms" in extra else ["--manifest", self.manifest]
        return [
            *mode, "--identity", self.identity, "--selection", self.selection,
            "--stack-lock", self.lock, "--root", self.root, "--stall-timeout", "2", *extra,
        ]

    def run(self, *extra, expected_uid=None, euid=None):
        out, err = io.StringIO(), io.StringIO()
        code = capture.main(
            self.args(*extra),
            expected_uid=os.geteuid() if expected_uid is None else expected_uid,
            euid=euid, stdout=out, stderr=err,
        )
        lines = [json.loads(x) for x in out.getvalue().splitlines() if x.strip()]
        return code, lines, err.getvalue()

    def tree(self):
        found = []
        for dirpath, _, files in os.walk(self.root):
            for n in files:
                found.append(os.path.relpath(os.path.join(dirpath, n), self.root))
        return sorted(found)

    def receipt(self, source_id, release):
        with open(os.path.join(self.root, "mirror", "week1", "receipts", f"{source_id}__{release}.json"), "rb") as f:
            raw = f.read()
        return raw, json.loads(raw)


class Base(unittest.TestCase):
    def setUp(self):
        self.server = FixtureServer(default_routes())
        self.server.__enter__()
        self.addCleanup(self.server.__exit__)
        self.env = Env(self.server)
        self.addCleanup(self.env.cleanup)

    def contacts(self, *pubs, **kw):
        c = {"ua": "week1-fixture-agent/0 (unit test)", "hosts": [], "rate": 1000}
        c.update(kw)
        return {p: dict(c) for p in pubs}
