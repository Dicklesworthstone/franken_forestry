#!/usr/bin/env python3
"""B1 substrate probe (read-only). Run: python3 -I b1_substrate_probe.py [PROJECTS_DIR]

1. asupersync versions resolved in each sibling Cargo.lock.
2. For selected FrankenSim crates: transitive in-workspace dependency closure and whether it
   reaches fs-qty (nightly generic_const_exprs), fs-exec, or asupersync (runtime identity).
Never writes anything; never runs cargo.
"""
import os
import sys
import tomllib

ROOT = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser("~/projects")

REPOS = ["frankensqlite", "frankenscipy", "franken_numpy", "frankenpandas", "franken_networkx",
         "frankentorch", "fastmcp_rust", "frankensearch", "frankentui", "frankenlife",
         "franken_accounting", "franken_robotics", "frankensim", "franken_mining"]


def lock_versions(repo):
    path = os.path.join(ROOT, repo, "Cargo.lock")
    if not os.path.exists(path):
        return None
    with open(path, "rb") as fh:
        data = tomllib.load(fh)
    return sorted({p["version"] for p in data.get("package", []) if p["name"] == "asupersync"})


def crate_deps(sim, crate):
    path = os.path.join(sim, "crates", crate, "Cargo.toml")
    if not os.path.exists(path):
        return None
    with open(path, "rb") as fh:
        data = tomllib.load(fh)
    deps = set(data.get("dependencies", {}).keys())
    # Target-specific tables (fs-exec declares asupersync only under cfg(not(wasm32))).
    for tgt in data.get("target", {}).values():
        deps |= set(tgt.get("dependencies", {}).keys())
    return deps


def closure(sim, crate):
    seen, stack = set(), [crate]
    external = set()
    while stack:
        c = stack.pop()
        if c in seen:
            continue
        seen.add(c)
        deps = crate_deps(sim, c)
        if deps is None:
            external.add(c)
            continue
        for d in deps:
            if d.startswith("fs-"):
                stack.append(d)
            else:
                external.add(d)
    seen.discard(crate)
    return seen, external


def main():
    print("== asupersync versions per Cargo.lock")
    for r in REPOS:
        print(f"{r:20s} {lock_versions(r) if (v := lock_versions(r)) is not None else 'no lock'}")
    sim = os.path.join(ROOT, "frankensim")
    print("\n== FrankenSim closures (in-workspace fs-* deps; flags)")
    for c in ["fs-math", "fs-blake3", "fs-rand", "fs-eproc", "fs-atmo", "fs-ivl", "fs-sparse",
              "fs-voi", "fs-robust", "fs-uq", "fs-evidence", "fs-matdb", "fs-assimilate",
              "fs-porous", "fs-thermal", "fs-system", "fs-ports", "fs-scenario"]:
        inner, ext = closure(sim, c)
        flags = []
        if "fs-qty" in inner:
            flags.append("NIGHTLY(fs-qty)")
        if "fs-exec" in inner:
            flags.append("fs-exec")
        if "asupersync" in ext:
            flags.append("ASUPERSYNC")
        if "fsqlite" in ext:
            flags.append("fsqlite")
        print(f"{c:14s} closure={len(inner):3d} flags={','.join(flags) or 'stable-liftable'}"
              f" ext={sorted(ext)[:6]}")


if __name__ == "__main__":
    main()
