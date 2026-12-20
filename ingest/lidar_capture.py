"""A bounded, resumable reader for public USGS Entwine tiles.

An immutable row contains one complete GET, the original bytes and SHA-256.
Only the calling thread writes the SQLite cache. Analysis opens it read-only.
"""
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import shutil
import sqlite3
import threading
import time

ORIGIN = "https://usgs-lidar-public.s3.amazonaws.com/"
KEY = re.compile(r"[A-Za-z0-9_]+/(?:ept\.json|ept-sources/manifest\.json|"
                 r"ept-hierarchy/\d+-\d+-\d+-\d+\.json|ept-data/\d+-\d+-\d+-\d+\.laz)")
LOCAL = threading.local()


def download(key):
    import requests

    if KEY.fullmatch(key) is None:
        raise ValueError("Invalid public tile path")
    if not hasattr(LOCAL, "http"):
        LOCAL.http = requests.Session()
    url = ORIGIN + key
    limit = (64 if key.endswith(".laz") else 16) * 1024 * 1024
    for attempt in range(5):
        try:
            with LOCAL.http.get(url, stream=True, timeout=(15, 60), allow_redirects=False,
                                headers={"Accept-Encoding": "identity"}) as response:
                if response.status_code not in (408, 429) and 300 <= response.status_code < 500:
                    raise ValueError(f"{response.status_code} from {url}")
                response.raise_for_status()
                if response.status_code != 200 or response.headers.get("Content-Encoding", "identity") != "identity":
                    raise ValueError(f"Unexpected object response {url}")
                body = bytearray()
                for block in response.iter_content(65536):
                    if len(body) + len(block) > limit:
                        raise ValueError(f"Object too large {key}")
                    body.extend(block)
                if len(body) != int(response.headers.get("Content-Length", len(body))):
                    raise OSError(f"Incomplete object {key}")
                if key.endswith(".laz"):
                    if body[:4] != b"LASF":
                        raise ValueError(f"Not LAS data {key}")
                elif not isinstance(json.loads(body), list if key.endswith("/manifest.json") else dict):
                    raise ValueError(f"Unexpected JSON type {key}")
                return (key, url, datetime.now(timezone.utc).isoformat(), len(body),
                        hashlib.sha256(body).hexdigest(), bytes(body))
        except (requests.RequestException, OSError):
            if attempt == 4:
                raise
            time.sleep(2 ** attempt)


class Source:
    """Keep downloads, index and SQLite temporary files beside the analysis."""
    def __init__(self, root, *, writable=False):
        self.root = Path(root).resolve(strict=True)
        self.writable = writable
        uri = (self.root / "pointclouds.sqlite").as_uri()
        mode = "rwc" if writable else "ro"
        self.db = sqlite3.connect(uri + "?mode=" + mode, uri=True, timeout=60)
        self.db.execute("pragma temp_store=memory")
        self.db.execute("pragma cache_size=-65536")
        if writable:
            self.db.execute("pragma journal_mode=WAL")
            self.db.execute("pragma synchronous=FULL")
            self.db.execute("""
                create table if not exists objects(
                    key text primary key, url text not null, retrieved text not null,
                    bytes integer not null, sha256 text not null, body blob not null,
                    check(bytes = length(body))
                )
            """)

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.db.close()

    def fetch(self, keys, *, workers=6):
        if not self.writable:
            raise ValueError("Offline mode")
        if not 1 <= workers <= 12:
            raise ValueError("Expected one to twelve workers")
        pending = [k for k in dict.fromkeys(keys) if not self.db.execute(
            "select 1 from objects where key=?", (k,)).fetchone()]
        batch = 4 * workers
        downloaded = 0
        failures = []
        with ThreadPoolExecutor(max_workers=workers) as pool:
            for i in range(0, len(pending), batch):
                if shutil.disk_usage(self.root).free < 64 * 1024 ** 3:
                    raise OSError("Insufficient data-disk reserve")
                jobs = {k: pool.submit(download, k) for k in pending[i:i+batch]}
                with self.db:
                    for key, future in jobs.items():
                        try:
                            row = future.result()
                        except (OSError, ValueError) as error:
                            failures.append((key, str(error)))
                            print("unavailable", key, str(error)[:160], flush=True)
                            continue
                        self.db.execute("insert into objects values(?,?,?,?,?,?)", row)
                        downloaded += row[3]
                if i % (batch * 10) == 0 or i + batch >= len(pending):
                    print("objects", min(len(pending), i+batch), "/", len(pending),
                          "bytes", downloaded, "failures", len(failures), flush=True)
                if len(failures) >= 15:
                    break
        if failures:
            raise OSError(f"Failed to retrieve {len(failures)} objects. First failure {failures[0]}")

    def read(self, key):
        row = self.db.execute("select url,bytes,sha256,body from objects where key=?", (key,)).fetchone()
        if not row:
            raise KeyError(key)
        url, size, digest, body = row
        if (url != ORIGIN + key or size != len(body)
                or hashlib.sha256(body).hexdigest() != digest):
            raise ValueError(f"Changed bytes for {key}")
        return body

    def get_json(self, key):
        return json.loads(self.read(key))
