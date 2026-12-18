"""Strict section 30.6 P-8 canonical JSON encoder/decoder and lowest-terms Ratio.

Standard library only; run under `python3 -I` (BD-116, B3D-WP-03-08).
Reproduces the §30.6 137-byte golden verbatim (SHA-256
920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83).
"""

from __future__ import annotations

from dataclasses import dataclass
from decimal import Decimal
from fractions import Fraction
import json
import math
import re
from typing import Any

P8_GOLDEN_SHA256 = (
    "920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83"
)

_RATIO_RE = re.compile(r"^(0|-?[1-9][0-9]*)/([1-9][0-9]*)$")
_NEG_ZERO_RE = re.compile(r"(^|[:,\[\s])-0(?:\.0+)?(?:[eE][+-]?[0-9]+)?(?=[,\]\}\s]|$)")


class RefusalError(Exception):
    """Structured refusal mirroring registries/refusals.toml codes and exit codes."""

    def __init__(self, code: int, exit_code: int, locator: str, detail: str) -> None:
        super().__init__(f"FFOREST-REF-{code} ({locator}): {detail}")
        self.code = code
        self.exit_code = exit_code
        self.locator = locator
        self.detail = detail

    def to_dict(self) -> dict[str, Any]:
        return {
            "code": f"FFOREST-REF-{self.code}",
            "detail": self.detail,
            "exit": self.exit_code,
            "locator": self.locator,
        }


def ref218(locator: str, detail: str) -> RefusalError:
    return RefusalError(218, 8, locator, detail)


def ref239(locator: str, detail: str) -> RefusalError:
    return RefusalError(239, 3, locator, detail)


@dataclass(frozen=True)
class QuotedInt:
    """Explicit 128-bit integer encoded as a canonical base-10 quoted string."""

    value: int


def format_ratio(num: int, den: int) -> str:
    """Format an exact rational in lowest terms as 'num/den' (den >= 1)."""
    if isinstance(num, bool) or isinstance(den, bool) or not isinstance(num, int) or not isinstance(den, int):
        raise ref218("p8.ratio.type", "ratio numerator and denominator must be integers")
    if den == 0:
        raise ref218("p8.ratio.zero_den", "ratio denominator must be non-zero")
    f = Fraction(num, den)
    return f"{f.numerator}/{f.denominator}"


def parse_ratio(raw: Any, locator: str = "p8.ratio") -> Fraction:
    """Strictly parse a lowest-terms 'num/den' string; refuse non-canonical spellings with 218."""
    if not isinstance(raw, str):
        raise ref218(locator, "ratio must be a string")
    m = _RATIO_RE.fullmatch(raw)
    if not m:
        raise ref218(locator, f"non-canonical ratio spelling {raw!r}")
    # Native Ratio stores an i64 numerator and a nonzero u64 denominator.
    if max(len(m.group(1)), len(m.group(2))) > 20:
        raise ref218(locator, "ratio exceeds native storage bounds")
    num = int(m.group(1))
    den = int(m.group(2))
    if not -(1 << 63) <= num < 1 << 63 or den >= 1 << 64:
        raise ref218(locator, "ratio exceeds native storage bounds")
    if num == 0 and den != 1:
        raise ref218(locator, f"zero ratio must be '0/1', got {raw!r}")
    if math.gcd(abs(num), den) != 1:
        raise ref218(locator, f"ratio not in lowest terms: {raw!r}")
    return Fraction(num, den)


def format_es2015_float(x: float) -> str:
    """Format a finite IEEE-754 binary64 using ES2015 / RFC 8785 §3.2.2.3 shortest form."""
    if not math.isfinite(x):
        raise ref218("p8.float.non_finite", f"non-finite float {x!r} forbidden in P-8")
    if x == 0.0:
        return "0"
    sign = "-" if math.copysign(1.0, x) < 0.0 else ""
    ax = abs(x)
    # Python's repr(float) uses David Gay's dtoa (shortest round-trip decimal digits).
    dec = Decimal(repr(ax)).normalize()
    tup = dec.as_tuple()
    digits = "".join(str(d) for d in tup.digits).rstrip("0") or "0"
    k = len(digits)
    # n is the base-10 exponent such that value = 0.<digits> * 10^n
    # repr value = int(tup.digits) * 10^(tup.exponent)
    assert isinstance(tup.exponent, int)
    n = len(tup.digits) + tup.exponent
    if k <= n <= 21:
        return f"{sign}{digits}{'0' * (n - k)}"
    if 0 < n <= 21:
        return f"{sign}{digits[:n]}.{digits[n:]}"
    if -6 < n <= 0:
        return f"{sign}0.{'0' * (-n)}{digits}"
    exp_val = n - 1
    exp_sign = "+" if exp_val >= 0 else "-"
    if k == 1:
        return f"{sign}{digits}e{exp_sign}{abs(exp_val)}"
    return f"{sign}{digits[0]}.{digits[1:]}e{exp_sign}{abs(exp_val)}"


def _escape_p8_string(s: str) -> str:
    out = ['"']
    for ch in s:
        cp = ord(ch)
        if 0xD800 <= cp <= 0xDFFF:
            raise ref218("p8.string.surrogate", "unpaired UTF-16 surrogate forbidden in P-8")
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\b":
            out.append("\\b")
        elif ch == "\f":
            out.append("\\f")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif cp < 0x20:
            out.append(f"\\u{cp:04x}")
        else:
            out.append(ch)
    out.append('"')
    return "".join(out)


def encode_str(value: Any) -> str:
    """Encode a Python value to canonical P-8 JSON text (no trailing LF)."""
    if value is None:
        return "null"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, QuotedInt):
        return _escape_p8_string(str(value.value))
    if isinstance(value, int):
        return str(value)
    if isinstance(value, float):
        return format_es2015_float(value)
    if isinstance(value, str):
        return _escape_p8_string(value)
    if isinstance(value, (bytes, bytearray)):
        return _escape_p8_string(bytes(value).hex())
    if isinstance(value, (list, tuple)):
        return "[" + ",".join(encode_str(item) for item in value) + "]"
    if isinstance(value, dict):
        items: list[tuple[bytes, str, Any]] = []
        seen: set[str] = set()
        for k, v in value.items():
            if not isinstance(k, str):
                raise ref218("p8.object.key_type", "object keys must be str")
            if k in seen:
                raise ref218("p8.object.duplicate_key", f"duplicate key {k!r}")
            seen.add(k)
            try:
                kb = k.encode("utf-8", errors="strict")
            except UnicodeEncodeError as exc:
                raise ref218("p8.object.key_utf8", f"invalid UTF-8 key: {exc}") from exc
            items.append((kb, k, v))
        items.sort(key=lambda t: t[0])
        body = ",".join(f"{_escape_p8_string(k)}:{encode_str(v)}" for _, k, v in items)
        return "{" + body + "}"
    raise ref218("p8.encode.type", f"unsupported P-8 value type: {type(value).__name__}")


def encode_bytes(value: Any) -> bytes:
    """Encode a Python value to canonical UTF-8 P-8 JSON bytes (no BOM, no trailing LF)."""
    text = encode_str(value)
    try:
        return text.encode("utf-8", errors="strict")
    except UnicodeEncodeError as exc:
        raise ref218("p8.encode.utf8", f"invalid UTF-8 output: {exc}") from exc


def _reject_duplicate_keys(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    out: dict[str, Any] = {}
    for k, v in pairs:
        if k in out:
            raise ref218("p8.decode.duplicate_key", f"duplicate key {k!r}")
        out[k] = v
    return out


def _reject_constant(token: str) -> Any:
    raise ref218("p8.decode.constant", f"non-JSON numeric constant {token!r} forbidden in P-8")


def _parse_float_strict(token: str) -> int | float:
    val = float(token)
    if not math.isfinite(val):
        raise ref218("p8.decode.non_finite", f"non-finite float literal {token!r}")
    if val == 0.0 and token.startswith("-"):
        raise ref218("p8.decode.neg_zero", "negative zero literal forbidden in P-8")
    return val


def _parse_int_strict(token: str) -> int:
    if token == "-0":
        raise ref218("p8.decode.neg_zero", "negative zero literal forbidden in P-8")
    return int(token)


def decode_input(raw: bytes) -> Any:
    """Read operator JSON with P-8 number, Unicode and duplicate-key checks."""
    if raw.startswith(b"\xef\xbb\xbf"):
        raise ref218("p8.decode.bom", "UTF-8 BOM forbidden in P-8")
    try:
        text = raw.decode("utf-8", errors="strict")
    except UnicodeDecodeError as exc:
        raise ref218("p8.decode.utf8", f"invalid UTF-8: {exc}") from exc
    try:
        value = json.loads(
            text,
            object_pairs_hook=_reject_duplicate_keys,
            parse_constant=_reject_constant,
            parse_float=_parse_float_strict,
            parse_int=_parse_int_strict,
        )
    except RefusalError:
        raise
    except (json.JSONDecodeError, ValueError) as exc:
        raise ref218("p8.decode.syntax", f"invalid JSON: {exc}") from exc
    _check_no_surrogates(value)
    return value


def decode_strict(raw: bytes) -> Any:
    """Decode UTF-8 bytes as strict P-8 JSON, verifying byte-identical re-encoding (218)."""
    if not raw or raw != raw.strip():
        raise ref218("p8.decode.whitespace", "empty input or surrounding whitespace forbidden")
    value = decode_input(raw)
    reencoded = encode_bytes(value)
    if reencoded != raw:
        raise ref218("p8.decode.noncanonical", "input JSON does not match canonical P-8 bytes")
    return value


def _check_no_surrogates(value: Any) -> None:
    if isinstance(value, str):
        for ch in value:
            if 0xD800 <= ord(ch) <= 0xDFFF:
                raise ref218("p8.decode.surrogate", "unpaired surrogate in decoded string")
    elif isinstance(value, list):
        for item in value:
            _check_no_surrogates(item)
    elif isinstance(value, dict):
        for k, v in value.items():
            _check_no_surrogates(k)
            _check_no_surrogates(v)
