"""Disposable public loopback population for the ingest handoff test. No publisher access."""

import argparse
import json
import shutil
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools/week1"))
import store
from testsupport import Env, FixtureServer, TERMS_BODY, sha

# Publisher, release, catalog, stream, synthetic content label. Independent of the production launch list.
POPULATION = (
    ("tamu.ttpt", "2026-01", "tx.tfs.ttpt", "tx.ttpt.pine_saw", "pine-old"),
    ("tamu.ttpt", "2026-03", "tx.tfs.ttpt", "tx.ttpt.pine_saw", "pine-new"),
    ("ldaf.quarterly", "2026-Q1", "ldaf.quarterly", "la.ldaf.pine_saw", "val-q1"),
    ("ldaf.quarterly", "2026-Q2", "ldaf.quarterly", "la.ldaf.pine_saw", "val-q2"),
    ("bls.ppi_wpu0811", "2026-02", "bls.ppi", "bls.ppi.wpu0811", "ppi"),
    ("wadnr.auction_results", "sale1", "wa.dnr.sales", "wa.dnr.auction", "same-report"),
    ("wadnr.auction_results", "sale2", "wa.dnr.sales", "wa.dnr.auction", "same-report"),
    ("bcgov.bcts", "auction1", "bc.bcts", "bc.bcts.auction", "bc-results"),
    ("usfs.fiadb", "GA-2026", "fia.fiadb.ga", "ga.fia.plot_grm", "georgia"),
    ("usfs.fiadb", "TX-2026", "fia.fiadb.tx", "none", "texas"),
)
PENDING = ("bcgov.bcts", "auction1")


def require(condition, label):
    if not condition:
        raise RuntimeError(label)


def inputs(env, population):
    base = Path(env.dir)
    sources, resolvers, consumers = base / "sources.toml", base / "resolvers.toml", base / "consumers.csv"
    selections = ["**Owner review: approved** synthetic test only\n"]
    catalog, specs, contacts, rows = {}, {}, {}, []
    for pub, rel, key, stream, label in population:
        contacts[pub.split(".")[0]] = {"ua": "offline-test/1.0"}
        rows.append(dict(source_id=pub, release=rel, path="/" + label))
        state = f" | state={rel[:2]}" if pub == "usfs.fiadb" else ""
        selections.append(f"- {pub} {rel} | tier=T1 | verified=2026-11-28 | terms={env.server.base}/terms"
                          f" | catalog={key} | stream={stream} | vintage={rel}-first{state} | fixture\n")
        catalog[key] = (f'[[source]]\nkey = "{key}"\npublisher = "{pub}"\ncanonical_url = "{env.server.base}/{label}"\n'
                        f'terms_url = "{env.server.base}/terms"\n[source.licence]\ntier = "T1PublicDomain"\n')
        if stream != "none":
            specs[stream] = (f'[[resolver]]\nsource_key = "{key}"\nstream_id = "{stream}"\n'
                             'region_domain = "scratch"\ncluster_unit = "release_epoch"\nunit_basis = "fixture"\n'
                             'outcome_vintage_rule = "FirstPublicationHashed"\nexpected_lag_days = [1, 5]\ncadence = "Monthly"\n')
    env.write(rows, contacts, selections)
    sources.write_text("".join(catalog.values()))
    resolvers.write_text("".join(specs.values()))
    consumers.write_text("source_key,consumer,use\n" + "".join(
        f"{pub},BD-110,fixture completeness\n{pub},BD-114,fixture subexit\n"
        for pub in sorted({row[0] for row in population})))
    return ["--handoff", "--sources", str(sources), "--resolvers", str(resolvers), "--consumers", str(consumers)]


def exercise(out, settled=False, reverse=False):
    population = list(POPULATION)
    if reverse:
        population.reverse()
    routes = {"/" + row[-1]: {"body": row[-1].encode()} for row in population}
    routes["/terms"] = {"body": TERMS_BODY}
    routes["/bc-results"] = {"status": 503}
    with FixtureServer(routes) as server:
        env = Env(server)
        try:
            args = inputs(env, population)
            code, _, _ = env.run()
            require(code == 4, f"pending capture exit {code}")
            code, result, _ = env.run("--bootchain-inputs")
            require(code == 4 and result[-1]["summary"]["pending"] == 1, "pending exported as complete")
            if settled:
                server.routes["/bc-results"] = {"body": b"bc-results"}
                require(env.run()[0] == 0, "retry")
                code, result, _ = env.run("--bootchain-inputs")
                require(code == 0 and result[-1] == sorted({sha(p[-1].encode()) for p in population}), "bootstrap")
                (out / "boot.json").write_bytes(store.p8(result[-1]))
            before = server.requests
            code, result, err = env.run(*args)
            require(code == (0 if settled else 4), f"handoff exit {code} {err}")
            require(before == server.requests, "handoff issued requests")
            bindings = result[-1]["bindings"]
            expected = Counter((p, r, k, s, r + "-first", (p, r) == PENDING and not settled)
                               for p, r, k, s, _ in population)
            observed = Counter((b["publisher"], b["release"], b["catalog"], b["stream"], b["vintage"], "pending" in b)
                               for b in bindings)
            require(expected == observed, "release multiset")
            require(all(b["held"] == ["BD-110", "BD-114"] for b in bindings), "consumer holds")
            (out / "handoff.json").write_bytes(store.p8(result[-1]))
            for name in ("m.toml", "sources.toml", "resolvers.toml"):
                shutil.copyfile(Path(env.dir) / name, out / name)
            shutil.copytree(Path(env.root) / "mirror/week1", out / "mirror/week1")
            print(json.dumps(dict(expected=sorted(expected.elements()), observed=sorted(observed.elements()),
                                  manifest_sha256=sha(Path(env.manifest).read_bytes()), missing=list((expected-observed).elements()),
                                  handoff_sha256=sha((out / "handoff.json").read_bytes()), exit=code), sort_keys=True))
        finally:
            env.cleanup()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path, help="new scratch directory")
    parser.add_argument("--settled", action="store_true")
    parser.add_argument("--reverse", action="store_true")
    options = parser.parse_args()
    options.out.mkdir()
    exercise(options.out, options.settled, options.reverse)
