"""Run the issued timber handoffs on RCH, standalone or as Cargo's episode_value runner."""
import argparse
import base64
import hashlib
import io
import json
import subprocess
import sys
import tempfile
import zipfile
from contextlib import contextmanager
from functools import partial
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fa_scratch
import mill_cash_fa
import next_cut
import verified_cut

ARCHIVE = "af5bffb5303492dcea46bff8a524feba7453afcd782b76b8bd6c92196d6cc7e0"
TWO = ["--mills", "43", "10", "1000", "2", "A:320:10:3200:61", "B:321:10:3200:61"]
THREE = [*TWO[:-1], "B:320:10:3200:61", "C:320:10:3200:475"]


def archives():
    data = (fa_scratch.ROOT / "docs/delivery/artifacts" / ARCHIVE).read_bytes()
    if hashlib.sha256(data).hexdigest() != "0d64ae441ee0b3dd10a09e77cac4a9100a1e9ee4fe7d7d173f5269be72c4138a":
        raise ValueError("wrong saved timber export")
    return json.loads(data)["cases"]


def handoff_dir():
    # Shared macOS volumes can add AppleDouble files next to every receipt.
    # Keep only these small fixtures on local storage. The verifier must
    # still reject any extra entry, including hidden ones, in a handoff.
    return tempfile.TemporaryDirectory(dir="/private/tmp" if sys.platform == "darwin" else None)


def restore_handoffs(root):
    cases = archives()
    for name in ("deadline", "staggered", "joint"):
        folder = root / name
        (folder / "proof").mkdir(parents=True)
        with zipfile.ZipFile(io.BytesIO(base64.b64decode(cases[name]["archive_base64"]))) as z:
            for member in z.namelist():
                target = (folder / member).resolve()
                assert target.is_relative_to(folder.resolve())
                target.write_bytes(z.read(member))
        fa_scratch.inspect_comparison((folder / "trusted.json").read_bytes(), folder / "proof")


def fixtures(root, exe):
    restore_handoffs(root)
    for name, bids in [
        ("pair", "A:320:10:1600:30 B:320:10:1600:61 --debtors P:1200000:0:0:0:0:0:A Q:1200000:0:0:0:0:0:B"),
        ("trio", ("A:320:10:1000:61 B:320:10:1000:61 C:320:10:1200:61 --debtors "
                  "P:660000:0:0:0:0:0:A Q:660000:0:0:0:0:0:B R:720000:0:0:0:0:0:C"))]:
        raw = subprocess.check_output([exe, "--mills", "--funds", "1470100", "100", "43", "10",
                                       "1000", "2", *bids.split()], timeout=120)
        (root / (name + ".json")).write_bytes(raw)


def check(root, native, verifier, *, exe):
    def args(name, stage, bids):
        return [str(root / name / "trusted.json"), str(root / name / "proof"), stage,
                str(root / ("trio.json" if name == "joint" else "pair.json")), "nominal", *bids]

    def run(name, stage, bids, cash, payment, rooms):
        cmd = args(name, stage, bids)
        inputs = verified_cut.preflight(cmd)
        result = verified_cut.reprice(native, verifier, cmd, exe=exe, inputs=inputs)
        proof = result["proof"]
        snapshot = result["snapshot"]
        assert proof["cash_cents"] == snapshot["owner"]["collected_cents"] == cash
        assert proof["open_cents"] == sum(i["open_cents"] for i in result["open_timber"]) == 960000-cash
        assert snapshot["owner"]["second_opening_cents"] == 700100+cash
        assert [b["room_cents"] for b in snapshot["buyers"]] == rooms
        joint = snapshot["contingency"]
        assert joint["payment_cents"] == payment, (name, stage, joint)
        assert joint["status"] == ("conditional" if payment else "ready")
        assert sum(p["payment_cents"] for p in joint["payments"]) == payment
        mills = [bid.split(":")[0] for bid in bids[5:]]
        loads = [p["automatic"]["assigned_tonnes"] for p in joint["plans"]]
        assert len(loads) == len(mills) + 1
        for i, assignment in enumerate(loads):
            assert sorted(assignment) == sorted(mills) and sum(assignment.values()) == 3200
            if i:
                assert assignment[mills[i - 1]] == 0
        summary = {"proof": proof, "owner": snapshot["owner"], "room": rooms, "open": result["open_timber"],
                   "payment": payment, "fallbacks": loads,
                   "source": result["prior_report_sha256"], "replay": snapshot["report_sha256"]}
        print("REPRICE", name, stage, json.dumps(summary, sort_keys=True, separators=(",", ":")))
        return result

    issued = run("staggered", "invoiced", TWO, 0, 483200, [720000, 720000])
    paid = run("staggered", "conditional", TWO, 720000, 3200, [1200000, 960000])
    final = run("staggered", "closing", TWO, 960000, 0, [1200000, 1200000])
    assert final["proof"]["new_cash_cents"] == 240000
    old = run("deadline", "closing", TWO, 720000, 3200, [1200000, 960000])
    assert old["snapshot"] == paid["snapshot"]
    [item] = paid["open_timber"]
    [extra] = paid["snapshot"]["contingency"]["payments"]
    assert extra["invoice"] == item["invoice"] and extra["debtor"] == "Q"
    assert extra["open_cents"] == 240000 and extra["remaining_cents"] == 236800
    assert [r["snapshot"]["when"]["day"] for r in (issued, paid, final)] == [1, 30, 61]
    ready = run("staggered", "conditional", THREE[:-1], 720000, 0, [1200000, 960000])
    assert ready["proof"] == paid["proof"] and ready["prior_report_sha256"] == paid["prior_report_sha256"]
    assert ready["snapshot"]["report_sha256"] != paid["snapshot"]["report_sha256"]
    joint = run("joint", "conditional", THREE, 403800, 0, [523800, 523800, 436200])
    assert len(joint["open_timber"]) == 4
    previous = json.loads((root / "joint/trusted.json").read_bytes())["example"]["early_payment"]["offer"]
    assert [(p["closed"], p["automatic"]["assigned_tonnes"]) for p in previous["plans"]] == [
        (r["closed"], r["best_complete_now"]["assigned_tonnes"]) for r in joint["snapshot"]["cases"]]
    assert all(r["best_complete_now"]["funding"]["funded_choice"] == "harvest"
               for r in joint["snapshot"]["cases"])
    original = next_cut.run(native, partial(mill_cash_fa.audit, exe=exe), exe,
                            [str(root / "pair.json"), "nominal", "--by-day", "61", *TWO])
    assert original["snapshots"][0]["cases"] == issued["snapshot"]["cases"]
    assert original["snapshots"][-1]["cases"] == final["snapshot"]["cases"]
    print("REPRICE ORIGINAL PASS first=matching closing=matching joint=4")

    # The proof directory is still external while the verifier is building.
    # Swap a later receipt after inspecting the inputs to an earlier decision.
    cmd = args("staggered", "invoiced", TWO)
    inputs = verified_cut.preflight(cmd)
    proof = Path(cmd[1])
    receipt = proof / "closing.receipt"
    saved = receipt.read_bytes()
    try:
        receipt.write_bytes((proof / "invoiced.receipt").read_bytes())
        try:
            verified_cut.reprice(native, verifier, cmd, exe=exe, inputs=inputs)
        except ValueError as error:
            assert "changed closing.receipt" in str(error), str(error)
        else:
            raise AssertionError("accepted a receipt replaced after preflight")
    finally:
        receipt.write_bytes(saved)
    print("REPRICE PREFLIGHT PASS replaced_closing_receipt=rejected")

    wrong = args("staggered", "conditional", TWO)
    wrong[3] = str(root / "trio.json")
    tests = [(wrong, "wrong prior sale"), (args("deadline", "conditional", TWO), "no such certified stage")]

    @contextmanager
    def altered(name, reason):
        cmd = args(name, "conditional", THREE if name == "joint" else TWO)
        doc = json.loads(Path(cmd[0]).read_bytes())
        yield doc["example"]
        cmd[0] = str(root / f"bad-{len(tests)}.json")
        Path(cmd[0]).write_text(json.dumps(doc))
        tests.append((cmd, reason))

    with altered("joint", "wrong invoice posting order") as example:
        p, q = example["deliveries"][:2]
        assert p["applied_cents"] == q["applied_cents"] == 163800
        p["receipt"], q["receipt"] = q["receipt"], p["receipt"]
    with altered("staggered", "changed early application") as example:
        example["deliveries"][1]["applied_cents"] -= 1
    with altered("staggered", "changed audited prior statement") as example:
        example["checked_sale"]["buyers"][0]["limit_cents"] += 1
    with altered("staggered", "repeated journal entry") as example:
        a, b = example["deliveries"]
        b["receipt"]["entry"] = a["receipt"]["entry"]
    with altered("staggered", "invalid journal entry") as example:
        example["deliveries"][0]["receipt"]["entry"] = ""
    with altered("staggered", "wrong scheduled receipt sequence") as example:
        example["deliveries"][0]["receipt"]["recorded_at"] = example["early_payment"]["before_at"] + 1
    with altered("joint", "mismatch in tonnes") as example:
        first, second = example["deliveries"][1:3]
        assert first["mill"] == second["mill"] == "B"
        first["tonnes"] -= 1
        second["tonnes"] += 1
    for cmd, reason in tests:
        try:
            verified_cut.reprice(native, verifier, cmd, exe=exe)
        except ValueError as e:
            assert reason in str(e), str(e)
        else:
            raise AssertionError(reason)
        print("REPRICE REFUSED", reason)


def check_closed_sale(root, native, programs, exe):
    """Same gross and invoice slots, but a different buyer and payment day."""
    bids = ["--mills", "43", "10", "1000", "2", "A:320:10:3200:61", "B:320:10:3200:61"]
    request = ["receipt_pv:A", "--mills", "--funds", "1470100", "100", *bids[1:5],
               "A:320:10:3200:30", bids[-1], "--debtors", "P:1200000:0:0:0:0:0:A", "Q:1200000:0:0:0:0:0:B"]
    prior = root / "sale.json"
    _, command = fa_scratch.mill_command(request)
    prior.write_bytes(subprocess.check_output([exe, *command], timeout=120))
    check = partial(mill_cash_fa.audit, exe=exe)
    for selector, buyer, paid, need in [
            ("nominal", "P", 960000, 0), ("nominal:A", "Q", 0, 720000),
            ("receipt_pv:B", "P", 960000, 0), ("receipt_pv:A", "Q", 0, 720000)]:
        answer = next_cut.run(native, check, exe, [str(prior), selector, "--by-day", "30", *bids])
        assert answer["prior_choice"] == selector
        assert answer.get("prior_closed") == next_cut.assignment(selector)[1]
        issued, day30 = answer["snapshots"][0], answer["snapshots"][-1]
        assert day30["when"] == {"day": 30, "phase": "after_collections"}
        assert {b["debtor"]: b["room_cents"] for b in issued["buyers"]} == {
            b: 1200000 - (960000 if b == buyer else 0) for b in "PQ"}
        assert day30["owner"]["second_opening_cents"] == 700100 + paid
        assert day30["contingency"]["payment_cents"] == need
        assert [case["closed"] for case in day30["cases"]] == [None, "A", "B"]
        print("FIRST SALE", selector, buyer, "at_day_30", paid, "advance", need, flush=True)

    def rehearse(name, args, prepared):
        assert prepared["report_sha256"] == fa_scratch.sha(prior)
        assert prepared["checked_sale"]["closed"] == "A"
        assert sum(r["tonnes"] for r in prepared["deliveries"]) == 3200
        assert all(r["mill"] == "B" and r["payment_day"] == 61 for r in prepared["deliveries"])
        proof = root / name
        example = fa_scratch.session(root, programs, args, proof, prepared=prepared)
        trusted = root / (name + ".json")
        trusted.write_text(json.dumps({"example": example}))
        return [str(trusted), str(proof)]

    # The operator can have the same sale in a different byte representation.
    # A replacement during compilation must not change the journal input.
    generated = fa_scratch.prepare_mills(native, request, exe=exe)
    original = prior.read_bytes()
    assert generated["report_sha256"] == fa_scratch.sha(prior)
    saved_args = ["--from-sale", str(prior), request[0]]
    formatted = json.dumps(json.loads(original), indent=3, sort_keys=True).encode() + b"\n"
    assert formatted != original
    prior.write_bytes(formatted)
    pinned = fa_scratch.saved_input(saved_args)
    prior.write_bytes(original)
    saved = fa_scratch.prepare_mills(native, saved_args, exe=exe, saved=pinned)
    assert saved == dict(generated, report_sha256=hashlib.sha256(formatted).hexdigest())
    prior.write_bytes(formatted)
    ordinary = rehearse("ordinary", saved_args, saved)
    prior.write_bytes(original)
    try:
        verified_cut.preflight([*ordinary, "invoiced", str(prior), request[0], *bids])
    except ValueError as error:
        assert "wrong prior sale or assignment" in str(error)
    else:
        raise AssertionError("accepted a regenerated file for the saved journal")
    prior.write_bytes(formatted)
    advance_args = ["--settle-through", "61", "--early-payment", "30", "after_collections",
                    "-", "contingency", str(prior), request[0], "--by-day", "30", *bids]
    advanced = rehearse("advanced", advance_args, fa_scratch.prepare_mills(native, advance_args, exe=exe))
    for pair, stage, day, paid, need in [(ordinary, "invoiced", 1, 0, 720000),
                                          (ordinary, "closing", 61, 960000, 0),
                                          (advanced, "conditional", 30, 720000, 0),
                                          (advanced, "closing", 61, 960000, 0)]:
        cmd = [*pair, stage, str(prior), request[0], *bids]
        replay = verified_cut.reprice(native, programs[1], cmd, exe=exe)
        point = replay["snapshot"]
        assert replay["prior_closed"] == "A" and replay["prior_invoiced_cents"] == 960000
        assert replay["proof"]["cash_cents"] == paid and point["when"]["day"] == day
        assert point["owner"]["second_opening_cents"] == 700100 + paid
        assert {b["debtor"]: b["room_cents"] for b in point["buyers"]} == {"P": 1200000, "Q": 240000 + paid}
        assert all(i["debtor"] == "Q" and i["mill"] == "B" for i in replay["open_timber"])
        assert sum(i["open_cents"] for i in replay["open_timber"]) == 960000 - paid
        assert point["contingency"]["payment_cents"] == need
        if pair == advanced and stage == "closing":
            assert replay["proof"]["new_cash_cents"] == 240000
        print("FIRST SALE VERIFIED", Path(pair[1]).name, stage, day, paid, 960000 - paid, flush=True)
    for wrong in ("receipt_pv", "nominal:A", "receipt_pv:B"):
        try:
            verified_cut.preflight([*advanced, "closing", str(prior), wrong, *bids])
        except ValueError as error:
            assert "wrong prior sale or assignment" in str(error)
        else:
            raise AssertionError("accepted another assignment of the same sale")
    print("FIRST SALE PASS schedules=4 journals=2 verified=4 wrong_assignment_refused=3", flush=True)

    edited = json.loads(formatted)
    next_cut.delivery_case(edited, request[0])["invoiced_cents"] -= 1
    prior.write_text(json.dumps(edited))
    try:
        fa_scratch.prepare_mills(native, saved_args, exe=exe)
    except ValueError as error:
        assert "mismatch in invoiced_cents" in str(error), str(error)
    else:
        raise AssertionError("accepted a missing cent from the saved report")
    for tonnes in (1600, 0):
        partial_command = [f"B:320:10:{tonnes}:61" if arg == bids[-1] else arg for arg in command]
        prior.write_bytes(subprocess.check_output([exe, *partial_command], timeout=120))
        sale = fa_scratch.prepare_mills(native, saved_args, exe=exe)
        assert sale["shipped_tonnes"] == tonnes and sale["stranded_tonnes"] == 3200-tonnes
        assert sale["checked_sale"]["invoiced_cents"] == 300 * tonnes
        if not tonnes:
            assert sale["status"] == "no_positive_invoice" and not sale["report"] and not sale["fa_calls"]
    print("SAVED SALE PASS pinned_bytes=1 regenerated_refused=1 missing_cent_refused=1 partial=1600 idle=0", flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("run with assertions enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cargo-episode", type=Path, help="episode_value executable supplied by Cargo")
    parser.add_argument("--settle-closures", action="store_true", help="also create two disposable FA journals")
    args = parser.parse_args()
    supplied = args.cargo_episode
    if supplied is not None and (supplied.name != "episode_value" or not supplied.is_file()):
        parser.error("expected the episode_value example built by Cargo")
    exe = supplied.resolve() if supplied else Path(mill_cash_fa.episode()).resolve()
    print("REPRICE SOURCE", mill_cash_fa.PIN, hashlib.sha256(Path(verified_cut.__file__).read_bytes()).hexdigest(),
          flush=True)
    print("REPRICE EPISODE", fa_scratch.sha(exe), flush=True)
    with handoff_dir() as tmp, tempfile.TemporaryDirectory() as build:
        root = Path(tmp)
        fixtures(root, exe)
        if args.settle_closures:
            cli, verifier, _ = fa_scratch.binaries(Path(build))
            native = fa_scratch.native_models(Path(build))
            check_closed_sale(root, native, (cli, verifier), exe)
        else:
            native, verifier = fa_scratch.pricing_tools(Path(build))
        check(root, native, verifier, exe=exe)
