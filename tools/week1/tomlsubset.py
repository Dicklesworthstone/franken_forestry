"""§30.6 registry TOML subset reader (Python port of crates/fforest-core/src/registry.rs, BD-028).

Python 3 standard library only. Accepts UTF-8; single-line basic and literal strings; bare and dotted bare keys;
tables; arrays of tables (including subtables of the last element); arrays (multi-line, trailing comma, comments);
decimal i64 integers; finite decimal or exponent floats; booleans; dates only as quoted strings; `#` comments; LF or
CRLF. Everything else is refused with FFOREST-REF-527 RegistryOutsideSubset (exit 8), naming file, line and
construct. Nothing is repaired: input either parses exactly or is refused.

The ok / 527@<line> <Construct> verdict on the shared fixture corpus must equal the Rust reader's
(tools/week1/test_tomlsubset.py reads crates/fforest-core/tests/fixtures/registry/expect.tsv).
"""

REFUSAL_CODE = 527
EXIT_CODE = 8

INLINE_TABLE = "InlineTable"
MULTILINE_STRING = "MultilineString"
DATE_LITERAL = "DateLiteral"
INF = "Inf"
NAN = "Nan"
QUOTED_KEY = "QuotedKey"
DIGIT_SEPARATOR = "DigitSeparator"
NON_DECIMAL_INTEGER = "NonDecimalInteger"
LEADING_PLUS = "LeadingPlus"
DUPLICATE_KEY = "DuplicateKey"
DUPLICATE_TABLE = "DuplicateTable"
ARRAY_TABLE_COLLISION = "ArrayTableCollision"
INVALID_UTF8 = "InvalidUtf8"
OTHER = "Other"

_I64_MIN = -(1 << 63)
_I64_MAX = (1 << 63) - 1


class SubsetViolation(Exception):
    """FFOREST-REF-527: the file, the 1-based line and the construct (`Other` carries a reason in `detail`)."""

    code = REFUSAL_CODE

    def __init__(self, file, line, construct, detail=""):
        self.file = file
        self.line = line
        self.construct = construct
        self.detail = detail
        shown = f"Other({detail})" if construct == OTHER else construct
        super().__init__(
            f"FFOREST-REF-527 RegistryOutsideSubset: {file}:{line}: {shown} "
            "(rewrite in the §30.6 registry subset)"
        )

    def verdict(self):
        """The expect.tsv spelling: `527@<line> <Construct>`."""
        return f"527@{self.line} {self.construct}"


class Table:
    """A table: entries (key, value, line) in source order. A dotted key keeps its dotted spelling.

    An array of tables is one entry whose value is a list of Table. `line` is the header line (0 for the root).
    """

    __slots__ = ("entries", "line")

    def __init__(self, line=0):
        self.entries = []
        self.line = line

    def get(self, key):
        for k, v, _ in self.entries:
            if k == key:
                return v
        return None

    def keys(self):
        return [k for k, _, _ in self.entries]


_VALUE, _DOTTED, _IMPLICIT, _EXPLICIT = "value", "dotted", "implicit", "explicit"
# an array of tables is ("array", element_count)


def parse(file, data):
    """Parse registry bytes. Returns the root Table or raises SubsetViolation."""
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as e:
        line = 1 + data[: e.start].count(b"\n")
        raise SubsetViolation(file, line, INVALID_UTF8) from None
    return _Parser(file, text).run()


def _is_bare(c):
    return ("a" <= c <= "z") or ("A" <= c <= "Z") or ("0" <= c <= "9") or c in "_-"


def _is_digit(c):
    return "0" <= c <= "9"


def _is_ascii_control(c):
    return ord(c) < 32 or ord(c) == 127


def _join(ident, seg):
    return seg if not ident else f"{ident}.{seg}"


class _Refuse(Exception):
    def __init__(self, construct, detail=""):
        super().__init__(construct)
        self.construct = construct
        self.detail = detail


class _Parser:
    def __init__(self, file, text):
        self.file = file
        self.text = text
        self.pos = 0
        self.line = 1
        self.root = Table()
        self.kinds = {}
        self.current = []
        self.current_id = ""

    def err(self, construct, detail=""):
        return SubsetViolation(self.file, self.line, construct, detail)

    def err_at(self, line, construct, detail=""):
        return SubsetViolation(self.file, line, construct, detail)

    def other(self, why):
        return self.err(OTHER, why)

    def peek(self, ahead=0):
        i = self.pos + ahead
        return self.text[i] if i < len(self.text) else None

    def run(self):
        if self.text.startswith("﻿"):
            raise self.other("byte order mark")
        while True:
            self.skip_blank()
            c = self.peek()
            if c is None:
                break
            if c in "\n\r":
                self.newline()
            elif c == "#":
                self.comment()
            elif c == "[":
                self.header()
                self.end_of_line()
            else:
                self.key_value()
                self.end_of_line()
        return self.root

    def skip_blank(self):
        while self.peek() in (" ", "\t"):
            self.pos += 1

    def newline(self):
        c, d = self.peek(), self.peek(1)
        if c == "\n":
            self.pos += 1
        elif c == "\r" and d == "\n":
            self.pos += 2
        else:
            raise self.other("bare carriage return")
        self.line += 1

    def comment(self):
        rest = self.text[self.pos + 1 :]
        end = rest.find("\n")
        if end < 0:
            end = len(rest)
        body = rest[:end]
        if body.endswith("\r"):
            body = body[:-1]
        if any(_is_ascii_control(c) and c != "\t" for c in body):
            raise self.other("control character in comment")
        self.pos += 1 + len(body)

    def end_of_line(self):
        self.skip_blank()
        if self.peek() == "#":
            self.comment()
        c = self.peek()
        if c is None:
            return
        if c in "\n\r":
            self.newline()
            return
        raise self.other("expected end of line")

    def key(self):
        segments = []
        while True:
            self.skip_blank()
            c = self.peek()
            if c in ('"', "'"):
                raise self.err(QUOTED_KEY)
            if c is not None and _is_bare(c):
                start = self.pos
                while self.peek() is not None and _is_bare(self.peek()):
                    self.pos += 1
                segments.append(self.text[start : self.pos])
            else:
                raise self.other("expected a bare key")
            self.skip_blank()
            if self.peek() == ".":
                self.pos += 1
            else:
                return segments

    def header(self):
        line = self.line
        self.pos += 1
        array = self.peek() == "["
        if array:
            self.pos += 1
        segments = self.key()
        if self.peek() != "]":
            raise self.other("expected ] closing the table header")
        self.pos += 1
        if array:
            if self.peek() != "]":
                raise self.other("expected ]] closing the array-of-tables header")
            self.pos += 1
        self.open_table(segments, array, line)

    def table_at(self, nav):
        table = self.root
        for seg in nav:
            v = table.get(seg)
            table = v if isinstance(v, Table) else v[-1]
        return table

    def open_table(self, segments, array, line):
        nav = []
        ident = ""
        for i, segment in enumerate(segments):
            last = i + 1 == len(segments)
            child = _join(ident, segment)
            kind = self.kinds.get(child)
            if kind is None:
                parent = self.table_at(nav)
                if last and array:
                    parent.entries.append((segment, [Table(line)], line))
                    self.kinds[child] = ("array", 1)
                    ident = f"{child}[0]"
                else:
                    parent.entries.append((segment, Table(line), line))
                    self.kinds[child] = _EXPLICIT if last else _IMPLICIT
                    ident = child
            elif kind == _IMPLICIT:
                if last:
                    if array:
                        raise self.err_at(line, ARRAY_TABLE_COLLISION)
                    self.kinds[child] = _EXPLICIT
                ident = child
            elif kind == _EXPLICIT:
                if last:
                    raise self.err_at(line, ARRAY_TABLE_COLLISION if array else DUPLICATE_TABLE)
                ident = child
            elif isinstance(kind, tuple):
                n = kind[1]
                if last:
                    if not array:
                        raise self.err_at(line, ARRAY_TABLE_COLLISION)
                    self.table_at(nav).get(segment).append(Table(line))
                    self.kinds[child] = ("array", n + 1)
                    ident = f"{child}[{n}]"
                else:
                    ident = f"{child}[{n - 1}]"
            elif kind == _DOTTED:
                raise self.err_at(line, OTHER, "table header reaches into a table made by dotted keys")
            else:
                raise self.err_at(line, ARRAY_TABLE_COLLISION if (last and array) else DUPLICATE_TABLE)
            nav.append(segment)
        self.current = nav
        self.current_id = ident

    def key_value(self):
        line = self.line
        segments = self.key()
        if self.peek() != "=":
            raise self.other("expected = after the key")
        self.pos += 1
        self.skip_blank()
        value = self.value()
        ident = self.current_id
        for i, segment in enumerate(segments):
            last = i + 1 == len(segments)
            child = _join(ident, segment)
            kind = self.kinds.get(child)
            if kind is None:
                self.kinds[child] = _VALUE if last else _DOTTED
            elif kind == _DOTTED and not last:
                pass
            else:
                raise self.err_at(line, DUPLICATE_KEY)
            ident = child
        self.table_at(self.current).entries.append((".".join(segments), value, line))

    def value(self):
        c = self.peek()
        if c == '"':
            return self.basic_string()
        if c == "'":
            return self.literal_string()
        if c == "[":
            return self.array()
        if c == "{":
            raise self.err(INLINE_TABLE)
        if c is not None:
            return self.scalar()
        raise self.other("expected a value")

    def basic_string(self):
        text = self.text
        if text.startswith('"""', self.pos):
            raise self.err(MULTILINE_STRING)
        i = self.pos + 1
        out = []
        n = len(text)
        simple = {"b": "\b", "t": "\t", "n": "\n", "f": "\f", "r": "\r", '"': '"', "\\": "\\"}
        while i < n:
            c = text[i]
            if c == '"':
                self.pos = i + 1
                return "".join(out)
            if c == "\\":
                i += 1
                if i >= n:
                    raise self.other("unterminated string")
                e = text[i]
                if e in simple:
                    out.append(simple[e])
                elif e in "uU":
                    width = 4 if e == "u" else 8
                    hexs = text[i + 1 : i + 1 + width]
                    if len(hexs) < width:
                        raise self.other("short unicode escape")
                    if not all(h in "0123456789abcdefABCDEF" for h in hexs):
                        raise self.other("invalid unicode escape")
                    cp = int(hexs, 16)
                    if cp > 0x10FFFF or 0xD800 <= cp <= 0xDFFF:
                        raise self.other("invalid unicode escape")
                    out.append(chr(cp))
                    i += width
                else:
                    raise self.other("invalid escape")
            elif c == "\n":
                raise self.other("unterminated string")
            elif _is_ascii_control(c) and c != "\t":
                raise self.other("unescaped control character")
            else:
                out.append(c)
            i += 1
        raise self.other("unterminated string")

    def literal_string(self):
        text = self.text
        if text.startswith("'''", self.pos):
            raise self.err(MULTILINE_STRING)
        i = self.pos + 1
        n = len(text)
        while i < n:
            c = text[i]
            if c == "'":
                s = text[self.pos + 1 : i]
                self.pos = i + 1
                return s
            if c == "\n":
                raise self.other("unterminated string")
            if _is_ascii_control(c) and c != "\t":
                raise self.other("unescaped control character")
            i += 1
        raise self.other("unterminated string")

    def array(self):
        self.pos += 1
        items = []
        while True:
            self.skip_array_space()
            if self.peek() == "]":
                self.pos += 1
                return items
            items.append(self.value())
            self.skip_array_space()
            c = self.peek()
            if c == ",":
                self.pos += 1
            elif c == "]":
                self.pos += 1
                return items
            else:
                raise self.other("expected , or ] in an array")

    def skip_array_space(self):
        while True:
            self.skip_blank()
            c = self.peek()
            if c is not None and c in "\n\r":
                self.newline()
            elif c == "#":
                self.comment()
            else:
                return

    def scalar(self):
        start = self.pos
        while self.peek() is not None and self.peek() not in " \t\r\n,]#":
            self.pos += 1
        try:
            return _classify(self.text[start : self.pos])
        except _Refuse as r:
            raise self.err(r.construct, r.detail) from None


def _classify(token):
    if token == "true":
        return True
    if token == "false":
        return False
    if token == "":
        raise _Refuse(OTHER, "expected a value")
    sign = None
    body = token
    if token[0] in "+-":
        sign, body = token[0], token[1:]
    if body == "inf":
        raise _Refuse(INF)
    if body == "nan":
        raise _Refuse(NAN)
    if sign is None and _is_date_or_time(body):
        raise _Refuse(DATE_LITERAL)
    if not body[:1] or not _is_digit(body[0]):
        raise _Refuse(OTHER, f"invalid value `{token}`")
    if sign == "+":
        raise _Refuse(LEADING_PLUS)
    if len(body) > 1 and body[0] == "0" and body[1] in "xob":
        raise _Refuse(NON_DECIMAL_INTEGER)
    if "_" in body:
        raise _Refuse(DIGIT_SEPARATOR)
    if all(_is_digit(c) for c in body):
        if len(body) > 1 and body[0] == "0":
            raise _Refuse(OTHER, "integer with a leading zero")
        v = int(token)
        if not _I64_MIN <= v <= _I64_MAX:
            raise _Refuse(OTHER, "integer outside the i64 range")
        return v
    if _is_float_syntax(body):
        f = float(token)
        mantissa = body.replace("E", "e").split("e")[0]
        underflow = f == 0.0 and any(c in "123456789" for c in mantissa)
        if f in (float("inf"), float("-inf")) or underflow:
            raise _Refuse(OTHER, "float outside the f64 range")
        return f
    raise _Refuse(OTHER, f"invalid value `{token}`")


def _digits(s, a, b):
    seg = s[a:b]
    return len(seg) == b - a and all(_is_digit(c) for c in seg)


def _is_date_or_time(s):
    date = _digits(s, 0, 4) and s[4:5] == "-" and _digits(s, 5, 7) and s[7:8] == "-" and _digits(s, 8, 10)
    time = _digits(s, 0, 2) and s[2:3] == ":" and _digits(s, 3, 5)
    return date or time


def _is_float_syntax(s):
    i = 0
    n = len(s)
    while i < n and _is_digit(s[i]):
        i += 1
    if i == 0 or (i > 1 and s[0] == "0"):
        return False
    frac_or_exp = False
    if i < n and s[i] == ".":
        start = i + 1
        i = start
        while i < n and _is_digit(s[i]):
            i += 1
        if i == start:
            return False
        frac_or_exp = True
    if i < n and s[i] in "eE":
        i += 1
        if i < n and s[i] in "+-":
            i += 1
        start = i
        while i < n and _is_digit(s[i]):
            i += 1
        if i == start:
            return False
        frac_or_exp = True
    return frac_or_exp and i == n


def verdict(file, data):
    """`ok` or `527@<line> <Construct>`, the expect.tsv spelling."""
    try:
        parse(file, data)
    except SubsetViolation as v:
        return v.verdict()
    return "ok"
