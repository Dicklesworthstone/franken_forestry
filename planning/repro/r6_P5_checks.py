#!/usr/bin/env python3
"""R6 lane P5 repro: re-derive every number the lane added to P5A/P5B (2026-11-28).

Usage: python3 -I planning/repro/r6_P5_checks.py
Stdlib only, deterministic (no randomness is drawn). Git facts use read-only commands (`rev-parse`, `branch -r
--contains`, `tag --contains`, `merge-base`, `rev-list --count`, `diff --numstat`, `count-objects`, `show`) in the
sibling repos; a section whose repo is absent is reported SKIP, not drift. Prints one line per check and
`drift=<n>`; exits 8 when any check drifts, else 0.

Sections:
  A03  pins: full ids, commit dates, tree ids, local-only status, divergence counts against the fixed origin heads
       read on 2026-11-28, lift-blob identity and seed-v1/Cargo.lock differences, FA file identity, bundle sizes.
  EC-18 FA README `fa-76hy` lines at the pin.
  EC-05/EC-23  receipts_not_capacity and mill_universe_fringe conservation; §19.3 HHI bounds KA.
"""
import os
import subprocess
import sys
from fractions import Fraction

HOME = os.path.expanduser("~")
FSIM = f"{HOME}/projects/frankensim"
FA = f"{HOME}/projects/franken_accounting"
SIM_PIN = "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
SIM_TREE = "a74928e5e67135f4d5436ccd67fbb3fb20f8fc0b"
SIM_ORIGIN = "58eff1e4e9cd88c640a7c821b13465309de62a34"  # origin/main at the 2026-11-28 fetch
FA_PIN = "b91345bc593669140b3b748cac98781b3ece8c92"
FA_TREE = "368682bbdf1024dc279d5e8095302211725dfc11"
FA_ORIGIN = "f32c64a610fc1a3ab19f950d4f98057927ee29f9"  # origin/main at the 2026-11-28 fetch
LIFTS = ["fs-blake3/src/lib.rs", "fs-math/src/det.rs", "fs-math/src/det/extended.rs", "fs-math/src/dd.rs",
         "fs-math/src/eft.rs", "fs-math/src/payne.rs", "fs-rand/src/philox.rs", "fs-eproc/src/lib.rs",
         "fs-eproc/src/bernoulli.rs", "fs-eproc/src/hardening.rs", "fs-ivl/src/expansion.rs",
         "fs-ivl/src/predicates.rs", "fs-rand/src/qmc.rs", "fs-voi/src/knowledge_gradient.rs",
         "fs-voi/src/knowledge_gradient/tests.rs"]

drift = 0


def check(name, got, want):
    global drift
    ok = got == want
    drift += not ok
    print(f"{'ok   ' if ok else 'DRIFT'} {name}: got {got!r}" + ("" if ok else f" want {want!r}"))


def near(name, got, want, rel):
    global drift
    ok = abs(got - want) <= rel * want
    drift += not ok
    print(f"{'ok   ' if ok else 'DRIFT'} {name}: got {got:.3f} want {want} ±{rel:.0%}")


def git(repo, *args):
    r = subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else None


def a03_frankensim():
    if not os.path.isdir(f"{FSIM}/.git"):
        print("SKIP  A03 frankensim: repo absent")
        return
    check("FF-SIM-00 full id resolves", git(FSIM, "rev-parse", "--verify", f"{SIM_PIN}^{{commit}}"), SIM_PIN)
    check("FF-SIM-00 tree", git(FSIM, "rev-parse", f"{SIM_PIN}^{{tree}}"), SIM_TREE)
    check("FF-SIM-00 commit date", git(FSIM, "show", "-s", "--format=%cs", SIM_PIN), "2026-11-27")
    check("FF-SIM-00 on no remote branch", git(FSIM, "branch", "-r", "--contains", SIM_PIN), "")
    check("FF-SIM-00 in no tag", git(FSIM, "tag", "--contains", SIM_PIN), "")
    mb = git(FSIM, "merge-base", SIM_PIN, SIM_ORIGIN)
    check("FrankenSim pin ahead of origin head", git(FSIM, "rev-list", "--count", f"{mb}..{SIM_PIN}"), "167")
    check("FrankenSim origin head ahead of pin", git(FSIM, "rev-list", "--count", f"{mb}..{SIM_ORIGIN}"), "401")
    same = sum(git(FSIM, "rev-parse", f"{SIM_PIN}:crates/{p}") == git(FSIM, "rev-parse", f"{SIM_ORIGIN}:crates/{p}")
               is not None and git(FSIM, "rev-parse", f"{SIM_PIN}:crates/{p}") is not None for p in LIFTS)
    check("§31.7 lift origin blobs identical at origin head (of 15)", same, 15)
    for p in ["LICENSE", "rust-toolchain.toml", "constellation.lock"]:
        check(f"FrankenSim {p} identical", git(FSIM, "rev-parse", f"{SIM_PIN}:{p}") ==
              git(FSIM, "rev-parse", f"{SIM_ORIGIN}:{p}"), True)
    check("FrankenSim Cargo.lock differs", git(FSIM, "rev-parse", f"{SIM_PIN}:Cargo.lock") !=
          git(FSIM, "rev-parse", f"{SIM_ORIGIN}:Cargo.lock"), True)
    ns = git(FSIM, "diff", "--numstat", SIM_PIN, SIM_ORIGIN, "--", "data/matdb/seed-v1").splitlines()
    check("seed-v1 files differing", len(ns), 33)
    check("seed-v1 +/- lines", (sum(int(l.split()[0]) for l in ns), sum(int(l.split()[1]) for l in ns)), (147, 291))
    kib = {l.split(": ")[0]: int(l.split(": ")[1]) for l in git(FSIM, "count-objects", "-v").splitlines()}
    near("FrankenSim repository GiB (packed + loose; volatile)", (kib["size-pack"] + kib["size"]) / 2**20, 0.86, 0.25)


def a03_fa():
    if not os.path.isdir(f"{FA}/.git"):
        print("SKIP  A03/EC-18 franken_accounting: repo absent")
        return
    check("FF-FA-00 full id resolves", git(FA, "rev-parse", "--verify", f"{FA_PIN}^{{commit}}"), FA_PIN)
    check("FF-FA-00 tree", git(FA, "rev-parse", f"{FA_PIN}^{{tree}}"), FA_TREE)
    check("FF-FA-00 commit date", git(FA, "show", "-s", "--format=%cs", FA_PIN), "2026-11-27")
    check("FF-FA-00 on no remote branch", git(FA, "branch", "-r", "--contains", FA_PIN), "")
    check("FF-FA-00 in no tag", git(FA, "tag", "--contains", FA_PIN), "")
    mb = git(FA, "merge-base", FA_PIN, FA_ORIGIN)
    check("FA pin ahead of origin head", git(FA, "rev-list", "--count", f"{mb}..{FA_PIN}"), "22")
    check("FA origin head ahead of pin", git(FA, "rev-list", "--count", f"{mb}..{FA_ORIGIN}"), "51")
    for p in ["registries/exit_codes.toml", "LICENSE", "rust-toolchain.toml"]:
        check(f"FA {p} identical", git(FA, "rev-parse", f"{FA_PIN}:{p}") == git(FA, "rev-parse", f"{FA_ORIGIN}:{p}"),
              True)
    for p in ["README.md", "Cargo.lock", "crates/fa/src/external_subledger.rs", "crates/fa/src/consolidation.rs"]:
        a, b = git(FA, "rev-parse", f"{FA_PIN}:{p}"), git(FA, "rev-parse", f"{FA_ORIGIN}:{p}")
        check(f"FA {p} differs", a is not None and b is not None and a != b, True)
    for rev in (FA_PIN, FA_ORIGIN):
        lock = git(FA, "show", f"{rev}:Cargo.lock") or ""
        check(f"FA Cargo.lock pins asupersync 78b64636 at {rev[:10]}", "78b64636" in lock, True)
    readme = (git(FA, "show", f"{FA_PIN}:README.md") or "").splitlines()
    hits = [i + 1 for i, l in enumerate(readme) if "fa-76hy" in l]
    check("FA README fa-76hy lines 2397 and 2901 at pin", {2397, 2901} <= set(hits), True)
    check("FA README:16 reports RED at 46e48c36102d", "46e48c36102d" in readme[15] and "RED" in readme[15], True)
    kib = {l.split(": ")[0]: int(l.split(": ")[1]) for l in git(FA, "count-objects", "-v").splitlines()}
    near("FA repository GiB (packed + loose; volatile)", (kib["size-pack"] + kib["size"]) / 2**20, 0.08, 0.25)


OTHER_REVS = [("asupersync", "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"),
              ("asupersync", "9c64d5d890577de8d5ae414adf8250c14bc196bd"),
              ("asupersync", "78b64636e99fea4ea2d868096576021dd3b8e519"),
              ("asupersync", "791a2e356356bf21b4e3c9af5d5f8283a06fd60d"),
              ("frankensqlite", "2fd94f0f7a7525f4676f46830df2226406b5f74c"),
              ("frankensqlite", "9433883bb38c2c7290326eb85f8bfc111b4717d4"),
              ("franken_mining", "4cf651d639433dbab0f3e8c87cd2eea8c78d8b84"),
              ("frankensim", "d7cae69f9c3dd5ffe596a1737eb9ddbf336917cf"),
              ("franken_accounting", "46e48c36102d8699cdfa98db889161903c065f27")]


def a03_other_revs():
    for repo, rev in OTHER_REVS:
        path = f"{HOME}/projects/{repo}"
        if not os.path.isdir(f"{path}/.git"):
            print(f"SKIP  {repo} {rev[:10]}: repo absent")
            continue
        published = bool(git(path, "branch", "-r", "--contains", rev) or git(path, "tag", "--contains", rev))
        check(f"{repo} {rev[:10]} on a remote branch or tag", published, True)
    if os.path.isdir(f"{HOME}/projects/asupersync/.git"):
        check("asupersync v0.7.0 tag commit", git(f"{HOME}/projects/asupersync", "rev-parse", "v0.7.0^{commit}"),
              OTHER_REVS[0][1])


def hhi(shares):
    return sum(s * s for s in shares)


def ec05_ec23():
    # receipts_not_capacity: equal 100 kt receipts at 50% and 95% utilisation.
    caps = [Fraction(100) / Fraction(1, 2), Fraction(100) / Fraction(95, 100)]
    check("receipts_not_capacity capacities (kt, 2 dp)", [round(float(c), 2) for c in caps], [200.0, 105.26])
    # mill_universe_fringe: eight reachable sawmills, five retained by receipts.
    mills = [100] * 5 + [50] * 3
    retained = sorted(mills, reverse=True)[:5]
    fringe = sorted(mills, reverse=True)[5:]
    cap = min(retained)
    out_of_radius = 0
    check("fringe row (remainder kt, facilities, cap kt)", (sum(fringe), len(fringe), cap), (150, 3, 100))
    check("conservation retained+fringe+out_of_radius = frame", sum(retained) + sum(fringe) + out_of_radius,
          sum(mills))
    check("dropping the fringe row breaks conservation (271)", sum(retained) + out_of_radius != sum(mills), True)
    total = Fraction(sum(mills))
    pct = lambda q: Fraction(100) * q / total
    true = hhi([pct(q) for q in mills])
    lo = hhi([pct(q) for q in retained])  # atomistic fringe
    rem, conc = Fraction(sum(fringe)), []
    while rem > 0:  # fringe packed into facilities of at most cap
        conc.append(min(rem, cap)); rem -= conc[-1]
    hi = hhi([pct(q) for q in retained] + [pct(q) for q in conc])
    trunc = hhi([Fraction(100) * q / sum(retained) for q in retained])
    check("HHI true / lower / upper / truncated (2 dp)",
          tuple(round(float(x), 2) for x in (true, lo, hi, trunc)), (1360.95, 1183.43, 1479.29, 2000.0))
    check("true HHI inside [lower, upper]", lo <= true <= hi, True)


a03_frankensim()
a03_fa()
a03_other_revs()
ec05_ec23()
print(f"drift={drift}")
sys.exit(8 if drift else 0)
