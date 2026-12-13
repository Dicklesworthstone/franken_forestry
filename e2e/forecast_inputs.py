"""Restart and evidence controls run by wp08_forecast_m0.sh on a private fixture."""

from concurrent.futures import ThreadPoolExecutor
import datetime
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

binary, probe, root, log, sources, specs = sys.argv[1:]
inputs, questions = json.loads(sources), json.loads(specs)
work = Path(root) / "controls"
store = work / "store"
shutil.copytree(Path(root) / "store", store)
env = dict(os.environ, FFOREST_STORE=str(store))
day = 86_400_000_000
question = questions["ttpt"]
checks = 0
controls = 50


def tree():
    h = hashlib.sha256()
    for path in sorted(store.rglob("*")):
        if path.is_symlink():
            raise ValueError("unexpected symlink in fixture")
        data = b"" if path.is_dir() else path.read_bytes()
        h.update(json.dumps([str(path.relative_to(store)), path.is_dir(), len(data)]).encode())
        h.update(data)
    return h.hexdigest()


def inspect(step="inspect"):
    return json.loads(subprocess.check_output([probe, step, work], env=env, timeout=60))


def cli(*args, code=0, **changes):
    result = subprocess.run(
        [binary, "forecast", *args, "--world", "real:public", "--json"],
        env={**env, **changes}, capture_output=True, timeout=60,
    )
    if result.returncode != code:
        raise AssertionError((args, code, result.returncode, result.stdout, result.stderr))
    return json.loads(result.stdout)


def check(step, expected, observed, before, after, code=0, **evidence):
    global checks
    if not step.endswith("_stored") and before != after:
        raise AssertionError((step, "unexpected mutation", before, after))
    bead = "ff-wp-08-w8c.4"
    if step.startswith("resolve_"):
        bead = "ff-wp-08-w8c.11"
    elif step.startswith("backfill_"):
        bead = "ff-wp-08-w8c.12"
    row = dict(ts=datetime.datetime.now(datetime.timezone.utc).isoformat(), bead=bead,
               step=step, expected=expected, observed=observed,
               before=before, after=after, exit_code=code,
               input_sha256=hashlib.sha256((step + sources + specs).encode()).hexdigest(),
               verdict="pass" if expected == observed else "fail", **evidence)
    with open(log, "a", encoding="utf-8") as out:
        print(json.dumps(row, sort_keys=True), file=out)
    if expected != observed:
        raise AssertionError(row)
    checks += 1


def register(token, *flags, q=question, **kw):
    return cli("register", "--question", q, "--baseline", token, "--rule", "strict",
               "--dist", '{"Closed":{"Normal":{"mu":32,"sd":2}}}', *flags, **kw)


unused = work / "uninitialized"
refused = register("persistence", code=5, FFOREST_STORE=str(unused))
check("no_store", ["FFOREST-REF-245", False], [refused["code"], unused.exists()], None, None, 5)
unused.mkdir()
refused = register("persistence", code=3, FFOREST_STORE=str(unused))
check("no_genesis", ["FFOREST-REF-221", []], [refused["code"], list(unused.iterdir())], None, None, 3)

for step, token, code, number, changes in [
    ("empty", "persistence", 3, 224, {"FFOREST_INFO_SET": inputs["empty"]}),
    ("unknown", "seasonal", 3, 224, {"FFOREST_INFO_SET": "ab" * 32}),
    ("no_season", "seasonal", 3, 224, {"FFOREST_INFO_SET": inputs["gap"]}),
    ("bad_unit", "persistence", 3, 224, {"FFOREST_INFO_SET": inputs["conflict"]}),
    ("ambiguous", "persistence", 3, 224, {"FFOREST_INFO_SET": inputs["ambiguous"]}),
    ("wrong_institution", "reference:absent", 3, 224, {}),
    ("late", "persistence", 3, 222, {"FFOREST_LEDGER_CLOCK_US": str(questions["clock_late_us"])}),
    ("reserved_author", "persistence", 3, 235, {"FFOREST_PRINCIPAL": "baseline:persistence"}),
    ("no_principal", "persistence", 3, 235, {"FFOREST_PRINCIPAL": ""}),
]:
    initial = inspect()["head"]
    digest = tree()
    refused = register(token, code=code, **changes)
    final = inspect()["head"]
    check(step, ["FFOREST-REF-" + str(number), digest, initial],
          [refused["code"], tree(), final], initial, final, code)

missing = {"Closed": {"Dirac": {"at": {"mantissa": "37", "scale": 0, "unit": 1}, "basis": "fa" * 32}}}
head = inspect()["head"]
digest = tree()
refusal = cli("register", "--question", question, "--baseline", "persistence", "--rule", "strict",
              "--dist", json.dumps(missing, sort_keys=True, separators=(",", ":")), "--dry-run", code=3)
check("missing_external_basis", ["FFOREST-REF-239", digest], [refusal["code"], tree()],
      head, inspect()["head"], 3)

for token, value, vintage in [
    ("persistence", 37, "last"), ("seasonal", 29, "prior-year"),
    ("reference:published", None, None)
]:
    before = inspect()
    digest = tree()
    preview = register(token, "--dry-run")
    check(token + "_preview", [True, digest], [preview["dry_run"], tree()],
          before["head"], inspect()["head"])
    committed = register(token)
    after = inspect()
    b, c = after["records"][-2:]
    expected = [len(before["records"]) + 2, preview["id"], preview["baselines"],
                inputs["info"], inputs["info"], inputs["question"], 1, value, vintage, True]
    observed = [len(after["records"]), c["id"], [b["id"]], b["info"], c["info"],
                c["question"], c["seq"] - b["seq"], b["at"], b["vintage"],
                c["baselines"] == committed["baselines"] == [b["id"]] and
                committed["id"] == c["id"] and b["question"] == c["question"]]
    expected.append(2)
    observed.append(after["head"][0][1] - before["head"][0][1])
    if value is not None:
        expected.append({"mantissa": str(value), "scale": 0, "unit": 1})
        observed.append(b["dist"]["Closed"]["Dirac"]["at"])
    if value is None:
        expected.append({"Closed": {"Normal": {"mu": 41, "sd": 3}}})
        observed.append(b["dist"])
    check(token + "_stored", expected, observed, before["head"], after["head"],
          author=b["author"], distribution=b["dist"], dist_digest=b["dist_digest"])
    if token == "persistence":
        original_baseline = b["id"]
    retry = register(token, q=inputs["question"])
    check(token + "_retry", committed, retry, after["head"], inspect()["head"])

inspect("sign_head")
head = inspect()["head"]
rows = cli("ledger")["records"]
live = [r for r in rows if r["info_set"] == inputs["info"]]
witness_time = questions["clock_early_us"] + 5 * day
check("signed_pairs", [["eligible", witness_time, witness_time]] * 6,
      [[r["eligibility"], r["witness_bounds"]["lo"], r["witness_bounds"]["hi"]] for r in live],
      head, inspect()["head"])
pages = []
for cursor in range(len(rows)):
    page = cli("ledger", "--limit", "1", "--cursor", str(cursor))
    pages.extend(page["records"])
check("pages", [len(rows), True], [len(pages), pages == rows], head, inspect()["head"])
hi = questions["clock_early_us"] + 44 * day
for offset in (0, 1):
    slots = cli("due", "--lane", "bcts.auction", "--now", str(hi + offset))["slots"]
    check("lot_" + str(offset), [[hi, bool(offset)]] * 2,
          [[s["expected_available"]["hi"], s["overdue"]] for s in slots], head, inspect()["head"])

boot_info = store / "info" / (inspect()["records"][0]["info"] + ".json")
boot_info.rename(work / "held-boot")
slots = cli("due", "--lane", "bcts.auction", "--now", str(hi + 1))["slots"]
check("lot_unknown", [[None, None]] * 2,
      [[s["expected_available"], s["overdue"]] for s in slots], head, inspect()["head"])
(work / "held-boot").replace(boot_info)


def read_id():
    return register("persistence", "--dry-run", q=inputs["question"])["id"]


digest = tree()
original = read_id()
check("warm_preview", digest, tree(), head, inspect()["head"])
preimage = store / "questions" / (inputs["question"] + ".json")
preimage.rename(work / "held-question")
preimage.write_text(questions["ppi"], encoding="utf-8")
digest = tree()
for step, spec, flags in [
    ("question_conflict", inputs["question"], ()),
    ("question_conflict_id_preview", inputs["question"], ("--dry-run",)),
    ("question_conflict_json_preview", question, ("--dry-run",)),
    ("question_conflict_json", question, ()),
]:
    bad = register("persistence", *flags, q=spec, code=8)
    check(step, ["FFOREST-REF-218", digest], [bad["code"], tree()], head, inspect()["head"], 8)
(work / "held-question").replace(preimage)
cache = store / "forecast_questions.p8.json"
cache.rename(work / "old-cache")
check("cache_absent", original, read_id(), head, inspect()["head"])
cache.write_bytes(b"[")
digest = tree()
with ThreadPoolExecutor(max_workers=2) as pool:
    recovered = list(pool.map(lambda _: read_id(), range(2)))
check("cache_damaged", [[original, original], digest], [recovered, tree()], head, inspect()["head"])
(work / "old-cache").replace(cache)
prior = register("persistence", "--dry-run")
alt = register("persistence", "--dry-run", FFOREST_INFO_SET=inputs["alternate"])
check("history_changes", [True, True], [alt["id"] != original, alt["baselines"] != prior["baselines"]],
      head, inspect()["head"])
inspect("future")
head = inspect()["head"]
future = register("persistence", "--dry-run")
check("future_invariant", [original, [original_baseline]], [future["id"], future["baselines"]],
      head, inspect()["head"])
info = store / "info" / (inputs["info"] + ".json")
info.rename(work / "held-info")
head = inspect()["head"]
lost = [r for r in cli("ledger")["records"] if r["info_set"] == inputs["info"]]
check("manifest_missing", [["ineligible", "FFOREST-REF-225"]] * 6,
      [[r["eligibility"], r["eligibility_refusal"]] for r in lost], head, inspect()["head"])
info.write_bytes(b"[]")
check("manifest_changed", "FFOREST-REF-218", cli("ledger", code=8)["code"], head, inspect()["head"], 8)
(work / "held-info").replace(info)
proof = inspect("evidence")
inspect("sign_head")
head = inspect()["head"]
rows = cli("ledger")["records"]
for step in ("proof_empty", "proof_unknown", "proof_late", "proof_post_cut"):
    selected = [r for r in rows if r["info_set"] == proof[step]]
    expected = ["eligible", None, True] if step == "proof_empty" else ["ineligible", "FFOREST-REF-225", True]
    check(step, [expected] * 2,
          [[r["eligibility"], r["eligibility_refusal"], r["witness"] is not None] for r in selected],
          head, inspect()["head"], manifest=proof[step])
# Each command reopens the store. The confirmation binds the forecast
# head, so a retry after a successful append needs a fresh preview.
snapshot = inspect("stage_resolve_snapshot")["snapshot"]
head = inspect()["head"]
digest = tree()
resolve = ("resolve", "--question", inputs["question"])
preview = cli(*resolve, "--dry-run")
check("resolve_preview", [snapshot, digest], [preview["snapshot"], tree()], head, inspect()["head"])
first = cli(*resolve, "--confirm", preview["confirm_digest"])
after = inspect()["head"]
check("resolve_stored", [snapshot, True],
      [first["resolution"]["snapshot"], head != after], head, after)
digest = tree()
stale = cli(*resolve, "--confirm", preview["confirm_digest"], code=8)
check("resolve_stale", ["FFOREST-REF-218", digest], [stale["code"], tree()],
      after, inspect()["head"], 8)
again = cli(*resolve, "--dry-run")
retry = cli(*resolve, "--confirm", again["confirm_digest"],
            FFOREST_LEDGER_CLOCK_US=str(questions["clock_early_us"] + day))
check("resolve_retry", [first["record"], first["resolution"], digest],
      [retry["record"], retry["resolution"], tree()], after, inspect()["head"])
resolved = cli("ledger", "--question", inputs["question"])["records"]
expected_ids = sorted(r["id"] for r in rows if r["question"] == inputs["question"])
check("resolve_ledger", [True, expected_ids],
      [bool(resolved), sorted(r["id"] for r in resolved if r["resolved"])], after, inspect()["head"])
slots = cli("due", "--now", str(questions["now_due_us"]))["slots"]
check("resolve_due", [], [s["forecast_id"] for s in slots if s["question"] == inputs["question"]],
      after, inspect()["head"])

# An older publication imported after settlement must leave the score pinned.
late = inspect("stage_resolve_backfill")["snapshot"]
head = inspect()["head"]
digest = tree()
preview = cli(*resolve, "--dry-run")
check("backfill_preview", [snapshot, True, digest],
      [preview["snapshot"], late != snapshot, tree()], head, inspect()["head"])
conflict = cli(*resolve, "--confirm", preview["confirm_digest"], code=6)
after = inspect()["head"]
# CELL-CLAIM and CELL-FCST must each advance exactly once.
starts = {cell: seq for cell, seq, _ in head}
changes = [[cell, seq - starts[cell]] for cell, seq, _ in after]
check("backfill_stored", ["FFOREST-REF-270", [[2, 1], [3, 1]]],
      [conflict["code"], changes], head, after, 6)
digest = tree()
again = cli(*resolve, "--dry-run")
retry = cli(*resolve, "--confirm", again["confirm_digest"])
check("backfill_retry", [first["record"], first["resolution"], [late], digest],
      [retry["record"], retry["resolution"], [r["snapshot"] for r in retry["restated"]], tree()],
      after, inspect()["head"])

if checks != controls:
    raise AssertionError(f"executed {checks} of {controls} controls")
