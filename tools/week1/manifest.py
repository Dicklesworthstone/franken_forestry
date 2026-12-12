"""FMT-MIRROR-WEEK1-1 manifest, FMT-MIRROR-ID-1 contacts and the Data Lead's selection rationale file.

Python 3 standard library only. Every TOML file is read with the §30.6 subset reader (tomlsubset); a construct
outside the subset is FFOREST-REF-527 (exit 8). Structural errors (duplicate (source_id, release), a fifth key, a
terms_sha256 that is not 64 lowercase hex) are FFOREST-REF-218 (exit 8), naming file, line and key.
"""

import os
import re

import tomlsubset

EXIT_VERIFICATION = 8
ROW_KEYS = ("source_id", "url", "release", "terms_sha256")
CONTACT_KEYS = ("publisher", "user_agent", "redirect_hosts", "max_requests_per_s")
_HEX64 = re.compile(r"^[0-9a-f]{64}$")
_SOURCE_ID = re.compile(r"^[a-z0-9][a-z0-9_-]*(\.[a-z0-9][a-z0-9_-]*){1,2}$")
_RELEASE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")
_DATE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
TIERS = ("T1", "T2", "T3", "PROTECTED")


class RegistryError(Exception):
    """A refusal with its FFOREST-REF code and exit code."""

    def __init__(self, code, message, exit_code=EXIT_VERIFICATION):
        super().__init__(f"FFOREST-REF-{code}: {message}")
        self.code = code
        self.exit_code = exit_code


def _read(path):
    with open(path, "rb") as f:
        return f.read()


def _parse_file(path):
    try:
        return tomlsubset.parse(os.path.basename(path), _read(path))
    except tomlsubset.SubsetViolation as v:
        raise RegistryError(527, str(v).split(": ", 1)[1]) from None


# ---------------------------------------------------------------- manifest


class Row:
    __slots__ = ("source_id", "url", "release", "terms_sha256", "line")

    def __init__(self, source_id, url, release, terms_sha256, line):
        self.source_id = source_id
        self.url = url
        self.release = release
        self.terms_sha256 = terms_sha256
        self.line = line

    @property
    def key(self):
        return (self.source_id, self.release)

    @property
    def publisher(self):
        return self.source_id.split(".", 1)[0]

    @property
    def stem(self):
        return f"{self.source_id}__{self.release}"


def load_manifest(path):
    """Rows of a FMT-MIRROR-WEEK1-1 file, in file order. Raises RegistryError (527 or 218)."""
    name = os.path.basename(path)
    root = _parse_file(path)
    rows, seen, stems = [], {}, {}
    for key, value, line in root.entries:
        if key != "source":
            raise RegistryError(218, f"{name}:{line}: key or table `{key}` is not allowed (only [[source]] rows)")
        if not isinstance(value, list) or not all(isinstance(t, tomlsubset.Table) for t in value):
            raise RegistryError(218, f"{name}:{line}: `source` must be an array of tables")
        for table in value:
            row = _row(name, table, seen)
            # Both components can contain "__". Distinct logical keys can
            # therefore address the same receipt and status on disk.
            if row.stem in stems:
                raise RegistryError(218, f"{name}: releases at lines {stems[row.stem]} and {row.line} "
                                         f"share storage name {row.stem}")
            stems[row.stem] = row.line
            rows.append(row)
    return rows


def _row(name, table, seen):
    line = table.line
    got = {}
    for k, v, kline in table.entries:
        if k not in ROW_KEYS:
            raise RegistryError(218, f"{name}:{kline}: unknown key `{k}` (the four keys are {', '.join(ROW_KEYS)})")
        if not isinstance(v, str):
            raise RegistryError(218, f"{name}:{kline}: key `{k}` must be a string")
        got[k] = (v, kline)
    for k in ROW_KEYS:
        if k not in got:
            raise RegistryError(218, f"{name}:{line}: row is missing key `{k}`")
    sid, rel, url = got["source_id"][0], got["release"][0], got["url"][0]
    terms = got["terms_sha256"][0]
    if not _SOURCE_ID.match(sid):
        raise RegistryError(218, f"{name}:{got['source_id'][1]}: source_id `{sid}` is not <publisher>.<series>[.<region>]")
    if not _RELEASE.match(rel):
        raise RegistryError(218, f"{name}:{got['release'][1]}: release `{rel}` has characters outside [A-Za-z0-9._-]")
    if not (url.startswith("https://") or url.startswith("http://")):
        raise RegistryError(218, f"{name}:{got['url'][1]}: url must be http(s)")
    if not _HEX64.match(terms):
        raise RegistryError(218, f"{name}:{got['terms_sha256'][1]}: terms_sha256 must be 64 lowercase hex")
    key = (sid, rel)
    if key in seen:
        raise RegistryError(218, f"{name}: duplicate (source_id, release) {key} at lines {seen[key]} and {line}")
    seen[key] = line
    return Row(sid, url, rel, terms, line)


# ---------------------------------------------------------------- expected issues (B3D-WP-03-37)

TTPT_PREFIX = "tamu.ttpt"
LDAF_ID = "ldaf.quarterly"
LDAF_REQUIRED = ("2026-Q1", "2026-Q2")


def expected_issue_errors(rows, require_present=False):
    """Problems with the Data Lead's expected issues: at least two TTPT issue rows, and LDAF Q1 and Q2 2026.

    With require_present false the check applies to a family only once the manifest lists any row of it.
    """
    errors = []
    ttpt = {r.release for r in rows if r.source_id.startswith(TTPT_PREFIX)}
    ldaf = {r.release for r in rows if r.source_id == LDAF_ID}
    if (ttpt or require_present) and len(ttpt) < 2:
        errors.append(f"expected at least 2 TTPT issue rows ({TTPT_PREFIX}.*), found {len(ttpt)}")
    if ldaf or require_present:
        for q in LDAF_REQUIRED:
            if q not in ldaf:
                errors.append(f"expected LDAF row {LDAF_ID} release {q}")
    return errors


# ---------------------------------------------------------------- identity (FMT-MIRROR-ID-1)


class Contact:
    __slots__ = ("publisher", "user_agent", "redirect_hosts", "max_requests_per_s")

    def __init__(self, publisher, user_agent, redirect_hosts, max_requests_per_s):
        self.publisher = publisher
        self.user_agent = user_agent
        self.redirect_hosts = redirect_hosts
        self.max_requests_per_s = max_requests_per_s


def load_identity(path):
    """publisher -> Contact. user_agent is None when the owner has not set it (key absent or empty)."""
    name = os.path.basename(path)
    root = _parse_file(path)
    contacts = {}
    for key, value, line in root.entries:
        if key != "contact":
            raise RegistryError(218, f"{name}:{line}: key `{key}` is not allowed (only [[contact]] rows)")
        for table in value:
            got = {}
            for k, v, kline in table.entries:
                if k not in CONTACT_KEYS:
                    raise RegistryError(218, f"{name}:{kline}: unknown key `{k}`")
                got[k] = (v, kline)
            if "publisher" not in got or not isinstance(got["publisher"][0], str):
                raise RegistryError(218, f"{name}:{table.line}: contact needs a string `publisher`")
            pub = got["publisher"][0]
            if pub in contacts:
                raise RegistryError(218, f"{name}:{table.line}: duplicate publisher `{pub}`")
            ua = got.get("user_agent", (None, 0))[0]
            if ua is not None and not isinstance(ua, str):
                raise RegistryError(218, f"{name}:{got['user_agent'][1]}: user_agent must be a string")
            if ua is not None:
                if ua.strip() == "":
                    ua = None
                elif any(ord(c) < 32 or ord(c) == 127 for c in ua):
                    raise RegistryError(218, f"{name}:{got['user_agent'][1]}: user_agent holds a control character")
            hosts = got.get("redirect_hosts", ([], 0))[0]
            if not isinstance(hosts, list) or not all(isinstance(h, str) and h for h in hosts):
                raise RegistryError(218, f"{name}:{got['redirect_hosts'][1]}: redirect_hosts must be [string]")
            rate = got.get("max_requests_per_s", (1, 0))[0]
            if isinstance(rate, bool) or not isinstance(rate, int) or not 1 <= rate <= 4294967295:
                raise RegistryError(218, f"{name}:{got['max_requests_per_s'][1]}: max_requests_per_s must be a u32 >= 1")
            contacts[pub] = Contact(pub, ua, [h.lower() for h in hosts], rate)
    return contacts


# ---------------------------------------------------------------- selection rationale (B3D-WP-03-13, -82)


class Selection:
    """One rationale line: `- <source_id> <release> | tier=T1 | verified=YYYY-MM-DD | terms=<url> | note=... | text`.

    Fields (all optional except the rationale text): tier (T1, T2, T3, PROTECTED; unset is treated as protected),
    verified (the Data Lead's verification date of the publisher URL), terms (the terms page URL), note (for POP_EVAL
    rows, that the state SQLite member is the same table).
    """

    __slots__ = ("source_id", "release", "tier", "verified", "terms_url", "note", "rationale", "line")

    def __init__(self, source_id, release, tier, verified, terms_url, note, rationale, line):
        self.source_id = source_id
        self.release = release
        self.tier = tier
        self.verified = verified
        self.terms_url = terms_url
        self.note = note
        self.rationale = rationale
        self.line = line

    @property
    def protected(self):
        return self.tier not in ("T1", "T2")


_FIELD = re.compile(r"^(tier|verified|terms|note)=(.*)$")


def load_selection(path):
    """(source_id, release) -> Selection from the markdown rationale file. A missing file is an empty selection."""
    out = {}
    try:
        text = _read(path).decode("utf-8")
    except FileNotFoundError:
        return out
    for n, raw in enumerate(text.splitlines(), 1):
        if not raw.startswith("- "):
            continue
        parts = [p.strip() for p in raw[2:].split("|")]
        head = parts[0].replace("`", "").split()
        if len(head) != 2 or not _SOURCE_ID.match(head[0]):
            continue
        fields, texts = {}, []
        for p in parts[1:]:
            m = _FIELD.match(p)
            if m:
                fields[m.group(1)] = m.group(2).strip()
            elif p:
                texts.append(p)
        tier = fields.get("tier", "").upper() or None
        if tier is not None and tier not in TIERS:
            tier = "PROTECTED"  # an unknown tier spelling fails closed into custody
        verified = fields.get("verified") or None
        if verified is not None and not _DATE.match(verified):
            verified = None
        out[(head[0], head[1])] = Selection(
            head[0], head[1], tier, verified, fields.get("terms") or None, fields.get("note") or None,
            " | ".join(texts), n,
        )
    return out


def rows_without_rationale(rows, selection):
    """Manifest rows lacking a selection line with a non-empty rationale (the exit-8 precheck, B3D-WP-03-13)."""
    return [r for r in rows if r.key not in selection or not selection[r.key].rationale]


# ---------------------------------------------------------------- dependents held by a pending row

_GATES = (
    ("usfs.fiadb", ("BD-099",)),
    ("usfs.treemap", ("BD-101",)),
    ("usfs.lcms", ("BD-101",)),
    ("landfire", ("BD-101",)),
    ("nrcs", ("BD-101",)),
    ("usfs.ids", ("BD-102",)),
    ("usfs.tpo", ("BD-102",)),
    ("usfs.treesearch", ("BD-102",)),
    ("usfs.rda", ("BD-102",)),
    ("epa", ("BD-102",)),
    ("tamu", ("BD-103",)),
    ("ldaf", ("BD-103",)),
    ("wadnr", ("BD-104",)),
    ("bcgov", ("BD-104",)),
    ("ornl", ("BD-104",)),
    ("prism", ("BD-104",)),
    ("bls", ("BD-104",)),
    ("census", ("BD-104",)),
    ("fred", ("BD-104",)),
    ("eia", ("BD-104",)),
)
ALWAYS_HELD = ("BD-110",)  # GATE-DATA-02 (Week 2) and the dependents named by the bead


def dependents_held(source_id):
    """The per-source admission bead and the GATE-DATA-02 bead held while this source is Pending."""
    held = []
    for prefix, beads in _GATES:
        if source_id == prefix or source_id.startswith(prefix + "."):
            held.extend(beads)
    return sorted(set(held) | set(ALWAYS_HELD))
