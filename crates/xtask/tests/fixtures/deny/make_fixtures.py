#!/usr/bin/env python3
"""Regenerate the BD-014 binary fixtures (run from the repository root: python3 -I crates/xtask/tests/fixtures/deny/make_fixtures.py).

crates/*.crate: small `.crate`-format archives (gzip over tar, `name-version/` root, mtime 0) in the three tar header
forms the reader must handle: GNU (long names as `L` entries), PAX (`path` records) and plain ustar.
  rider-fixture-0.1.0   root LICENSE = this repository's LICENSE (the shared 73-line MIT + rider), manifest says "MIT"
  rider-shifted-0.1.0   the same LICENSE with one extra line on top (whole-file hash differs; the 51 rider lines match)
  plain-fixture-0.1.0   plain MIT LICENSE
  foo-1.2.0, foo-2.0.1, bar-0.3.0   plain MIT LICENSE (the duplicate pair and its forcer)
inflate/*.gz: one 48 KiB plaintext (seeded) at zlib levels 0 (stored blocks), 1 and 9 (dynamic Huffman), plus a
level-1 member whose header carries FEXTRA, FNAME, FCOMMENT and FHCRC. The test asserts the plaintext SHA-256.
"""
import gzip, hashlib, io, os, pathlib, random, struct, tarfile, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
LICENSE = pathlib.Path(HERE, "../../../../LICENSE").read_bytes()
MIT = b"""MIT License

Copyright (c) 2026 Fixture Authors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED.
"""


def crate(name, version, licence, fmt, manifest_licence="MIT"):
    root = f"{name}-{version}"
    files = [
        ("Cargo.toml", f'[package]\nname = "{name}"\nversion = "{version}"\nlicense = "{manifest_licence}"\n'.encode()),
        ("LICENSE", licence),
        ("src/lib.rs", b"//! fixture\n"),
        ("src/" + "a_long_module_path_that_needs_more_than_one_hundred_bytes_in_total/" * 2 + "mod.rs", b"\n"),
    ]
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=fmt) as t:
        for rel, body in files:
            path = f"{root}/{rel}"
            if fmt == tarfile.USTAR_FORMAT and len(path) > 100 and "/" not in path[-100:]:
                continue
            info = tarfile.TarInfo(path)
            info.size, info.mtime, info.mode = len(body), 0, 0o644
            t.addfile(info, io.BytesIO(body))
    out = os.path.join(HERE, "crates", f"{root}.crate")
    with open(out, "wb") as f:
        f.write(gzip.compress(buf.getvalue(), compresslevel=9, mtime=0))
    print(out, hashlib.sha256(pathlib.Path(out).read_bytes()).hexdigest())


os.makedirs(os.path.join(HERE, "crates"), exist_ok=True)
crate("rider-fixture", "0.1.0", LICENSE, tarfile.GNU_FORMAT)
crate("rider-shifted", "0.1.0", b"Copyright (c) 2026 Another Holder\n" + LICENSE, tarfile.PAX_FORMAT, "MIT OR Apache-2.0")
crate("plain-fixture", "0.1.0", MIT, tarfile.PAX_FORMAT)
for n, v in [("foo", "1.2.0"), ("foo", "2.0.1"), ("bar", "0.3.0")]:
    crate(n, v, MIT, tarfile.USTAR_FORMAT)

rng = random.Random(14)
data = bytearray()
while len(data) < 48 * 1024:
    if data and rng.random() < 0.5:
        d = rng.randint(1, min(len(data), 32768))
        for _ in range(rng.randint(3, 300)):
            data.append(data[-d])
    else:
        data.extend(rng.choice(b"abcdefghijklmnop \n") for _ in range(rng.randint(1, 200)))
data = bytes(data[: 48 * 1024])
os.makedirs(os.path.join(HERE, "inflate"), exist_ok=True)
for level in (0, 1, 9):
    with open(os.path.join(HERE, "inflate", f"level{level}.gz"), "wb") as f:
        f.write(gzip.compress(data, compresslevel=level, mtime=0))
c = zlib.compressobj(1, zlib.DEFLATED, -15)
raw = c.compress(data) + c.flush()
extra = b"XT\x04\x00abcd"
hdr = b"\x1f\x8b\x08" + bytes([4 | 8 | 16 | 2]) + b"\x00\x00\x00\x00\x00\xff"
hdr += struct.pack("<H", len(extra)) + extra + b"data.bin\x00" + b"a comment\x00"
hdr += struct.pack("<H", zlib.crc32(hdr) & 0xFFFF)
with open(os.path.join(HERE, "inflate", "flags.gz"), "wb") as f:
    f.write(hdr + raw + struct.pack("<II", zlib.crc32(data), len(data)))
print("plaintext", len(data), hashlib.sha256(data).hexdigest())
small = gzip.compress(b"Hello, hello, hello, hello!", mtime=0)
print("fixed btype", (small[10] >> 1) & 3, small.hex())
