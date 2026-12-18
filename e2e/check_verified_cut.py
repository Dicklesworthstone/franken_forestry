"""Run the issued timber handoffs through real repricing with new bids on RCH."""
import base64
import hashlib
import io
import json
import subprocess
import sys
import tempfile
import zipfile
from contextlib import contextmanager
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


def fixtures(root):
    cases = archives()
    for name in ("deadline", "staggered", "joint"):
        folder = root / name
        (folder / "proof").mkdir(parents=True)
        with zipfile.ZipFile(io.BytesIO(base64.b64decode(cases[name]["archive_base64"]))) as z:
            for member in z.namelist():
                target = (folder / member).resolve()
                assert target.is_relative_to(folder.resolve())
                target.write_bytes(z.read(member))
    exe = mill_cash_fa.episode()
    for name, bids in [
        ("pair", "A:320:10:1600:30 B:320:10:1600:61 --debtors P:1200000:0:0:0:0:0:A Q:1200000:0:0:0:0:0:B"),
        ("trio", ("A:320:10:1000:61 B:320:10:1000:61 C:320:10:1200:61 --debtors "
                  "P:660000:0:0:0:0:0:A Q:660000:0:0:0:0:0:B R:720000:0:0:0:0:0:C"))]:
        raw = subprocess.check_output([exe, "--mills", "--funds", "1470100", "100", "43", "10",
                                       "1000", "2", *bids.split()], timeout=120)
        (root / (name + ".json")).write_bytes(raw)


def check(root, native, verifier):
    def args(name, stage, bids):
        return [str(root / name / "trusted.json"), str(root / name / "proof"), stage,
                str(root / ("trio.json" if name == "joint" else "pair.json")), "nominal", *bids]

    def run(name, stage, bids, cash, payment, rooms):
        result = verified_cut.reprice(native, verifier, args(name, stage, bids))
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
        summary = {"proof": proof, "owner": snapshot["owner"], "room": rooms, "open": result["open_timber"],
                   "payment": payment, "fallbacks": [p["automatic"]["assigned_tonnes"] for p in joint["plans"]],
                   "source": result["prior_report_sha256"], "replay": snapshot["report_sha256"]}
        print("REPRICE", name, stage, json.dumps(summary, sort_keys=True, separators=(",", ":")))
        return result

    issued = run("staggered", "invoiced", TWO, 0, 483200, [720000, 720000])
    paid = run("staggered", "conditional", TWO, 720000, 3200, [1200000, 960000])
    final = run("staggered", "closing", TWO, 960000, 0, [1200000, 1200000])
    old = run("deadline", "closing", TWO, 720000, 3200, [1200000, 960000])
    assert old["snapshot"] == paid["snapshot"]
    [item] = paid["open_timber"]
    [extra] = paid["snapshot"]["contingency"]["payments"]
    assert extra["invoice"] == item["invoice"] and extra["debtor"] == "Q"
    assert extra["open_cents"] == 240000 and extra["remaining_cents"] == 236800
    assert [r["snapshot"]["when"]["day"] for r in (issued, paid, final)] == [1, 30, 61]
    ready = run("staggered", "conditional", THREE[:-1], 720000, 0, [1200000, 960000])
    assert ready["snapshot"]["report_sha256"] != paid["snapshot"]["report_sha256"]
    joint = run("joint", "conditional", THREE, 403800, 0, [523800, 523800, 436200])
    assert len(joint["open_timber"]) == 4
    previous = json.loads((root / "joint/trusted.json").read_bytes())["example"]["early_payment"]["offer"]
    assert [(p["closed"], p["automatic"]["assigned_tonnes"]) for p in previous["plans"]] == [
        (r["closed"], r["best_complete_now"]["assigned_tonnes"]) for r in joint["snapshot"]["cases"]]
    assert all(r["best_complete_now"]["funding"]["funded_choice"] == "harvest"
               for r in joint["snapshot"]["cases"])
    original = next_cut.run(native, mill_cash_fa.audit, mill_cash_fa.episode(),
                            [str(root / "pair.json"), "nominal", "--by-day", "61", *TWO])
    assert original["snapshots"][0]["cases"] == issued["snapshot"]["cases"]
    assert original["snapshots"][-1]["cases"] == final["snapshot"]["cases"]
    print("REPRICE ORIGINAL PASS first=matching closing=matching joint=4")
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
            verified_cut.reprice(native, verifier, cmd)
        except ValueError as e:
            assert reason in str(e), str(e)
        else:
            raise AssertionError(reason)
        print("REPRICE REFUSED", reason)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("run with assertions enabled")
    print("REPRICE SOURCE", mill_cash_fa.PIN, hashlib.sha256(Path(verified_cut.__file__).read_bytes()).hexdigest(),
          flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        fixtures(root)
        check(root, *fa_scratch.pricing_tools(root))
