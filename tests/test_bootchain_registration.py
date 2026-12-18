"""Run the offline price registrar against frozen lines and a disposable Git witness."""
from copy import deepcopy
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(__file__).resolve().parents[1] / "tools/bootchain"
GOLD = TOOL / "goldens"
CLI = [sys.executable, "-BI", TOOL / "bootchain.py"]
LINES = (GOLD / "golden.ndjson").read_bytes().splitlines(keepends=True)


def decode(line):
    return json.loads(bytes.fromhex(json.loads(line)["body"]["Forecast"]["record"]))


def auction():
    base, candidate = map(decode, LINES[2:4])
    return dict(stream_id="bc.bcts.auction", source="bcgov.bcts", method="auction.norm.2026",
                inputs=json.loads((GOLD / "info" / (base["info_set"] + ".json")).read_bytes())[::-1],
                horizon_days=60, window=base["window"], scoring=base["scoring"], rule="Strict",
                records=[dict(author=r["author"], procedure=r["segment"]["procedure"],
                              dist=r["dist"]["Closed"], status_p=r["status_p"]) for r in (base, candidate)])


class Register(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.repo = self.root / "operator"
        self.repo.mkdir()
        self.chain = self.repo / "chain.ndjson"
        self.info = self.repo / "info"
        self.request = self.root / "batch.json"
        self.doc = json.loads((TOOL / "registration.json").read_bytes())
        self.ids = GOLD / "ids.csv"
        self.inputs = GOLD / "bd115_receipts.json"
        self.captures = self.root / "captures"
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(GIT_ALLOW_PROTOCOL="file", GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")

    def invoke(self, *argv, error=None):
        proc = subprocess.run([*CLI, *argv], env=self.env, capture_output=True, timeout=30)
        self.assertEqual(proc.returncode, {None: 0, 218: 8, 224: 3, 239: 3}[error], proc.stderr)
        if error:
            self.assertEqual(proc.stdout, b"")
            self.assertEqual(json.loads(proc.stderr)["code"], f"FFOREST-REF-{error}")
        else:
            return json.loads(proc.stdout)

    def register(self, doc, error=None, head=None, *, retain=False):
        self.request.write_bytes(doc if isinstance(doc, bytes) else json.dumps(doc, indent=2).encode())
        pin = [] if head is None else ["--expected-head", head]
        history = ["--batch-receipts", self.captures] if retain else []
        return self.invoke("register", "--batch", self.request, "--chain", self.chain,
                           "--ids-csv", self.ids, "--bd115-receipts", self.inputs, *pin, *history, error=error)

    def verify(self, error=None):
        return self.invoke("verify", "--chain", self.chain, "--info-dir", self.info,
                           "--ids-csv", self.ids, "--require-pairable", error=error)

    def history(self, error=None):
        return self.invoke("verify", "--chain", self.chain, "--info-dir", self.info, "--ids-csv", self.ids,
                           "--require-pairable", "--batch-receipts", self.captures, error=error)

    def supply(self, values):
        self.inputs = self.root / "today.json"
        self.inputs.write_text(json.dumps(sorted(values), separators=(",", ":")) + "\n")

    def test_history_binds_each_batch_even_when_information_files_repeat(self):
        self.supply(self.doc["questions"][0]["inputs"])
        first = self.register(self.doc, retain=True)
        original = self.inputs.read_bytes()
        self.supply(auction()["inputs"])
        second = self.register(dict(batch=1, questions=[auction()]), retain=True)
        self.assertEqual(self.chain.read_bytes(), b"".join(LINES[:4]))
        self.assertEqual((self.captures / "0.json").read_bytes(), original)
        self.assertEqual((self.captures / "1.json").read_bytes(), self.inputs.read_bytes())
        report = self.history()
        self.assertEqual(report.pop("verified_capture_batches"), [0, 1])
        self.assertEqual(report, self.verify())
        self.assertEqual(report["head_digest"], second["line_digests"][-1])
        self.register(dict(self.doc, batch=2), error=218, retain=True)
        self.assertFalse((self.captures / "2.json").exists())
        self.inputs.write_bytes(original)
        self.assertEqual(self.register(self.doc, retain=True), first)
        self.register(dict(self.doc, batch=9), retain=True)
        self.assertEqual(self.history()["verified_capture_batches"], [0, 1, 9])
        # The file is valid for batch 1, but not for the same info digest used by both 0 and 9.
        (self.captures / "9.json").write_bytes((self.captures / "1.json").read_bytes())
        self.history(error=218)
        before = self.chain.read_bytes()
        self.register(dict(self.doc, batch=10), error=218, retain=True)
        self.assertFalse((self.captures / "10.json").exists())
        self.assertEqual(self.chain.read_bytes(), before)

    def test_retain_requires_complete_history_and_retries_cannot_rewrite_it(self):
        self.register(self.doc)
        before = self.chain.read_bytes()
        self.register(self.doc, error=218, retain=True)
        self.history(error=218)
        self.assertFalse(self.captures.exists())
        self.captures.mkdir()
        saved = self.captures / "0.json"
        for invalid in (b"", b"{}", b'["not a digest"]', b"[]"):
            saved.write_bytes(invalid)
            self.history(error=218)
            self.register(self.doc, error=218, retain=True)
            self.assertEqual(saved.read_bytes(), invalid)
        saved.unlink()
        saved.symlink_to(self.inputs)
        self.history(error=218)
        saved.unlink()
        saved.write_bytes(self.inputs.read_bytes())
        self.assertEqual(self.history()["verified_capture_batches"], [0])
        self.supply(self.doc["questions"][0]["inputs"])
        self.register(self.doc, error=218, retain=True)
        self.assertEqual(saved.read_bytes(), (GOLD / "bd115_receipts.json").read_bytes())
        self.assertEqual(self.chain.read_bytes(), before)

    def test_interrupted_capture_publication_and_conflicting_new_batch(self):
        self.captures.mkdir()
        saved = self.captures / "0.json"
        saved.write_bytes(self.inputs.read_bytes())
        self.supply(self.doc["questions"][0]["inputs"])
        self.register(self.doc, error=218, retain=True)
        self.assertFalse(self.chain.exists())
        self.assertFalse(self.info.exists())
        identity = saved.stat().st_ino
        self.inputs = GOLD / "bd115_receipts.json"
        self.register(self.doc, retain=True)
        self.assertEqual(saved.stat().st_ino, identity)
        self.assertEqual(self.chain.read_bytes(), b"".join(LINES[:2]))
        self.assertEqual(self.history()["forecasts"], 2)

    def test_racing_registrations_retain_only_the_winning_capture(self):
        jobs = []
        for i, group in enumerate((self.doc["questions"][0], auction())):
            request = self.root / f"request-{i}.json"
            request.write_text(json.dumps(dict(batch=0, questions=[group])))
            supplied = self.root / f"input-{i}.json"
            supplied.write_text(json.dumps(sorted(group["inputs"]), separators=(",", ":")) + "\n")
            jobs.append(subprocess.Popen([*CLI, "register", "--batch", request, "--chain", self.chain,
                                          "--ids-csv", self.ids, "--bd115-receipts", supplied,
                                          "--batch-receipts", self.captures],
                                         stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=self.env))
        results = [p.communicate(timeout=30) for p in jobs]
        self.assertEqual(sorted(p.returncode for p in jobs), [0, 8], results)
        winner = next(i for i, p in enumerate(jobs) if not p.returncode)
        self.assertEqual((self.captures / "0.json").read_bytes(), (self.root / f"input-{winner}.json").read_bytes())
        self.assertEqual(self.history()["head_digest"], json.loads(results[winner][0])["line_digests"][-1])
        self.assertEqual(len(list(self.info.iterdir())), 1)

    def interrupt_registration(self, document, size):
        self.request.write_text(json.dumps(document))
        # Limit the child only. The real filesystem returns EFBIG at this offset.
        limit = ("import os,resource,signal,sys; signal.signal(signal.SIGXFSZ,signal.SIG_IGN); "
                 f"resource.setrlimit(resource.RLIMIT_FSIZE,({size},{size})); "
                 "os.execv(sys.executable,[sys.executable,'-BI',*sys.argv[1:]])")
        result = subprocess.run([sys.executable, "-BI", "-c", limit, TOOL / "bootchain.py", "register",
                                 "--batch", self.request, "--chain", self.chain, "--ids-csv", self.ids,
                                 "--bd115-receipts", self.inputs, "--batch-receipts", self.captures],
                                capture_output=True, env=self.env, timeout=30)
        self.assertEqual(result.returncode, 5, result.stderr)
        self.assertEqual(json.loads(result.stderr)["code"], "FFOREST-REF-5")
        self.assertEqual(list(self.repo.glob(".bootchain-*")), [])

    def test_short_write_never_publishes_a_partial_capture_and_retry_recovers(self):
        self.supply(self.doc["questions"][0]["inputs"] + [f"{i:064x}" for i in range(128)])
        self.interrupt_registration(self.doc, 4096)
        self.assertEqual(list(self.captures.iterdir()), [])
        self.assertEqual(self.chain.read_bytes(), b"")
        self.register(self.doc, retain=True)
        self.assertEqual((self.captures / "0.json").read_bytes(), self.inputs.read_bytes())
        self.assertEqual(self.history()["forecasts"], 2)

    def test_short_chain_write_keeps_exact_prefix_and_retry_reuses_evidence(self):
        self.interrupt_registration(self.doc, 4096)
        self.assertEqual(self.chain.read_bytes(), b"")
        first_capture = (self.captures / "0.json").stat().st_ino
        self.register(self.doc, retain=True)
        self.assertEqual((self.captures / "0.json").stat().st_ino, first_capture)
        prefix = b"".join(LINES[:2])
        self.assertEqual(self.chain.read_bytes(), prefix)
        self.chain.chmod(0o640)
        first_head = self.history()["head_digest"]
        second = dict(batch=1, questions=[auction()])
        # One complete new forecast, then a partial second line.
        self.interrupt_registration(second, len(prefix) + len(LINES[2]) + 80)
        self.assertEqual(self.chain.read_bytes(), prefix)
        self.assertEqual(self.history()["head_digest"], first_head)
        self.register(second, retain=True, head=first_head)
        self.assertEqual(self.chain.read_bytes(), b"".join(LINES[:4]))
        self.assertEqual(self.chain.stat().st_mode & 0o777, 0o640)
        self.assertEqual(self.history()["verified_capture_batches"], [0, 1])

    def test_append_cannot_fork_a_linked_chain(self):
        self.register(self.doc)
        original = self.chain
        linked = self.root / "linked"
        linked.hardlink_to(original)
        second = dict(batch=1, questions=[auction()])
        self.register(second, error=218)
        self.assertEqual(linked.read_bytes(), b"".join(LINES[:2]))
        linked.unlink()
        self.chain = self.root / "alias"
        self.chain.symlink_to(original)
        self.register(second, error=218)
        self.assertEqual(original.read_bytes(), b"".join(LINES[:2]))

    def test_chain_cannot_also_be_a_capture_file_or_its_directory(self):
        for self.chain in (self.captures, self.captures / "0.json"):
            with self.subTest(chain=self.chain):
                self.register(self.doc, error=218, retain=True)
                self.assertFalse(self.captures.exists())

    def test_golden_bytes_across_two_batches_and_retries(self):
        first = self.register(self.doc)
        self.assertEqual(self.chain.read_bytes(), b"".join(LINES[:2]))
        second = dict(batch=1, questions=[auction()])
        result = self.register(second)
        self.assertEqual(self.register(self.doc), first)
        second["questions"][0]["inputs"].reverse()
        self.assertEqual(self.register(second), result)
        self.assertEqual(self.chain.read_bytes(), b"".join(LINES[:4]))
        self.assertEqual({p.name: p.read_bytes() for p in self.info.iterdir()},
                         {p.name: p.read_bytes() for p in (GOLD / "info").iterdir()})
        self.assertEqual(self.verify()["deferred_seqs"], [0, 1, 2, 3])
        self.assertEqual(result["line_digests"][0], decode(LINES[3])["baselines"][0])

    def test_concurrent_conflicting_batches_cannot_interleave(self):
        other = dict(batch=0, questions=[auction()])
        jobs = []
        for i, request in enumerate((self.doc, other)):
            path = self.root / str(i)
            path.write_text(json.dumps(request))
            jobs.append(subprocess.Popen([*CLI, "register", "--batch", path, "--chain", self.chain,
                                          "--ids-csv", self.ids, "--bd115-receipts", self.inputs],
                                         stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=self.env))
        outputs = [p.communicate(timeout=30) for p in jobs]
        self.assertEqual(sorted(p.returncode for p in jobs), [0, 8], outputs)
        self.assertEqual(self.verify()["forecasts"], 2)
        self.assertEqual(len(list(self.info.iterdir())), 1)
        for p, (out, err) in zip(jobs, outputs):
            if p.returncode:
                self.assertEqual(json.loads(err)["code"], "FFOREST-REF-218")
            else:
                self.assertEqual(json.loads(out)["line_digests"][-1], self.verify()["head_digest"])

    def test_current_capture_applies_to_new_inputs_only(self):
        self.register(self.doc)
        self.inputs = self.root / "revised.json"
        self.inputs.write_text(json.dumps(sorted(auction()["inputs"]), separators=(",", ":")))
        self.register(dict(batch=1, questions=[auction()]))
        self.register(dict(self.doc, batch=2), 218)
        self.assertEqual(self.chain.read_bytes(), b"".join(LINES[:4]))

    def test_pin_detects_a_replaced_unwitnessed_tail_and_accepts_a_retry(self):
        first = self.register(self.doc, head="0" * 64)
        tip = first["line_digests"][-1]
        original = self.chain.read_bytes()
        # The final line has no successor or receipt yet, so the links alone still pass.
        changed = original.replace(b"32.5".hex().encode(), b"31.5".hex().encode())
        self.chain.write_bytes(changed)
        self.assertNotEqual(self.verify()["head_digest"], tip)
        new = dict(batch=1, questions=[auction()])
        self.register(new, 218, head=tip)
        self.assertEqual(self.chain.read_bytes(), changed)
        self.chain.write_bytes(original)
        self.assertEqual(self.register(new, head=tip), self.register(new, head=tip))
        self.assertEqual(self.chain.read_bytes(), b"".join(LINES[:4]))

    def test_earlier_comparators_are_local_to_each_question(self):
        price = self.doc["questions"][0]
        ppi = dict(price, source="bls.ppi_wpu0811", stream_id="us.bls.wpu0811",
                   scoring={"Interval": {"level": "4/5"}}, records=deepcopy(price["records"]))
        ref = dict(ppi["records"][0], author={"Reference": {"institution": "example", "series": "softwood"}})
        ppi["records"].insert(0, ref)
        ppi["records"][-1]["dist"] = {"Bernoulli": {"p": "4/5"}}
        report = self.register(dict(batch=37, questions=[price, auction(), ppi]))
        rows = list(map(decode, self.chain.read_bytes().splitlines()))
        self.assertEqual(len(rows), 7)
        self.assertEqual(rows[1]["baselines"], report["line_digests"][:1])
        self.assertEqual(rows[3]["baselines"], report["line_digests"][2:3])
        self.assertEqual(rows[-1]["baselines"], report["line_digests"][4:6])
        self.assertEqual(rows[-1]["question"], decode(LINES[4])["question"])
        self.assertEqual(self.verify()["unpairable_224"], [])

    def test_invalid_last_question_cannot_publish_first(self):
        for change, code in [
            (dict(stream_id="absent"), 218), (dict(lane="tx.ttpt.pine_saw"), 218),
            (dict(inputs=[]), 218), (dict(inputs=["0" * 64]), 218),
            (dict(inputs=auction()["inputs"] * 2), 218), (dict(horizon_days=False), 218),
            (dict(window=dict(lo=1, hi=1)), 218), (dict(rule="Later"), 218),
            (dict(scoring={"AuctionOutcome": None}), 218),
            (dict(records=auction()["records"][::-1]), 224), (dict(records=auction()["records"][:1]), 224),
            (dict(records=auction()["records"][1:]), 224),
        ]:
            with self.subTest(change=list(change), error=code):
                self.register(dict(batch=1, questions=[self.doc["questions"][0], dict(auction(), **change)]), code)
                self.assertFalse(self.chain.exists())
                self.assertFalse(self.info.exists())

    def test_bad_forecast_values_never_start_a_chain(self):
        self.register(b'{"batch":0,"batch":1,"questions":[]}', 218)
        for number in (True, -1, 2**64, "0"):
            self.register(dict(self.doc, batch=number), 218)
        for ratio in ("1/2\n", f"1/{2**64}", f"{2**63}/{2**63 + 1}", "1/" + "9"*5000):
            q = dict(self.doc["questions"][0], scoring={"Interval": {"level": ratio}})
            self.register(dict(batch=1, questions=[q]), 218)
        for change, code in [
            (dict(dist={"Normal": {"mu": 1, "sd": 0}}), 239),
            (dict(dist={"Bernoulli": {"p": "4/3"}}), 239),
            (dict(dist={"Projected": 3}), 239), (dict(procedure="wrong"), 218),
            (dict(status_p=None), 239), (dict(author={"Human": {}}), 218),
        ]:
            q = auction()
            q["records"][-1].update(change)
            self.register(dict(batch=0, questions=[q]), code)
        self.assertEqual(list(self.repo.iterdir()), [])

    def test_frozen_columns_must_match_one_market(self):
        self.register(self.doc)
        self.ids = self.root / "mixed.csv"
        self.ids.write_text((GOLD / "ids.csv").read_text()
                            .replace("tx-east", "different").replace("bc-interior", "tx-east"))
        self.verify(218)
        self.register(dict(batch=1, questions=[auction()]), 218)
        self.assertEqual(self.chain.read_bytes(), b"".join(LINES[:2]))

    def test_reused_number_damaged_prefix_and_changed_inputs(self):
        self.register(self.doc)
        before = self.chain.read_bytes()
        self.register(dict(batch=0, questions=[auction()]), 218)
        self.assertEqual(self.chain.read_bytes(), before)
        for broken in (before.replace(b'"seq":0', b'"seq":1'), before[:-1], before):
            self.chain.write_bytes(broken)
            if broken == before:
                next(self.info.iterdir()).write_bytes(b"[]")
            self.register(dict(batch=1, questions=[auction()]), 218)
            self.assertEqual(self.chain.read_bytes(), broken)
            self.assertEqual(len(list(self.info.iterdir())), 1)

    def witness(self):
        remote = self.root / "witness.git"
        def git(*args):
            return subprocess.check_output(["git", "-C", self.repo, *args], env=self.env)

        git("init", "-q", "--bare", remote)
        git("init", "-q")
        git("config", "user.name", "Fixture")
        git("config", "user.email", "fixture@example.invalid")
        git("remote", "add", "origin", remote)

        def push(head, mode="good", *options, error=None):
            return self.invoke("daily-push", "--repo", self.repo, "--chain-rel", self.chain.name,
                               "--expected-head", head, *options, "--token-hook", sys.executable, "-BI",
                               Path(__file__).with_name("test_bootchain_receipts.py"), "--fixture", mode,
                               self.chain, error=error)
        return git, remote, push

    def test_daily_push_and_recovery_require_each_selected_capture(self):
        git, remote, push = self.witness()
        flags = ["--batch-receipts", self.captures]
        self.supply(self.doc["questions"][0]["inputs"])
        head = self.register(self.doc, retain=True)["line_digests"][-1]
        original = self.chain.read_bytes()
        saved = self.captures / "0.json"
        first = saved.read_bytes()
        saved.write_text("[]")
        # An invalid prefix must not even create the first local chain commit.
        push(head, "edit", *flags, error=218)
        self.assertEqual(git("for-each-ref"), b"")
        self.assertEqual(git("--git-dir", remote, "for-each-ref"), b"")
        self.assertEqual(self.chain.read_bytes(), original)
        saved.write_bytes(first)
        push(head, "fail", *flags, error=218)
        commit = git("rev-parse", "HEAD").decode().strip()
        self.assertEqual(git("--git-dir", remote, "ls-tree", "-r", "--name-only", commit), b"chain.ndjson\n")
        self.supply(auction()["inputs"])
        next_head = self.register(dict(batch=1, questions=[auction()]), retain=True)["line_digests"][-1]
        pending = self.chain.read_bytes()
        resume = [*flags, "--resume-commit", commit]
        saved.write_bytes(self.inputs.read_bytes())
        push(next_head, "edit", *resume, error=218)
        self.assertEqual(self.chain.read_bytes(), pending)
        saved.write_bytes(first)
        recovered = push(next_head, "good", *resume)
        self.assertEqual(self.history()["deferred_seqs"], [2, 3])
        push(recovered["receipt_digest"], "good", *flags)
        report = self.history()
        self.assertEqual((report["receipts"], report["deferred_seqs"], report["verified_capture_batches"]),
                         (2, [], [0, 1]))
        self.assertEqual(git("--git-dir", remote, "ls-tree", "-r", "--name-only", "refs/heads/bootchain"),
                         b"chain.ndjson\n")

    def test_local_witness_and_retry_keep_first_coverage(self):
        git, remote, push = self.witness()
        report = self.register(self.doc)
        initial = self.chain.read_bytes()

        pushed = push(report["line_digests"][-1])
        self.assertEqual(git("--git-dir", remote, "show", "refs/heads/bootchain:chain.ndjson"), initial)
        self.assertEqual(pushed["head_seq"], 1)
        self.assertEqual(self.verify()["head_digest"], pushed["receipt_digest"])
        self.assertEqual(self.verify()["deferred_seqs"], [])
        covered = self.chain.read_bytes()
        self.assertEqual(self.register(self.doc), report)
        self.assertEqual(self.chain.read_bytes(), covered)
        second = dict(batch=1, questions=[auction()])
        auction_head = self.register(second, head=pushed["receipt_digest"])["line_digests"][-1]
        self.assertTrue(self.chain.read_bytes().startswith(covered))
        self.assertEqual(self.verify()["deferred_seqs"], [3, 4])

        # The next registration arrives before we retrieve the auction token.
        push(auction_head, "fail", error=218)
        received = git("rev-parse", "HEAD").decode().strip()
        following = deepcopy(self.doc)
        following["batch"] = 2
        window = following["questions"][0]["window"]
        window.update(lo=window["hi"], hi=window["hi"] + (window["hi"] - window["lo"]))
        new_head = self.register(following, head=auction_head)["line_digests"][-1]
        recovered = push(new_head, "good", "--resume-commit", received)
        self.assertEqual(recovered["head_seq"], 4)
        self.assertEqual(self.verify()["deferred_seqs"], [5, 6])
        self.assertEqual(self.register(second, head=pushed["receipt_digest"])["line_digests"][-1], auction_head)
        final = push(recovered["receipt_digest"])
        self.assertEqual(final["head_seq"], 7)
        self.assertEqual(final["info_sets"], pushed["info_sets"])
        self.assertNotEqual(final["info_sets"], recovered["info_sets"])
        report = self.verify()
        self.assertEqual(report["deferred_seqs"], [])
        self.assertEqual((report["forecasts"], report["receipts"]), (6, 3))
