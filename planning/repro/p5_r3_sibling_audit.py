"""R3 Part V sibling-fact audit (read-only: `git show` / `git rev-parse` / `git rev-list` / `git ls-tree` only).

Run: python3 -I planning/repro/p5_r3_sibling_audit.py [projects_dir]   (default ~/projects)
Prints one PASS/FAIL line per FACT that P5A/P5B cite; exits 1 on any FAIL. Never reads working trees.
"""
import collections
import hashlib
import re
import subprocess
import sys
import tomllib

ROOT = __import__("os").path.expanduser(sys.argv[1] if len(sys.argv) > 1 else "~/projects")
FAILS = []


def git(repo, *args):
    out = subprocess.run(["git", "-C", f"{ROOT}/{repo}", *args], capture_output=True, check=False)
    return out.stdout


def show(repo, rev, path):
    return git(repo, "show", f"{rev}:{path}").decode("utf-8", "replace")


def check(label, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + label + (f" :: {detail}" if detail else ""))
    if not ok:
        FAILS.append(label)


def lines(repo, rev, path, lo, hi=None):
    text = show(repo, rev, path).splitlines()
    return "\n".join(text[lo - 1:(hi or lo)])


def lock_asupersync(repo, rev):
    raw = show(repo, rev, "Cargo.lock")
    pkgs = tomllib.loads(raw).get("package", []) if raw else []
    return sorted((p["version"], p.get("source", "path").split("+")[0]) for p in pkgs if p["name"] == "asupersync")


# 1. Pins and tag distance (§30.1)
check("asupersync v0.7.0 = d6364ac476b", git("asupersync", "rev-parse", "v0.7.0^{commit}").decode().startswith("d6364ac476b"))
check("9c64d5d89 is 197 commits past v0.7.0",
      git("asupersync", "rev-list", "--count", "v0.7.0..9c64d5d89").decode().strip() == "197")
check("asupersync Cargo.toml:24 version 0.7.0", 'version = "0.7.0"' in lines("asupersync", "v0.7.0", "Cargo.toml", 24))
check("asupersync Cargo.toml:199 slim-runtime-profile",
      "slim-runtime-profile" in lines("asupersync", "v0.7.0", "Cargo.toml", 199))
check("asupersync CHANGELOG.md:121-138 UnwindSafe",
      "UnwindSafe" in lines("asupersync", "v0.7.0", "CHANGELOG.md", 121, 138))
check("asupersync LICENSE:34-39 covers evaluation/automated use",
      bool(re.search(r"evaluat|automat", lines("asupersync", "v0.7.0", "LICENSE", 34, 39), re.I)))
check("asupersync toolchain nightly-2026-08-31", "nightly-2026-08-31" in show("asupersync", "v0.7.0", "rust-toolchain.toml"))

# 2. Pin-specific asupersync resolution in each lockfile (§30.1 row 2)
expect = {("asupersync", "v0.7.0"): "0.7.0", ("frankenscipy", "v0.5.1"): "0.7.0",
          ("frankensqlite", "v0.5.1"): "0.6.2", ("franken_networkx", "v0.4.1"): "0.6.2",
          ("fastmcp_rust", "v0.14.0"): "0.6.2", ("frankensim", "f2cc89fb85"): "0.6.2",
          ("franken_accounting", "b91345bc"): "0.5.0"}
for (repo, rev), ver in expect.items():
    got = lock_asupersync(repo, rev)
    check(f"{repo}@{rev} Cargo.lock asupersync {ver} (single id)", len(got) == 1 and got[0][0] == ver, str(got))
check("FA Cargo.lock:122-124 asupersync 0.5.0 at git 78b64636",
      "78b64636" in lines("franken_accounting", "b91345bc", "Cargo.lock", 122, 124))

# 3. Manifest requests (§30.1 rows 3-6)
check("fsqlite v0.5.1 Cargo.toml:216 requests 0.6.2",
      'asupersync = { version = "0.6.2"' in lines("frankensqlite", "v0.5.1", "Cargo.toml", 216))
for rev in ("2fd94f0f7", "9433883bb"):
    toml_lines = [x for x in show("frankensqlite", rev, "Cargo.toml").splitlines() if x.startswith("asupersync")]
    check(f"fsqlite {rev} requests asupersync 0.7.0", any('"0.7.0"' in x for x in toml_lines), str(toml_lines))
check("fsqlite v0.5.1 blocking.rs:14-17 own current-thread runtime",
      bool(re.search(r"current.thread", lines("frankensqlite", "v0.5.1", "crates/fsqlite/src/blocking.rs", 14, 17), re.I)))
mcp = show("fastmcp_rust", "v0.14.0", "Cargo.toml")
check("fastmcp v0.14.0 requests =0.6.2", bool(re.search(r'asupersync\s*=\s*\{[^}]*"=0\.6\.2"', mcp)))
check("fastmcp v0.14.0 nightly-2026-08-25", "nightly-2026-08-25" in show("fastmcp_rust", "v0.14.0", "rust-toolchain.toml"))
check("FrankenSim rust-toolchain.toml:15 nightly-2026-07-06",
      "nightly-2026-07-06" in lines("frankensim", "f2cc89fb85", "rust-toolchain.toml", 15))
seg = lines("frankensim", "f2cc89fb85", "Cargo.toml", 195, 201)
check("FrankenSim Cargo.toml:195-201 [patch] asupersync = ../asupersync", "../asupersync" in seg)
check("FrankenSim fs-ledger/Cargo.toml:19 fsqlite relative path",
      "../../../frankensqlite" in lines("frankensim", "f2cc89fb85", "crates/fs-ledger/Cargo.toml", 19))
check("fsci Cargo.toml:29 license MIT", 'license = "MIT"' in lines("frankenscipy", "v0.5.1", "Cargo.toml", 29))
check("fsci Cargo.toml:59 serde_json preserve_order+float_roundtrip",
      all(k in lines("frankenscipy", "v0.5.1", "Cargo.toml", 59) for k in ("preserve_order", "float_roundtrip")))
check("fsci-conformance Cargo.toml:43 asupersync",
      "asupersync" in lines("frankenscipy", "v0.5.1", "crates/fsci-conformance/Cargo.toml", 43))
check("fsci-linalg lib.rs:1 portable_simd",
      "portable_simd" in lines("frankenscipy", "v0.5.1", "crates/fsci-linalg/src/lib.rs", 1))
lp = show("frankenscipy", "v0.5.1", "crates/fsci-opt/src/linprog.rs").splitlines()
check("fsci-opt linprog.rs:208-216,769-781 present", len(lp) >= 781 and any(x.strip() for x in lp[207:216]))
check("fsci-stats censored.rs exists at v0.5.1", len(show("frankenscipy", "v0.5.1", "crates/fsci-stats/src/censored.rs")) > 0)
check("fnx-runtime Cargo.toml:19 asupersync edge",
      "asupersync" in lines("franken_networkx", "v0.4.1", "crates/fnx-runtime/Cargo.toml", 19))

# 4. FA facts (§34)
check("FA README.md:16 RED at 46e48c36102d",
      "46e48c36102d" in lines("franken_accounting", "b91345bc", "README.md", 16)
      and "RED" in lines("franken_accounting", "b91345bc", "README.md", 16))
check("FA limits.rs:17 idempotency key cap 64",
      "64" in lines("franken_accounting", "b91345bc", "crates/fa-model/src/limits.rs", 17))
check("FA external_subledger.rs:38 128 detail rows",
      "128" in lines("franken_accounting", "b91345bc", "crates/fa-journal/src/external_subledger.rs", 38))
codes = sorted({int(m) for m in re.findall(r"^\s*code\s*=\s*(\d+)",
                                            show("franken_accounting", "b91345bc", "registries/exit_codes.toml"), re.M)})
check("FA exit table codes 0,2-8 (no 9)", codes == [0, 2, 3, 4, 5, 6, 7, 8], str(codes))

# 5. Rider licence blob (§30.7 FACT)
RIDER = "32a82e0a5754"
pins = {"asupersync": "v0.7.0", "frankensim": "f2cc89fb85", "frankensqlite": "v0.5.1", "frankenscipy": "v0.5.1",
        "franken_networkx": "v0.4.1", "fastmcp_rust": "v0.14.0", "franken_accounting": "b91345bc",
        "franken_mining": "4cf651d639", "frankentui": "v0.11.1"}
for repo, rev in pins.items():
    blob = git(repo, "show", f"{rev}:LICENSE")
    check(f"{repo}@{rev} LICENSE rider {RIDER}… 73 lines",
          hashlib.sha256(blob).hexdigest().startswith(RIDER) and len(blob.splitlines()) == 73)

# 6. Mining Pattern facts (§31)
amend = show("franken_mining", "4cf651d639", "docs/delivery/BUDGET-AMEND-017-fmine-cli.md").splitlines()
hit = [i for i, x in enumerate(amend, 1) if "LoC budgets" in x]
check("BUDGET-AMEND-017 owner quote line", hit == [34], str(hit))
when = git("frankensim", "log", "-1", "--format=%cs", "197a837fca").decode().strip()
check("FrankenSim commit 197a837fca (mining data) predates 2026-11-09", bool(when) and when < "2026-11-09", when)

# 7. FrankenSim lifts and wood packs (§31.7, §32)
atmo = show("frankensim", "f2cc89fb85", "crates/fs-atmo/src/lib.rs").splitlines()
check("fs-atmo lib.rs:49 MAX_Z0_M", "MAX_Z0_M" in atmo[48])
check("fs-atmo lib.rs:108-123 enforce z0/d caps", sum("MAX_" in x for x in atmo[107:123]) >= 2)
bern = show("frankensim", "f2cc89fb85", "crates/fs-eproc/src/bernoulli.rs").splitlines()
check("fs-eproc bernoulli.rs imports fs_math::det", any(x.startswith("use ") and "fs_math::det" in x for x in bern))
wm = show("frankensim", "f2cc89fb85", "crates/fs-material/src/wood_moisture.rs").splitlines()
check("wood_moisture.rs:809-815 white-ash 119.5 known answer", any("119" in x for x in wm[808:815]))
check("wood_moisture.rs:6-12 module doc names FPL forms", any(re.search(r"FPL|GTR|Eq", x) for x in wm[5:12]))
pk = show("frankensim", "f2cc89fb85", "crates/fs-matdb/src/pack.rs")
check("pack.rs:34 surface pack schema v8", "MATDB_SURFACE_PACK_SCHEMA_VERSION: u32 = 8" in pk.splitlines()[33])
SEED = "data/matdb/seed-v1/"
names = [p.rstrip("/").split("/")[-1] for p in
         git("frankensim", "ls-tree", "--name-only", "f2cc89fb85", SEED).decode().split()]
non_species = ("osb-", "plywood-", "waterborne-", "wood-emc-")
species = [n for n in names if re.search(r"-fpl-gtr(282|190)$", n) and not n.startswith(non_species)]
check("35 GTR-282/190 species packs + EMC bundle",
      len(species) == 35 and "wood-emc-hailwood-horrobin-fpl-gtr282" in names,
      str(collections.Counter(n[-3:] for n in species)))


def row(pack, n):
    return show("frankensim", "f2cc89fb85", f"{SEED}{pack}/properties.tsv").splitlines()[n - 1].split("\t")


sitka = "spruce-sitka-fpl-gtr282"
check("Sitka properties.tsv:49,61,64 = 10800 MPa, 8500 MPa, 27 %",
      [row(sitka, n)[4:6] for n in (49, 61, 64)] == [["10800", "MPa"], ["8500", "MPa"], ["27", "%"]])
check("Sitka manifest.tsv:10 moisture_content axis dimensional",
      show("frankensim", "f2cc89fb85", f"{SEED}{sitka}/manifest.tsv").splitlines()[9].split("\t")
      == ["axis", "moisture_content", "moisture_content", "dimensional"])
lob = "pine-loblolly-fpl-gtr282"
check("loblolly properties.tsv:35 SG 0.51", row(lob, 35)[3:5] == ["specific_gravity", "0.51"])
check("loblolly properties.tsv:16,22 S0 12.3 %, FSP 30 %", [row(lob, 16)[4], row(lob, 22)[4]] == ["12.3", "30"],
      str([row(lob, 16)[3:6], row(lob, 22)[3:6]]))
for sp in ("sapele-fpl-gtr190", "teak-fpl-gtr190"):
    check(f"{sp} specific_gravity_green_basis 0.55", row(sp, 3)[3:5] == ["specific_gravity_green_basis", "0.55"])
for pack in [n for n in names if re.match(r"(pine-loblolly|douglas-fir-coast|hemlock-western)-fpl-gtr282$", n)]:
    props = {r.split("\t")[3] for r in show("frankensim", "f2cc89fb85", f"{SEED}{pack}/properties.tsv").splitlines()
             if r.startswith("scalar\t")}
    check(f"{pack} lacks green MOE and M_p rows",
          not {"moisture_law_green_bending_modulus", "moisture_law_intersection_moisture_content"} & props)

# 8. material-tsv-v1 grammar anchors (§32.5 lineage)
mp = show("frankensim", "f2cc89fb85", "xtask/src/matdb_pack.rs").splitlines()
for n, needle in ((108, '"frankensim.matdb-manifest.v1"'), (110, '"frankensim.matdb-manifest.v3"'),
                  (117, '"frankensim.matdb-source.v1"'), (123, '"material-tsv-v1"'), (141, "1_048_576"),
                  (1044, "fn parse_manifest"), (1836, "fn parse_source")):
    check(f"matdb_pack.rs:{n} {needle}", needle.replace("_", "") in mp[n - 1].replace("_", ""), mp[n - 1].strip()[:90])
body = "\n".join(mp)
for needle in ("missing_uncertainty", "negative_zero", "symlinks are forbidden", "a curve requires at least two points",
               "confidence must be strictly between zero and one", "blank records are forbidden"):
    check(f"matdb_pack.rs refuses: {needle}", needle in body)

print(f"problems={len(FAILS)}")
sys.exit(1 if FAILS else 0)
