"""Content-addressed raw storage, P-8 JSON MirrorReceipts, argv redaction and per-row status records.

Python 3 standard library only. Bytes are stored exactly as received, named by their lowercase SHA-256. T1/T2 bytes
go under `mirror/week1/raw/`; protected bytes (T3, confidential, unknown tier) and every raw header block go under
`custody/week1/raw/` (directory mode 0700). Nothing here parses, decompresses or transforms a stored object.
"""

from contextlib import contextmanager
import fcntl
import hashlib
import json
import os
import re
import shutil
import tempfile
import time

RECEIPT_KEYS = (
    "argv", "body_bytes", "content_sha256", "headers_sha256", "http_status",
    "members", "retrieved", "source_id", "terms_sha256", "tool",
)
REDACTED = "<redacted>"
TOOL = "FF-ORA-CURL"

_CRED_FLAGS = {"-u", "--user", "--proxy-user", "--oauth2-bearer", "-b", "--cookie", "--aws-sigv4"}
_CRED_ELEMENT = re.compile(
    r"(?i)((^|[?&;\s-])(access[_-]?token|token|api[_-]?key|apikey|key|password|passwd|pwd|secret|auth|signature|sig)=)"
    r"|(^\s*(proxy-)?authorization\s*:)|(^\s*(x-api-key|cookie)\s*:)|(\bbearer\s+\S)"
    r"|(://[^/\s@]*:[^/\s@]*@)"
)


class StoreError(Exception):
    """A foundation I/O failure of the tool itself (exit 5)."""


def redact_argv(argv):
    """Replace every element that carries a credential by `<redacted>` (B3D-WP-03-30)."""
    out, hide_next = [], False
    for a in argv:
        if hide_next:
            out.append(REDACTED)
            hide_next = False
        elif a in _CRED_FLAGS:
            out.append(a)
            hide_next = True
        elif _CRED_ELEMENT.search(a):
            out.append(REDACTED)
        else:
            out.append(a)
    return out


def p8(obj):
    """P-8 JSON: keys sorted by raw UTF-8 bytes, compact, UTF-8, no trailing newline."""
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def now_us_floor():
    return time.time_ns() // 1000


def now_us_ceil():
    return -(-time.time_ns() // 1000)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


class Store:
    """The on-disk layout under `root`: mirror/week1/{raw,receipts,status} and custody/week1/{raw,tmp}."""

    def __init__(self, root):
        self.root = root
        self.mirror = os.path.join(root, "mirror", "week1")
        self.custody = os.path.join(root, "custody", "week1")
        self.raw = {False: os.path.join(self.mirror, "raw"), True: os.path.join(self.custody, "raw")}
        self.receipts = os.path.join(self.mirror, "receipts")
        self.status = os.path.join(self.mirror, "status")
        self.tmp = os.path.join(self.custody, "tmp")

    def ensure_layout(self):
        """Create the directories (custody 0700) and prove custody is writable. Raises StoreError."""
        try:
            for d in (os.path.join(self.root, "custody"), self.custody, self.raw[True], self.tmp):
                os.makedirs(d, mode=0o700, exist_ok=True)
                os.chmod(d, 0o700)
            for d in (os.path.join(self.root, "mirror"), self.mirror, self.raw[False], self.receipts, self.status):
                os.makedirs(d, mode=0o755, exist_ok=True)
            with tempfile.TemporaryFile(dir=self.tmp):
                pass
        except OSError as e:
            raise StoreError(f"cannot write the mirror or custody tree under {self.root}: {e.strerror}") from None

    @contextmanager
    def run_lock(self, exclusive):
        """Serialize captures for this store. Verify-only shares the lock and creates no files."""
        try:
            fd = os.open(self.mirror, os.O_RDONLY | os.O_DIRECTORY)
        except FileNotFoundError:
            if exclusive:
                raise
            yield
            return
        try:
            fcntl.flock(fd, fcntl.LOCK_EX if exclusive else fcntl.LOCK_SH)
            yield
        finally:
            os.close(fd)

    def workdir(self, stem):
        path = os.path.join(self.tmp, f"{stem}.{os.getpid()}")
        shutil.rmtree(path, ignore_errors=True)
        os.makedirs(path, mode=0o700)
        return path

    def object_path(self, digest, custody):
        return os.path.join(self.raw[custody], digest)

    def put_file(self, src, custody):
        """Store the file at `src` byte for byte under its SHA-256. Returns (digest, size, path)."""
        digest = sha256_file(src)
        size = os.path.getsize(src)
        return digest, size, self._place(src, digest, custody)

    def put_bytes(self, data, custody):
        digest = sha256_bytes(data)
        tmp = os.path.join(self.tmp, f".put.{os.getpid()}")
        try:
            with open(tmp, "wb") as f:
                f.write(data)
            return digest, len(data), self._place(tmp, digest, custody)
        finally:
            if os.path.exists(tmp):
                os.unlink(tmp)

    def _place(self, src, digest, custody):
        dest = self.object_path(digest, custody)
        try:
            if os.path.exists(dest):
                if sha256_file(dest) != digest:
                    raise StoreError(f"existing object {dest} does not hash to its name")
                return dest
            staged = f"{dest}.part.{os.getpid()}"
            with open(src, "rb") as r, open(staged, "wb") as w:
                shutil.copyfileobj(r, w, 1 << 20)
                w.flush()
                os.fsync(w.fileno())
            os.chmod(staged, 0o400 if custody else 0o444)
            os.replace(staged, dest)
        except OSError as e:
            raise StoreError(f"cannot store {dest}: {e.strerror}") from None
        return dest

    def _write(self, directory, name, data, mode):
        path = os.path.join(directory, name)
        staged = f"{path}.part.{os.getpid()}"
        try:
            with open(staged, "wb") as f:
                f.write(data)
                f.flush()
                os.fsync(f.fileno())
            os.chmod(staged, mode)
            os.replace(staged, path)
        except OSError as e:
            raise StoreError(f"cannot write {path}: {e.strerror}") from None
        return path

    def write_receipt(self, stem, receipt):
        return self._write(self.receipts, f"{stem}.json", p8(receipt), 0o444)

    def write_status(self, stem, status):
        return self._write(self.status, f"{stem}.json", p8(status), 0o444)

    def read_json(self, directory, stem):
        with open(os.path.join(directory, f"{stem}.json"), "rb") as f:
            return json.loads(f.read().decode("utf-8"))


def build_receipt(source_id, argv, http_status, headers_sha256, body_bytes, content_sha256, terms_sha256, lo, hi):
    """The ten MirrorReceipt keys (FMT-DATASRC-1). `members` is empty in Week 1; `retrieved` is TimeSource Mirror."""
    return {
        "source_id": source_id,
        "tool": TOOL,
        "argv": redact_argv(argv),
        "http_status": http_status,
        "headers_sha256": headers_sha256,
        "body_bytes": body_bytes,
        "content_sha256": content_sha256,
        "terms_sha256": terms_sha256,
        "members": [],
        "retrieved": {"lo": lo, "hi": max(lo, hi), "evidence": {"source": "Mirror", "receipt": None}},
    }
