#!/usr/bin/env python3
"""R4 Part V integration checks: independent arithmetic derivations and read-only sibling git verification.

Run: python3 -I planning/repro/r4_p5_checks.py [projects_dir]   (default ~/projects)
Zero working-tree reads of sibling repositories; zero cargo invocations. Prints `drift=0` and exits 0 on pass.
"""
import collections
import datetime
import fnmatch
import hashlib
import math
import re
import subprocess
import sys
import tomllib
from decimal import Decimal as D
from fractions import Fraction as F

ROOT = __import__("os").path.expanduser(sys.argv[1] if len(sys.argv) > 1 else "~/projects")  # git -C does not expand ~
DRIFT = []


def check(label, got, expect=True):
    ok = (got is True) if expect is True else (got == expect)
    print(("PASS " if ok else "FAIL ") + f"{label}: {got}")
    if not ok:
        DRIFT.append((label, got, expect))


def git(repo, args):
    out = subprocess.run(["git", "-C", f"{ROOT}/{repo}"] + list(args), capture_output=True, check=False)
    return out.stdout if out.returncode == 0 else None


def show(repo, rev, path):
    b = git(repo, ["show", f"{rev}:{path}"])
    return b.decode("utf-8", "replace") if b is not None else ""


def lines(repo, rev, path, lo, hi=None):
    ls = show(repo, rev, path).splitlines()
    return "\n".join(ls[lo - 1:(hi or lo)])


# ============================================================================
# 1. §30.6 P-8 Canonical JSON independent encoder & golden vector
# ============================================================================
def p8_escape_str(s):
    out = ['"']
    for ch in s:
        cp = ord(ch)
        if 0xD800 <= cp <= 0xDFFF:
            raise ValueError("unpaired surrogate")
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


def p8_format_f64(x):
    if not math.isfinite(x):
        raise ValueError("non-finite f64")
    if x == 0.0:
        return "0"
    sign = "-" if x < 0 else ""
    ax = abs(x)
    # Shortest round-trip decimal representation via Python's Ryu/dtoa repr, formatted per ES2015 / RFC 8785 §3.2.2.3
    r = repr(ax)
    if "e" in r or "E" in r:
        mant, exp_s = r.lower().split("e")
        exp = int(exp_s)
    else:
        mant, exp = r, 0
    if "." in mant:
        ip, fp = mant.split(".")
        digits = (ip + fp).lstrip("0") or "0"
        k = len(digits)
        n = exp + len(ip) - (len(ip + fp) - len(digits)) if ip == "0" else exp + len(ip)
    else:
        digits = mant.lstrip("0") or "0"
        k = len(digits)
        n = exp + len(mant)
    digits = digits.rstrip("0")
    k = len(digits)
    # ES2015 Number::toString(10): value = 0.<digits> * 10^n
    if 1 <= n <= 21:
        if k <= n:
            body = digits + "0" * (n - k)
        else:
            body = digits[:n] + "." + digits[n:]
    elif -5 <= n <= 0:
        body = "0." + "0" * (-n) + digits
    else:
        e = n - 1
        es = f"e+{e}" if e >= 0 else f"e{e}"
        body = (digits[0] if k == 1 else f"{digits[0]}.{digits[1:]}") + es
    return sign + body


def p8_encode(v):
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, int):
        if -(1 << 63) <= v < (1 << 64):
            return str(v)
        return p8_escape_str(str(v))
    if isinstance(v, float):
        return p8_format_f64(v)
    if isinstance(v, str):
        return p8_escape_str(v)
    if isinstance(v, list):
        return "[" + ",".join(p8_encode(x) for x in v) + "]"
    if isinstance(v, dict):
        items = sorted(v.items(), key=lambda kv: kv[0].encode("utf-8"))
        return "{" + ",".join(f"{p8_escape_str(k)}:{p8_encode(val)}" for k, val in items) + "}"
    raise TypeError(type(v))


def check_p8():
    obj = {
        "z": -0.0,
        "ä": 'line\n"q"\\/\x01',
        "b": [1e-6, 1e-7, 1e20, 1e21],
        "big": (1 << 127) - 1,
        "a": 1,
    }
    enc = p8_encode(obj)
    raw = enc.encode("utf-8")
    want = (
        '{"a":1,"b":[0.000001,1e-7,100000000000000000000,1e+21],'
        '"big":"170141183460469231731687303715884105727","z":0,"ä":"line\\n\\"q\\"\\\\/\\u0001"}'
    )
    check("P-8 golden text", enc, want)
    check("P-8 golden length 137 B", len(raw), 137)
    check("P-8 golden SHA-256", hashlib.sha256(raw).hexdigest(),
          "920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83")
    # Non-normalization check: precomposed U+00E4 (C3 A4) sorts after "z", decomposed a+U+0308 (61 CC 88) before "b"
    nfd_obj = {"b": 2, "a\u0308": 1, "\u00e4": 3, "z": 4}
    check("P-8 no Unicode normalization key order",
          p8_encode(nfd_obj), '{"a\u0308":1,"b":2,"z":4,"\u00e4":3}')


# ============================================================================
# 2. Part V arithmetic derivations
# ============================================================================
def check_numbers():
    # §30.8 INV-CX-3 E113 spawn cost extrapolation
    tasks = 2500 * 30 * 100
    check("INV-CX-3 7.5M tasks, 33-80.25 s vs <=1.1 ms",
          (tasks, round(tasks * 4.4e-6, 2), round(tasks * 10.7e-6, 2), round(100 * 10.7e-3, 2)),
          (7_500_000, 33.0, 80.25, 1.07))

    # §32.8 WS-KILN budget
    runs = 3 * 4 * 5 * 5 + 30
    check("WS-KILN 330 runs, 55 min at 10 s", (runs, runs * 10 // 60), (330, 55))

    # §32.5 / §32.13 wood moisture equations
    eq53 = lambda p12, pg, mp, m: p12 * (p12 / pg) ** ((12 - m) / (mp - 12))
    sitka = [round(eq53(10800, 8500, 27, m), 3) for m in (12, 18, 24)]
    check("GATE-CARD-01a Sitka Eq. 5-3", sitka, [10800.0, 9813.452, 8917.023])
    ash = eq53(103000, 66000, 24, 8)
    check("GATE-CARD-01a white ash within 50 kPa of 119500", abs(ash - 119500) <= 50 and round(ash, 1) == 119472.6)
    t, h = 21.1, 0.65
    w, k, k1, k2 = (c0 + c1 * t + c2 * t * t for c0, c1, c2 in
                    ((349, 1.29, 0.0135), (0.805, 0.000736, -0.00000273),
                     (6.27, -0.00938, -0.000303), (1.91, 0.0407, -0.000293)))
    kh = k * h
    emc = 1800 / w * (kh / (1 - kh) + (k1 * kh + 2 * k1 * k2 * kh * kh) / (1 + k1 * kh + k1 * k2 * kh * kh))
    check("Eq. 4-5 EMC at 21.1 C, h=0.65", round(emc, 4), 11.9585)
    s = D("0.123") * (1 - D(15) / D(30))
    check("Eq. 4-9 loblolly S and V/V_green", (s, 1 - s), (D("0.0615"), D("0.9385")))
    check("SG 0.51 vs 0.47 overstatement %", round((D("0.51") / D("0.47") - 1) * 100, 2), D("8.51"))

    # §32.8 KAT surface_2x2
    v = {(0, 0): 0, (0, 1): 2, (1, 0): 4, (1, 1): 6}
    x, y = F(1, 2), F(1, 2)
    val = sum(vv * (x if i else 1 - x) * (y if j else 1 - y) for (i, j), vv in v.items())
    check("surface_2x2 at (1/2,1/2)", val, 3)

    # §33.9 BD-432 KAT campaign_two_blocks: Brier loss in [0,1], s=1, worst d = -1
    s_span = F(1)
    d1_mean = (F(1 - 0) + F(-1)) / 2
    x1 = (d1_mean / s_span + 1) / 2
    d2_mean = F(1 - 0)
    x2 = (d2_mean / s_span + 1) / 2
    check("BD-432 campaign_two_blocks (d1, x1, d2, x2)", (d1_mean, x1, d2_mean, x2), (F(0), F(1, 2), F(1), F(1)))

    # §33.8 FMT-MILLEVT-1 notice_days and mill_universe_2county
    d_eff = datetime.date(2026, 7, 1)
    d_doc = datetime.date(2026, 5, 2)
    check("FMT-MILLEVT-1 notice_days >= 0",
          (max(0, (d_eff - d_doc).days), max(0, (d_doc - d_eff).days)), (60, 0))
    alloc = (D("1.00") / 2, D("1.00") / 2, D("0.60"))
    check("mill_universe_2county exact allocation", alloc, (D("0.50"), D("0.50"), D("0.60")))


# ============================================================================
# 3. Read-only sibling-repo FACT verification at pinned revisions
# ============================================================================
def check_frankensim():
    rev = "f2cc89fb85"
    ws_toml = show("frankensim", rev, "Cargo.toml")
    check("frankensim toolchain nightly-2026-07-06", "nightly-2026-07-06" in lines("frankensim", rev, "rust-toolchain.toml", 15))
    check("frankensim Cargo.toml:195-201 patch asupersync", "../asupersync" in lines("frankensim", rev, "Cargo.toml", 195, 201))

    # Full transitive sibling closure of the 6 worker physics carriers
    files = git("frankensim", ["ls-tree", "-r", "--name-only", rev]).decode().splitlines()
    troot = tomllib.loads(ws_toml)
    ws_table = troot.get("workspace", {}).get("dependencies", {})
    crate_graph, crate_ext = {}, {}
    for cf in (f for f in files if f.startswith("crates/") and f.endswith("Cargo.toml")):
        t = tomllib.loads(show("frankensim", rev, cf))
        pkg = t.get("package", {}).get("name")
        if not pkg:
            continue
        reg, ext = set(), set()
        for sec in ("dependencies", "dev-dependencies", "build-dependencies"):
            for dep, spec in (t.get(sec) or {}).items():
                if not isinstance(spec, dict):
                    continue
                if "path" in spec:
                    p = spec["path"]
                    if "../crates/" in p or p.startswith("../fs-") or p.startswith("crates/"):
                        if sec == "dependencies":
                            reg.add(dep)
                    else:
                        ext.add(p.lstrip("./").split("/")[0])
                elif spec.get("workspace") and isinstance(ws_table.get(dep), dict) and "path" in ws_table[dep]:
                    p = ws_table[dep]["path"]
                    if p.startswith("crates/") and sec == "dependencies":
                        reg.add(dep)
                    elif not p.startswith("crates/"):
                        ext.add(p.lstrip("./").split("/")[0])
        crate_graph[pkg], crate_ext[pkg] = reg, ext

    carriers = ["fs-porous", "fs-thermal", "fs-rep-sdf", "fs-geocon", "fs-material", "fs-matdb-store"]
    union_siblings = set()
    for c in carriers:
        seen, stack = set(), [c]
        while stack:
            x = stack.pop()
            if x not in seen:
                seen.add(x)
                stack.extend(crate_graph.get(x, ()))
        sibs = set().union(*(crate_ext.get(x, set()) for x in seen))
        union_siblings |= sibs
        check(f"frankensim carrier {c} reaches fs-sparse", "fs-sparse" in seen)
    want_sibs = {"asupersync", "franken_networkx", "franken_numpy", "frankenscipy", "frankensqlite", "frankentorch"}
    check("frankensim 6 worker-reachable sibling repos", union_siblings, want_sibs)
    for p, ln in (("crates/fs-ledger/Cargo.toml", 19), ("crates/fs-matdb-store/Cargo.toml", 17),
                  ("crates/fs-vskeleton/Cargo.toml", 17)):
        check(f"frankensim {p}:{ln} fsqlite path", "../../../frankensqlite" in lines("frankensim", rev, p, ln))

    # constellation.lock vs Cargo.lock drift
    import json
    cl = json.loads(show("frankensim", rev, "constellation.lock"))
    check("constellation.lock hash & 7 repos", (cl["lock_hash"], len(cl["libraries"])), ("25a19cff1f79eb84", 7))
    asup_cl = [e for e in cl["libraries"] if e["lib"] == "asupersync"][0]
    check("constellation.lock asupersync 0.5.0 (7a0f2f55)",
          asup_cl["version"] == "0.5.0" and asup_cl["git_head"].startswith("7a0f2f55"))
    flock = tomllib.loads(show("frankensim", rev, "Cargo.lock"))
    asup_pkgs = sorted((p["name"], p["version"]) for p in flock["package"] if "asupersync" in p["name"])
    check("frankensim Cargo.lock asupersync 0.6.2 + macros 0.6.0",
          asup_pkgs, [("asupersync", "0.6.2"), ("asupersync-macros", "0.6.0")])

    # L-03 philox & L-04 fs-eproc
    philox = show("frankensim", rev, "crates/fs-rand/src/philox.rs").splitlines()
    check("L-03 philox.rs 171 lines, no top-level use",
          len(philox) == 171 and not any(l.startswith("use ") for l in philox))
    e_lib = show("frankensim", rev, "crates/fs-eproc/src/lib.rs").splitlines()
    e_bern = show("frankensim", rev, "crates/fs-eproc/src/bernoulli.rs").splitlines()
    e_hard = show("frankensim", rev, "crates/fs-eproc/src/hardening.rs").splitlines()
    check("L-04 fs-eproc line counts (842, 176, 381)", (len(e_lib), len(e_bern), len(e_hard)), (842, 176, 381))
    check("L-04 fs_math::det refs at lib:32, bernoulli:17, hardening:221",
          "fs_math::det" in e_lib[31] and "fs_math::det" in e_bern[16] and "fs_math::det::ln" in e_hard[220])
    check("L-04 lib.rs:506-842 inline #[cfg(test)] uses fs_rand & fs_obs",
          e_lib[505].strip() == "#[cfg(test)]"
          and any("fs_rand::StreamKey" in l for l in e_lib[505:])
          and any("fs_obs::" in l for l in e_lib[505:]))

    # fs-matdb UncertaintyModel & wood_moisture & qmc & atmo & evidence
    um = lines("frankensim", rev, "crates/fs-matdb/src/lib.rs", 946, 963)
    check("fs-matdb UncertaintyModel:946-963 half_width & RelativeHalfWidth",
          all(k in um for k in ("pub enum UncertaintyModel", "Unstated", "HalfWidth", "half_width", "RelativeHalfWidth")))
    check("fs-atmo MAX_Z0_M :49 and caps :108-123",
          "MAX_Z0_M" in lines("frankensim", rev, "crates/fs-atmo/src/lib.rs", 49)
          and "MAX_" in lines("frankensim", rev, "crates/fs-atmo/src/lib.rs", 108, 123))
    check("fs-evidence color.rs:19 & lib.rs:472-475",
          "use crate::" in lines("frankensim", rev, "crates/fs-evidence/src/color.rs", 18, 22)
          and "QuantitySpec" in lines("frankensim", rev, "crates/fs-evidence/src/lib.rs", 470, 478))
    check("fs-rand qmc.rs:30-31 MAX_SOBOL_DIM = 10",
          "MAX_SOBOL_DIM: usize = 10" in lines("frankensim", rev, "crates/fs-rand/src/qmc.rs", 30, 31))
    check("wood_moisture.rs:151-176,281-293,809-815",
          "modulus_of_elasticity_bending" in lines("frankensim", rev, "crates/fs-material/src/wood_moisture.rs", 151, 176)
          and "fiber_saturation_moisture_content" in lines("frankensim", rev, "crates/fs-material/src/wood_moisture.rs", 151, 176)
          and "MoistureBasis::DryMass" in lines("frankensim", rev, "crates/fs-material/src/wood_moisture.rs", 281, 293)
          and "119" in lines("frankensim", rev, "crates/fs-material/src/wood_moisture.rs", 808, 816))

    # seed-v1 matdb audit: 33 GTR-282 + 2 GTR-190 + EMC, 8/33 MOR, 6 full-6, 57 unique props, 8 axes
    seed = [p.rstrip("/").split("/")[-1]
            for p in git("frankensim", ["ls-tree", "--name-only", rev, "data/matdb/seed-v1/"]).decode().splitlines()]
    non_sp = ("osb-", "plywood-", "waterborne-", "wood-emc-")
    g282 = sorted(n for n in seed if n.endswith("-fpl-gtr282") and not n.startswith(non_sp))
    g190 = sorted(n for n in seed if n.endswith("-fpl-gtr190") and not n.startswith(non_sp))
    check("seed-v1 33 GTR-282 + 2 GTR-190 species packs", (len(g282), len(g190)), (33, 2))
    strength_set = {
        "bending_mor", "compression_parallel_maximum", "compression_perpendicular_proportional_limit",
        "shear_parallel_maximum", "side_hardness", "tension_perpendicular_maximum",
    }
    mor_counts = {}
    all_props, all_axes = collections.defaultdict(set), collections.defaultdict(set)
    for sp in g282 + g190 + ["wood-emc-hailwood-horrobin-fpl-gtr282"]:
        pt = show("frankensim", rev, f"data/matdb/seed-v1/{sp}/properties.tsv")
        sp_props = set()
        for l in pt.splitlines():
            cols = l.split("\t")
            if cols[0] == "scalar":
                all_props[cols[3]].add(cols[5])
                sp_props.add(cols[3])
            elif cols[0] == "curve":
                all_props[cols[3]].add(cols[6])
                all_axes[cols[4]].add(cols[5])
                sp_props.add(cols[3])
            elif cols[0] == "validity":
                all_axes[cols[2]].add(cols[5])
        if sp in g282 and "bending_mor" in sp_props:
            mor_counts[sp] = len(sp_props & strength_set)
    check("seed-v1 8/33 GTR-282 carry bending_mor (6 full-6, subalpine 5, slash 4)",
          (len(mor_counts), sum(v == 6 for v in mor_counts.values()),
           mor_counts.get("fir-subalpine-fpl-gtr282"), mor_counts.get("pine-slash-fpl-gtr282")),
          (8, 6, 5, 4))
    check("seed-v1 GTR-190 MOE/MOR spellings",
          {"bending_modulus_of_elasticity", "modulus_of_rupture"} <= set(all_props))
    check("seed-v1 unique properties=57 and unique axes=8", (len(all_props), len(all_axes)), (57, 8))
    check("seed-v1 stick-hickory-shagbark uses axis T (K)",
          "\tT\t" in show("frankensim", rev, "data/matdb/seed-v1/stick-hickory-shagbark-fpl-gtr282/properties.tsv"))

    # Verify our §32.5 QuantityKind pattern table covers ALL 57 properties and ALL 8 axes with 0 unmapped
    prop_map = [
        ("Stress", {"Pa", "kPa", "MPa", "GPa"}, [
            "modulus_of_elasticity_bending*", "bending_modulus_of_elasticity", "young_modulus*",
            "moisture_law_green_bending_modulus", "bending_mor", "modulus_of_rupture",
            "compression_*", "shear_parallel_*", "tension_perpendicular_maximum",
        ]),
        ("Density", {"kg/m3", "kg/m^3"}, ["density"]),
        ("Force", {"N"}, ["side_hardness*"]),
        ("EnergyDensity", {"kJ/m3", "J/m3"}, ["work_to_maximum_load"]),
        ("SpecificHeat", {"J/kg/K"}, ["specific_heat_capacity"]),
        ("ThermalConductivity", {"W/m/K"}, ["thermal_conductivity_transverse"]),
        ("InvTemp", {"K-1"}, ["wood_emc_hailwood_horrobin_*_per_celsius"]),
        ("InvTemp2", {"K-2"}, ["wood_emc_hailwood_horrobin_*_per_celsius_squared"]),
        ("Dimensionless", {"1", "%"}, [
            "specific_gravity*", "*_over_el", "nu_*", "poisson_ratio*", "*_shrinkage_green_to_ovendry",
            "fiber_saturation_moisture_content", "moisture_law_intersection_moisture_content",
            "wood_emc_hailwood_horrobin_*_constant", "wood_emc_hailwood_horrobin_numerator",
        ]),
    ]
    axis_map = [
        ("Temperature", {"K"}, ["temperature", "T"]),
        ("Dimensionless", {"1", "%"}, [
            "moisture_content", "relative_humidity", "clear_specimen",
            "engineering_reference_model", "source_*_known",
        ]),
    ]
    unmapped_p = []
    for prop, units in all_props.items():
        matched = [k for k, u, pats in prop_map if any(fnmatch.fnmatchcase(prop, p) for p in pats) and units <= u]
        if len(matched) != 1:
            unmapped_p.append((prop, units, matched))
    unmapped_a = []
    for ax, units in all_axes.items():
        matched = [k for k, u, pats in axis_map if any(fnmatch.fnmatchcase(ax, p) for p in pats) and units <= u]
        if len(matched) != 1:
            unmapped_a.append((ax, units, matched))
    check("§32.5 mapping covers all 57 properties uniquely", unmapped_p, [])
    check("§32.5 mapping covers all 8 axes uniquely", unmapped_a, [])


def check_other_siblings():
    # asupersync v0.7.0
    check("asupersync v0.7.0 = d6364ac476b",
          git("asupersync", ["rev-parse", "v0.7.0^{commit}"]).decode().startswith("d6364ac476b"))
    check("asupersync 9c64d5d89 is +197 commits",
          git("asupersync", ["rev-list", "--count", "v0.7.0..9c64d5d89"]).decode().strip(), "197")
    check("asupersync Cargo.toml:143 nightly-outcome-try",
          "nightly-outcome-try" in lines("asupersync", "v0.7.0", "Cargo.toml", 143))
    check("asupersync CHANGELOG.md:121-138 UnwindSafe & :641-650",
          "UnwindSafe" in lines("asupersync", "v0.7.0", "CHANGELOG.md", 121, 138)
          and "ChildRegion" in lines("asupersync", "v0.7.0", "CHANGELOG.md", 641, 650))
    alock = tomllib.loads(show("asupersync", "v0.7.0", "Cargo.lock"))
    dups = sorted(k for k, v in collections.Counter(p["name"] for p in alock["package"]).items() if v > 1)
    check("asupersync v0.7.0 Cargo.lock duplicate crate count", len(dups), 21)

    # franken_accounting b91345bc
    fa = "b91345bc"
    check("FA Cargo.lock:122-124 asupersync 0.5.0 git 78b64636",
          "78b64636" in lines("franken_accounting", fa, "Cargo.lock", 122, 124))
    check("FA README.md:16 RED at 46e48c36102d",
          "46e48c36102d" in lines("franken_accounting", fa, "README.md", 16)
          and "RED" in lines("franken_accounting", fa, "README.md", 16))
    check("FA README.md:2397,2901 fa-76hy",
          "fa-76hy" in lines("franken_accounting", fa, "README.md", 2397)
          and "fa-76hy" in lines("franken_accounting", fa, "README.md", 2901))
    esub = show("franken_accounting", fa, "registries/object_schemas/external_subledger.toml")
    check("FA external_subledger.toml tag 30, 128 rows, 8192 B, 32 legs, Original-only",
          all(s in esub for s in ("entry_extension_tag = 30", "max_detail_rows = 128",
                                  "max_detail_bytes = 8192", "max_summary_legs = 32",
                                  "Original entry extension30")))
    flim = show("franken_accounting", fa, "registries/limits.toml")
    check("FA limits.toml 64-byte key & i128::MAX quoted decimal",
          'max_idempotency_key_bytes"\nvalue = 64' in flim
          and 'max_register_mantissa = "170141183460469231731687303715884105727"' in flim)

    # frankenscipy, frankensqlite, franken_networkx, fastmcp_rust, franken_mining
    check("fnx-runtime Cargo.toml:19 asupersync <0.7 optional",
          "<0.7" in lines("franken_networkx", "v0.4.1", "crates/fnx-runtime/Cargo.toml", 19))
    check("fsci-interpolate MAX_RBF_POINTS = 4096",
          "MAX_RBF_POINTS: usize = 4096" in lines("frankenscipy", "v0.5.1", "crates/fsci-interpolate/src/lib.rs", 6227))
    check("fastmcp_rust v0.14.0 =0.6.2 on nightly-2026-08-25",
          '"=0.6.2"' in show("fastmcp_rust", "v0.14.0", "Cargo.toml")
          and "nightly-2026-08-25" in show("fastmcp_rust", "v0.14.0", "rust-toolchain.toml"))

    # All 9 suite repo LICENSE blobs identical 73-line rider
    pins = {"asupersync": "v0.7.0", "frankensim": "f2cc89fb85", "frankensqlite": "v0.5.1", "frankenscipy": "v0.5.1",
            "franken_networkx": "v0.4.1", "fastmcp_rust": "v0.14.0", "franken_accounting": "b91345bc",
            "franken_mining": "4cf651d639", "frankentui": "v0.11.1"}
    digests = {}
    for repo, r in pins.items():
        blob = git(repo, ["show", f"{r}:LICENSE"])
        digests[repo] = (hashlib.sha256(blob).hexdigest()[:16], len(blob.splitlines()))
    check("All 9 suite LICENSE blobs match 32a82e0a5754e72e / 73 lines",
          all(v == ("32a82e0a5754e72e", 73) for v in digests.values()))


if __name__ == "__main__":
    check_p8()
    check_numbers()
    check_frankensim()
    check_other_siblings()
    print(f"drift={len(DRIFT)}")
    sys.exit(8 if DRIFT else 0)
