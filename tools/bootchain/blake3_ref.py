"""Pure-Python BLAKE3-256 vendored from planning/repro/r4_p2_checks.py (BD-116, B3D-WP-03-08).

Includes `derive_key` and self-checks against the official BLAKE3 test vectors
(unkeyed + derive_key across lengths 0, 64, 1024, 1025, 4097) and the
planning/repro/r4_p2_checks.py FMT-CAS-1 known answers before any chain line is written.
Standard library only; run with `python3 -I`.
"""

from __future__ import annotations

from struct import pack, unpack

IV = (
    0x6A09E667,
    0xBB67AE85,
    0x3C6EF372,
    0xA54FF53A,
    0x510E527F,
    0x9B05688C,
    0x1F83D9AB,
    0x5BE0CD19,
)
PERMUTATION = (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)
MASK32 = (1 << 32) - 1
CHUNK_START, CHUNK_END, PARENT, ROOT = 1, 2, 4, 8
DERIVE_CONTEXT, DERIVE_MATERIAL = 32, 64
CAS_CHUNK = 4 * 1024 * 1024

OFFICIAL_DERIVE_CONTEXT = "BLAKE3 2019-12-27 16:29:52 test vectors context"
OFFICIAL_DERIVE_VECTORS: tuple[tuple[int, str], ...] = (
    (0, "2cc39783c223154fea8dfb7c1b1660f2ac2dcbd1c1de8277b0b0dd39b7e50d7d"),
    (64, "a5c4a7053fa86b64746d4bb688d06ad1f02a18fce9afd3e818fefaa7126bf73e"),
    (1024, "7356cd7720d5b66b6d0697eb3177d9f8d73a4a5c5e968896eb6a689684302706"),
    (1025, "effaa245f065fbf82ac186839a249707c3bddf6d3fdda22d1b95a3c970379bcb"),
    (4097, "aca51029626b55fda7117b42a7c211f8c6e9ba4fe5b7a8ca922f34299500ead8"),
)
R4_P2_KNOWN_ANSWERS: tuple[tuple[str, str], ...] = (
    ("blake3_empty", "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"),
    ("blake3_abc", "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"),
    ("cas_0", "299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d"),
    ("cas_1", "a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b"),
)

_VERIFIED = False


def mix(state: list[int], a: int, b: int, c: int, d: int, x: int, y: int) -> None:
    def rotate(word: int, places: int) -> int:
        return (word >> places) | ((word << (32 - places)) & MASK32)

    state[a] = (state[a] + state[b] + x) & MASK32
    state[d] = rotate(state[d] ^ state[a], 16)
    state[c] = (state[c] + state[d]) & MASK32
    state[b] = rotate(state[b] ^ state[c], 12)
    state[a] = (state[a] + state[b] + y) & MASK32
    state[d] = rotate(state[d] ^ state[a], 8)
    state[c] = (state[c] + state[d]) & MASK32
    state[b] = rotate(state[b] ^ state[c], 7)


def compress(
    cv: tuple[int, ...],
    block: tuple[int, ...],
    counter: int,
    length: int,
    flags: int,
) -> tuple[int, ...]:
    state = list(cv) + list(IV[:4]) + [counter & MASK32, counter >> 32, length, flags]
    for _ in range(7):
        for i in range(4):
            mix(state, i, i + 4, i + 8, i + 12, block[i * 2], block[i * 2 + 1])
        for i in range(4):
            mix(
                state,
                i,
                4 + (i + 1) % 4,
                8 + (i + 2) % 4,
                12 + (i + 3) % 4,
                block[8 + i * 2],
                block[9 + i * 2],
            )
        block = tuple(block[i] for i in PERMUTATION)
    return tuple(a ^ b for a, b in zip(state[:8], state[8:]))


def chaining_value(output: tuple) -> tuple[int, ...]:
    return compress(*output)


def blake3(data: bytes, key: tuple[int, ...] = IV, mode: int = 0) -> bytes:
    """Compute unkeyed/mode-parameterized 32-byte BLAKE3 digest."""

    def parent(left: tuple[int, ...], right: tuple[int, ...]) -> tuple:
        return key, left + right, 0, 64, mode | PARENT

    outputs: list[tuple[int, ...]] = []
    last = max(0, (len(data) - 1) // 1024)
    for index in range(last + 1):
        chunk = data[index * 1024 : (index + 1) * 1024]
        cv = key
        tail_at = max(0, (len(chunk) - 1) // 64 * 64)
        for offset in range(0, tail_at, 64):
            start = CHUNK_START if offset == 0 else 0
            cv = compress(
                cv,
                unpack("<16I", chunk[offset : offset + 64]),
                index,
                64,
                mode | start,
            )
        tail = chunk[tail_at:]
        flags = mode | CHUNK_END | (CHUNK_START if tail_at == 0 else 0)
        output = cv, unpack("<16I", tail.ljust(64, b"\0")), index, len(tail), flags
        if index == last:
            break
        complete = index + 1
        while complete % 2 == 0:
            output = parent(outputs.pop(), chaining_value(output))
            complete //= 2
        outputs.append(chaining_value(output))
    for left in reversed(outputs):
        output = parent(left, chaining_value(output))
    cv, block, _, length, flags = output
    return pack("<8I", *compress(cv, block, 0, length, flags | ROOT))


def derive_key(context: str, data: bytes) -> bytes:
    """Compute 32-byte BLAKE3 derive_key(context, data)."""
    key = unpack("<8I", blake3(context.encode("utf-8"), mode=DERIVE_CONTEXT))
    return blake3(data, key, DERIVE_MATERIAL)


def derive_key_hex(context: str, data: bytes) -> str:
    return derive_key(context, data).hex()


def cas_node(level: int, children: list[tuple[int, bytes]]) -> tuple[bytes, tuple[int, bytes]]:
    total = sum(length for length, _ in children)
    body = pack("<BQ", level, total) + b"".join(digest for _, digest in children)
    return body, (total, derive_key("FMT-CAS-1/node", body))


def cas_root(data: bytes) -> bytes:
    children = [
        (len(chunk), derive_key("FMT-CAS-1/leaf", chunk))
        for offset in range(0, len(data), CAS_CHUNK)
        if (chunk := data[offset : offset + CAS_CHUNK])
    ]
    if not children:
        return cas_node(0, [])[1][1]
    level = 1
    while len(children) > 16:
        children = [cas_node(level, children[i : i + 16])[1] for i in range(0, len(children), 16)]
        level += 1
    return cas_node(level, children)[1][1]


def verify_vectors(force: bool = False) -> None:
    """Refuse to run until official BLAKE3 & r4_p2_checks.py vectors match exactly."""
    global _VERIFIED
    if _VERIFIED and not force:
        return
    observed = {
        "blake3_empty": blake3(b"").hex(),
        "blake3_abc": blake3(b"abc").hex(),
        "cas_0": cas_root(b"").hex(),
        "cas_1": cas_root(b"\x00").hex(),
    }
    for name, expected in R4_P2_KNOWN_ANSWERS:
        if observed[name] != expected:
            raise RuntimeError(f"BLAKE3 known-answer mismatch on {name}: {observed[name]} != {expected}")
    for length, expected in OFFICIAL_DERIVE_VECTORS:
        payload = bytes(i % 251 for i in range(length))
        got = derive_key_hex(OFFICIAL_DERIVE_CONTEXT, payload)
        if got != expected:
            raise RuntimeError(f"BLAKE3 derive_key vector len={length} mismatch: {got} != {expected}")
    _VERIFIED = True
