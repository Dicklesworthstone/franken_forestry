"""Render the authoritative Markdown with all repository evidence available offline."""
from hashlib import sha256
from html import escape, unescape
from html.parser import HTMLParser
from pathlib import Path
import posixpath
import re
import subprocess

HERE = Path(__file__).resolve().parent
REPO = HERE.parent
GUIDE = REPO/"docs/timberland/README.md"
# Only these tested fragments can leave the guide for an activity. A sample
# can omit the referenced records, so it keeps the plain Markdown examples.
EXAMPLES = {
    "#id=4524870010602&year=2025&line=190.5,571.5,310.5,421.5,30,0": "Open the Calcasieu cross-section",
    "#id=4872222010602&year=2018&points=second&line=420,660,660,660,30,0": "Open the earlier Sabine survey",
    "#id=4524870010602&year=2025&at=190,571": "Follow a point through eight flights",
    "#id=2654207010602&year=2010&at=296,61&peer=4788849010602&flight=2010": "Inspect a shared image point",
}

CSS = """
body {max-width:900px;margin:auto;font:17px/1.65 system-ui,sans-serif;color:#173630;
 background:#fafaf5;padding:1.5rem;overflow-wrap:anywhere}
h1,h2,h3 {font:normal 2.1rem/1.2 Georgia,serif;margin:2em 0 .5em;scroll-margin-top:5rem}
h1 {font-size:2.8rem;margin-top:.6em}
h3 {font-size:1.55rem}
a,summary {color:#0c5d4f;text-underline-offset:3px}
nav {position:sticky;top:0;padding:.8rem 0;background:#fafaf5;border-bottom:1px solid #c7d2c7;
 display:flex;gap:1.3em;font-size:.95rem;z-index:1}
table {border-collapse:collapse;display:block;overflow:auto;font-size:.9rem}
th,td {padding:.65rem;text-align:left;border-bottom:1px solid #ccd9ce;vertical-align:top}
th {background:#e5eee1}
li {margin-bottom:.65em}
code,pre {font:normal .87em/1.55 ui-monospace,monospace}
pre {white-space:pre-wrap;background:#edf2ec;max-height:65vh;overflow:auto;padding:1em;border-radius:.5em}
pre code {font-size:1em}
summary {cursor:pointer}
.example {display:inline-block;font-weight:600;background:#e5eee1;padding:.4em .7em;
 border-radius:.3em;margin:.25em 0;text-underline-offset:.2em}
a:focus-visible {outline:3px solid #d57c2b;outline-offset:2px}
details {border-bottom:1px solid #ccd9ce;padding:1em 0;scroll-margin-top:5rem}
@media(max-width:600px){body{font-size:16px;padding:.95rem}h1{font-size:2rem}h2{font-size:1.6rem}}
"""


class Anchors(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids, self.links, self.external = set(), set(), set()

    def handle_starttag(self, tag, attrs):
        for key, value in attrs:
            if key == "id":
                if not value or value in self.ids:
                    raise ValueError(f"Duplicate or empty anchor {value}")
                self.ids.add(value)
            if key == "href":
                if value.startswith("https://"):
                    self.external.add(value)
                else:
                    self.links.add(value)

    def check(self, files):
        for value in self.links:
            if value not in files and not (value.startswith("#") and value[1:] in self.ids):
                raise ValueError(f"Unresolved local link {value}")


def supporting_files(base, inputs):
    """Follow local links in the retained, self-contained HTML and Markdown snapshots.

    The regional map links back to the national map. Walk each page only
    once. Keep indirect files separate from the top-level table of links.
    """
    base = base.resolve()
    pending = {p for p in inputs if p.endswith((".html", ".md"))}
    visited, extra = set(), {}
    edges = 0
    while pending:
        page = pending.pop()
        visited.add(page)
        source = (base/page).read_text(encoding="utf-8")
        if page.endswith(".html"):
            parser = Anchors()
            parser.feed(source)
            parser.close()
            if re.search(r"<(?:script|img|iframe|embed|audio|video|source)\b[^>]*\bsrc\s*=", source, re.I):
                raise ValueError(f"Unexpected external asset in {page}")
            links = {v for v in parser.links if not v.startswith("#")}
            parser.check(links)
        else:
            links = {v for v in re.findall(r"\]\(([^)]+)\)", source) if not v.startswith("https://")}
        edges += len(links)
        for link in links:
            path = posixpath.normpath(posixpath.join(posixpath.dirname(page), link))
            target = base/path
            if (not re.fullmatch(r"[a-zA-Z0-9_./-]+", link)
                    or not path.startswith(("national/", "us-timberland/"))
                    or target.resolve() != target or not target.is_file() or not target.stat().st_size):
                raise ValueError(f"Invalid supporting link {link} in {page}")
            if path not in inputs and path not in extra:
                extra[path] = dict(bytes=target.stat().st_size, sha256=sha256(target.read_bytes()).hexdigest())
            if path.endswith((".html", ".md")) and path not in visited:
                pending.add(path)
    return dict(pages=len(visited), links=edges, files=extra)


def example_links(document, atlas):
    for fragment, label in EXAMPLES.items():
        snippet = "<code>"+escape(fragment)+"</code>"
        if document.count(snippet) != 1:
            raise ValueError(f"Missing or repeated example {label}")
        link = f'<a class="example" href="{escape(atlas+fragment)}">{label} →</a>'
        end = document.index("</p>", document.index(snippet))+4
        document = document[:end]+"\n"+link+document[end:]
    return document


def render(isolated=False, *, examples=False):
    """Use exactly one Markdown source. Embed code as escaped, non-executable text."""
    source = GUIDE.read_bytes()
    version = subprocess.check_output(["pandoc", "--version"]).decode().splitlines()[0]
    document = subprocess.check_output(
        ["pandoc", "--from=gfm", "--to=html5", "--wrap=none", "--syntax-highlighting=none"],
        input=source).decode()
    attachments = {}
    pins = {str(GUIDE.relative_to(REPO)): sha256(source).hexdigest()}

    def local(match):
        url = unescape(match[1])
        if url.startswith(("https://", "#")):
            return match[0]
        target = (GUIDE.parent/url).resolve(strict=True)
        path = str(target.relative_to(REPO))
        if not path.startswith(("crates/", "docs/delivery/artifacts/", "e2e/", "ingest/")):
            raise ValueError(f"Unrecognized method reference {path}")
        raw = target.read_bytes()
        if path.startswith("docs/delivery/artifacts/"):
            actual = subprocess.check_output(["b3sum"], input=raw).decode().split()[0]
            if actual != target.name:
                raise ValueError(f"Wrong receipt {path}")
        fingerprint = sha256(raw).hexdigest()
        pins[path] = fingerprint
        anchor = "ref-"+sha256(path.encode()).hexdigest()[:16]
        attachments[anchor] = (
            f'<details id="{anchor}"><summary>{escape(path)}</summary>'
            f'<p>SHA-256 <code>{fingerprint}</code></p>'
            f'<pre tabindex="0">{escape(raw.decode())}</pre></details>')
        return 'href="#'+anchor+'"'

    document = re.sub(r'href="([^"]+)"', local, document)
    nav = "".join(f'<li><a href="#{slug}">{name}</a></li>'
                  for slug, name in re.findall(r'<h2 id="([^"]+)">(.+?)</h2>', document))
    title = '<h1>Timberland field guide</h1>'
    if not nav:
        raise ValueError("Missing table of contents")
    document, count = re.subn(r"<h1[^>]*>Timberland field guide</h1>",
                              title+'<ol>'+nav+'</ol>', document)
    if count != 1:
        raise ValueError("Missing guide title")
    atlas = "check-atlas.html" if isolated else "index.html"
    if examples:
        document = example_links(document, atlas)
    body = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; base-uri 'none'">
<title>Timberland field guide</title><style>{CSS}</style></head>
<body id="top"><nav><a href="{atlas}">← Field atlas</a>
<a href="#top">Contents</a><a href="#references">Files</a></nav>
{document}
<h2 id="references">Sources and replay files</h2>
<p>These are the exact files cited in the guide. Publisher links need a connection.
The atlas and the evidence below can be read offline.</p>
{"".join(attachments.values())}
<script>
function follow() {{
  const box=document.getElementById(location.hash.slice(1));
  if (box?.tagName==="DETAILS") {{box.open=true;box.scrollIntoView();}}
}}
window.addEventListener("hashchange",follow);
follow();
</script></body></html>
"""
    audit = Anchors()
    audit.feed(body)
    targets = [atlas+k for k in EXAMPLES] if examples else []
    audit.check({atlas, *targets})
    return body.encode(), dict(renderer=version, inputs=pins, repository_links=len(attachments),
                               publisher_links=len(audit.external), examples=targets)
