"""Generate the BD-024 full-graph fixture (full_graph/, beside this script) from registries/layers.toml.

Usage, from anywhere:
    python3 -I crates/xtask/tests/fixtures/layers/gen_full_graph.py [--root DIR] [--check]

Run it after any [[module]] or [[edge]] change to registries/layers.toml, then commit full_graph/ with that change.
Until then layers::tests::full_m0_m4_graph_zero_findings fails: a new row or [[edge]] is not exercised, or a removed
one leaves an edge check-layers refuses. --check writes nothing and exits 1 when full_graph/ is stale. The script
never deletes: a file under full_graph/ that the registry no longer generates is listed (exit 1) for removal by hand.

The fixture has one stub crate per §31.5 package row (M0-M4) and its boundary modules as modules. It has every import
the layer table allows under one acyclic crate order: layer rank, then the cross-crate [[edge]] orders, then name. An
allowed edge that needs the reverse crate dependency would be a Cargo cycle and is left out. Manifests are stored as
Cargo.toml.fixture, so no stub is a crate directory of the tree (INV-SCOPE-1). `xtask check-layers --full-graph`
materializes the fixture under target/ and checks it against the tree's registry. The tests/planted/layer-reverse-*
fixtures edit three of these files; keep their anchors (`pub struct <Marker>;` lines and manifest tables) intact.
"""
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = "crates/xtask/tests/fixtures/layers/full_graph"
SCRIPT = "crates/xtask/tests/fixtures/layers/gen_full_graph.py"


def die(msg):
    sys.exit(f"gen_full_graph: {msg}")


def parse_args(argv):
    root, check = os.path.normpath(os.path.join(HERE, "..", "..", "..", "..", "..")), False
    i = 0
    while i < len(argv):
        if argv[i] == "--check":
            check = True
        elif argv[i] == "--root" and i + 1 < len(argv):
            root = argv[i + 1]
            i += 1
        else:
            die(f"usage: python3 -I {SCRIPT} [--root DIR] [--check] (unknown argument {argv[i]!r})")
        i += 1
    return root, check


ROOT, CHECK = parse_args(sys.argv[1:])
OUT = os.path.join(ROOT, FIXTURE)

with open(os.path.join(ROOT, "registries/layers.toml"), encoding="utf-8") as fh:
    TEXT = fh.read()
ROWS = dict(re.findall(r'\[\[module\]\]\npath = "([^"]+)"\nlayer = "([^"]+)"', TEXT))
EDGES = re.findall(r'\[\[edge\]\]\nfrom = "([^"]+)"\nto = "([^"]+)"', TEXT)
if len(ROWS) != len(re.findall(r"^\[\[module\]\]$", TEXT, re.M)):
    die("a [[module]] row is not `path = ...` then `layer = ...` on the next two lines")
if len(EDGES) != len(re.findall(r"^\[\[edge\]\]$", TEXT, re.M)):
    die("an [[edge]] row is not `from = ...` then `to = ...` on the next two lines")

RANK = ["S0", "K0", "K1", "K2", "K3", "K4", "S1", "E", "V", "U", "T"]
KS = {"K0", "K1", "K2", "K3", "K4"}


def may(lf, lt):
    """§31.5 may_depend_on, as crates/xtask/src/layers.rs states it (cross-layer)."""
    return {
        "S0": False,
        "K0": lt == "S0",
        "K1": lt in ("K0", "S0"),
        "K2": lt in ("K1", "K0", "S0"),
        "K3": lt in ("K2", "K1", "K0", "S0"),
        "K4": lt in ("K3", "K2", "K1", "K0", "S0"),
        "S1": lt in KS or lt == "S0",
        "E": lt in KS or lt in ("S1", "S0"),
        "V": lt in ("K0", "K1", "S0"),
        "U": lt in KS or lt in ("E", "S1", "S0"),
        "T": lt != "T",
    }[lf]


def within(p, prefix):
    return p == prefix or p.startswith(prefix + "::")


def row(path):
    best = None
    for r in ROWS:
        if within(path, r) and (best is None or len(r) > len(best)):
            best = r
    return best


def edge_allows(f, t):
    return any(within(f, a) and within(t, b) for a, b in EDGES)


def allowed(f_path, t_path):
    """True when check-layers allows the import, False when it refuses it, None within one row (not an edge)."""
    fr, tr = row(f_path), row(t_path)
    if fr is None or tr is None:
        return False
    if fr == tr:
        return None
    lf, lt = ROWS[fr], ROWS[tr]
    if lf == lt:
        return edge_allows(f_path, t_path)
    if lf == "T" and lt == "S1":
        return False  # T library code never imports S1
    return may(lf, lt)


def crate_of(path):
    return path.split("::")[0]


CRATES = sorted({crate_of(p) for p in ROWS})
for c in CRATES:
    if c not in ROWS:
        die(f"{c} has module rows but no package row")

# Units: library modules (row paths and [[edge]] targets below a row) and bin targets (a segment with '-').
SEAL = "fforest-gym::seal"  # the `pub use arena::seal;` re-export at the gym root: an alias, not a module
BINS = {
    "fforest-gym": ["fforest-sealer"],
    "fforest-cli": ["fforest"],
    "fforest-authd": ["fforest-authd"],
    "fforest-ingest": ["fforest-ingest"],
    "fforest-mcp": ["fforest-mcp"],
    "fforest-slice": ["fforest-slice"],
    "xtask": ["xtask"],
}
modules = {c: set() for c in CRATES}
for p in ROWS:
    segs = p.split("::")
    if len(segs) == 1 or p == SEAL or any("-" in s for s in segs[1:]):
        continue
    for i in range(2, len(segs) + 1):
        modules[segs[0]].add("::".join(segs[1:i]))
for _, to in EDGES:
    segs = to.split("::")
    if len(segs) > 1 and to not in ROWS:
        for i in range(2, len(segs) + 1):
            modules[segs[0]].add("::".join(segs[1:i]))
for p in ROWS:
    segs = p.split("::")
    if len(segs) > 1 and "-" in segs[-1] and segs[-1] not in BINS.get(segs[0], []):
        die(f"bin row {p} is not in BINS: add it there")


def camel(s):
    return "".join(w[:1].upper() + w[1:] for w in re.split(r"[-_:]+", s) if w)


def marker(crate, module):
    base = crate[len("fforest-"):] if crate.startswith("fforest-") else crate
    return camel(base + ("-" + module.replace("::", "-") if module else ""))


targets = []  # (crate, module or "", path): every crate root and library module
for c in CRATES:
    targets.append((c, "", c))
    for m in sorted(modules[c]):
        targets.append((c, m, f"{c}::{m}"))


def crate_rank(c):
    return RANK.index(ROWS[c])


# Crate order: layer rank, then same-rank cross-crate [[edge]] orders, then name.
after = {c: set() for c in CRATES}
for a, b in EDGES:
    ca, cb = crate_of(a), crate_of(b)
    if ca != cb and crate_rank(ca) == crate_rank(cb):
        after[ca].add(cb)
order = []
left = set(CRATES)
while left:
    ready = sorted((c for c in left if after[c] <= set(order)), key=lambda c: (crate_rank(c), c))
    if not ready:
        die(f"the cross-crate [[edge]] orders form a cycle among {sorted(left)}")
    low = min(crate_rank(x) for x in left)
    pick = ([c for c in ready if crate_rank(c) == low] or ready)[0]
    order.append(pick)
    left.remove(pick)
pos = {c: i for i, c in enumerate(order)}

deps = {c: set() for c in CRATES}
unit_uses = {}  # (crate, module or "" or "bin:<name>") -> use lines


def item_path(from_crate, t_crate, t_module):
    head = "crate" if t_crate == from_crate else t_crate.replace("-", "_")
    return "::".join([head] + (t_module.split("::") if t_module else []) + [marker(t_crate, t_module)])


edge_count = 0
for c in CRATES:
    units = [("", c)] + [(m, f"{c}::{m}") for m in sorted(modules[c])]
    units += [(f"bin:{b}", f"{c}::{b}") for b in BINS.get(c, [])]
    for unit, f_path in units:
        is_bin = unit.startswith("bin:")
        if is_bin and row(f_path) == c:
            # A bin under the package row uses its own library only (the package's API, not an edge).
            unit_uses[(c, unit)] = [f"use {c.replace('-', '_')}::{marker(c, '')};"]
            continue
        lines = []
        for t_crate, t_module, t_path in targets:
            if t_crate == c and is_bin:
                continue  # own library from a bin: allowed, not a layer edge
            if t_crate != c and pos[t_crate] > pos[c]:
                continue  # a later crate: the reverse dependency would be a Cargo cycle
            if not allowed(f_path, t_path + "::" + marker(t_crate, t_module)):
                continue
            lines.append(f"use {item_path(c, t_crate, t_module)};")
            if t_crate != c:
                deps[c].add(t_crate)
            edge_count += 1
        unit_uses[(c, unit)] = lines

files = {}
members = ",\n".join(f'    "crates/{c}"' for c in order)
files["Cargo.toml.fixture"] = (
    f"# Generated by {SCRIPT} from registries/layers.toml: rerun it after any [[module]] or [[edge]] change.\n"
    "# BD-024 full-graph fixture: one stub crate per §31.5 package row (M0-M4), its boundary modules as modules, and\n"
    "# every import the layer table allows under one acyclic crate order (layer rank, then the [[edge]] orders).\n"
    "# Manifests are stored as Cargo.toml.fixture so no stub is a crate directory of the checked tree (INV-SCOPE-1);\n"
    "# `xtask check-layers --full-graph` materializes them under target/ and checks them against registries/layers.toml.\n"
    f'[workspace]\nresolver = "3"\nmembers = [\n{members},\n]\n'
)


def row_of(p):
    return f"`{p}` ({ROWS[row(p)]})"


for c in order:
    m = [
        "[package]",
        f'name = "{c}"',
        'version = "0.0.0"',
        'edition = "2021"',  # 2021: `gen` (a gym row) is a reserved word in 2024
        "publish = false",
        "",
    ]
    for b in BINS.get(c, []):
        m += ["[[bin]]", f'name = "{b}"', f'path = "src/bin/{b}.rs"', ""]
    if deps[c]:
        m.append("[dependencies]")
        m += [f'{d} = {{ path = "../{d}" }}' for d in sorted(deps[c])]
        m.append("")
    files[f"crates/{c}/Cargo.toml.fixture"] = "\n".join(m).rstrip("\n") + "\n"

    def children(prefix, c=c):
        depth = 0 if not prefix else prefix.count("::") + 1
        return sorted(
            x.split("::")[-1]
            for x in modules[c]
            if x.count("::") == depth and (not prefix or x.startswith(prefix + "::"))
        )

    def body(module, header, c=c):
        lines = ["#![forbid(unsafe_code)]", header] if not module else [header]
        kids = children(module)
        if kids:
            lines += [""] + [f"pub mod {k};" for k in kids]
        if c == "fforest-gym" and not module:
            lines += ["", "pub use arena::seal;"]
        if unit_uses[(c, module)]:
            lines += [""] + unit_uses[(c, module)]
        lines += ["", f"pub struct {marker(c, module)};"]
        if c == "fforest-gym" and module == "arena":
            lines += ["", "pub fn seal() {}"]
        return "\n".join(lines) + "\n"

    files[f"crates/{c}/src/lib.rs"] = body("", f"//! Full-graph stub (BD-024): {row_of(c)}.")
    for mod in sorted(modules[c]):
        files[f"crates/{c}/src/{mod.replace('::', '/')}.rs"] = body(
            mod, f"//! Full-graph stub (BD-024): {row_of(c + '::' + mod)}."
        )
    for b in BINS.get(c, []):
        lines = ["#![forbid(unsafe_code)]", f"//! Full-graph stub (BD-024): bin {row_of(f'{c}::{b}')}.", ""]
        lines += unit_uses[(c, f"bin:{b}")] + ["", "fn main() {}"]
        files[f"crates/{c}/src/bin/{b}.rs"] = "\n".join(lines) + "\n"

present = set()
for dirpath, _, names in os.walk(OUT):
    for n in names:
        present.add(os.path.relpath(os.path.join(dirpath, n), OUT).replace(os.sep, "/"))
extra = sorted(present - set(files))


def current(rel):
    p = os.path.join(OUT, rel)
    if not os.path.isfile(p):
        return None
    with open(p, encoding="utf-8") as fh:
        return fh.read()


stale = sorted(rel for rel, content in files.items() if current(rel) != content)
if CHECK:
    print(f"gen_full_graph: stale {stale or 'none'}; not generated {extra or 'none'}")
    sys.exit(1 if stale or extra else 0)

for rel in stale:
    p = os.path.join(OUT, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(files[rel])
cargo_edges = sum(len(d) for d in deps.values())
print(f"gen_full_graph: crates {len(order)}; files {len(files)} ({len(stale)} written); module edges {edge_count}; "
      f"cargo edges {cargo_edges}")
if extra:
    sys.exit(f"gen_full_graph: not generated, remove by hand: {extra}")
