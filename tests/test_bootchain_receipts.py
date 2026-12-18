"""Exercise BD-116 against frozen forecast bytes and a local bare Git remote, with synthetic tokens."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(__file__).resolve().parents[1] / "tools/bootchain"
sys.path.insert(0, str(TOOL))
import bootchain as boot

GOLD = TOOL / "goldens"
REF = "refs/heads/bootchain"
EARLY = 1_772_319_600_000_000
LATE = 1_777_680_000_000_000


def token(manifest, when=EARLY, commit="a" * 40, ref=REF):
    return boot.encode_git_receive_token(manifest, commit, ref, when, "1" * 64, b"\x55" * 64)


def hook(mode, path, manifest, commit, ref):
    """Invoked by the real daily-push CLI after the local push."""
    if mode == "edit":
        # Leave the last forecast, and thus its digest, unchanged.
        chain = Path(path)
        chain.write_bytes(chain.read_bytes().replace(b'"seq":0', b'"seq":9', 1))
    if mode == "fail":
        raise SystemExit(1)
    if mode == "invalid":
        print("no token")
        return
    when = LATE if mode == "late" else EARLY
    stamp = token("0" * 64 if mode == "manifest" else manifest, when,
                  "0" * 40 if mode == "commit" else commit, "refs/heads/other" if mode == "ref" else ref)
    print(json.dumps(dict(token_hex=stamp.hex(), at_lo_us=when - int(mode == "wide"),
                          at_hi_us=str(when) if mode == "string" else when)))


class Receipts(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.chain = self.root / "chain.ndjson"
        self.info = self.root / "info"
        shutil.copytree(GOLD / "info", self.info)
        self.lines = (GOLD / "golden.ndjson").read_bytes().splitlines(keepends=True)
        self.prefix = b"".join(self.lines[:-1])
        self.chain.write_bytes(self.prefix)
        self.avail = json.loads((GOLD / "availability.json").read_bytes())

    def late(self):
        result = boot.verify_chain(self.chain, self.info, availability=self.avail)
        return [row["seq"] for row in result["ineligible_225"]]

    def test_late_receipt_cannot_be_backdated_or_widened(self):
        original = (GOLD / "neg_late_receipt.ndjson").read_bytes()
        self.chain.write_bytes(original)
        self.assertEqual(self.late(), [1, 2, 3, 4])
        final = boot.decode_strict(original.splitlines()[-1])
        receipt = final["body"]["Receipt"]
        at = receipt["at"]
        self.assertEqual(at["lo"], LATE)
        for bad in (dict(at, lo=EARLY, hi=EARLY), dict(at, lo=LATE - 1), dict(at, hi=LATE + 1),
                    dict(at, hi=str(LATE)), dict(at, lo=True), {}, dict(at, extra=0),
                    dict(at, evidence={"source": "Mirror", "receipt": None}),
                    dict(at, evidence={"source": "Witness", "receipt": "bad"})):
            with self.subTest(at=bad), self.assertRaises(boot.RefusalError) as exc:
                receipt["at"] = bad
                self.chain.write_bytes(self.prefix + boot.encode_bytes(final) + b"\n")
                self.late()
            self.assertEqual((exc.exception.code, exc.exception.exit_code, exc.exception.locator),
                             (218, 8, "bootchain.line_5.at"))

    def test_refused_append_leaves_the_chain_unchanged(self):
        manifest = boot.compute_pending_receipt_inputs(self.chain)[3]
        for lo, hi, source in ((EARLY, EARLY, "Witness"), (LATE - 1, LATE, "Witness"),
                               (LATE, LATE, "Mirror"), (LATE, False, "Witness")):
            with self.assertRaises(boot.RefusalError) as exc:
                boot.append_receipt(self.chain, token(manifest, LATE), lo, hi, source)
            self.assertEqual(exc.exception.code, 218)
            self.assertEqual(self.chain.read_bytes(), self.prefix)
        boot.append_receipt(self.chain, token(manifest, LATE), LATE, LATE)
        self.assertEqual(self.late(), [1, 2, 3, 4])

    def test_strict_deadline_cannot_be_extended_by_a_missing_or_later_publication(self):
        before = boot.verify_chain(self.chain, self.info)
        self.assertEqual(before["deferred_seqs"], [0, 1, 2, 3, 4])
        start = self.avail["3"]["valid_lo"]
        manifest = boot.compute_pending_receipt_inputs(self.chain)[3]
        for when, expected in ((start - 1, []), (start, [2, 3])):
            self.chain.write_bytes(self.prefix)
            boot.append_receipt(self.chain, token(manifest, when), when, when)
            for avail in (None, {"3": {"available_lo": LATE, "valid_lo": LATE}}):
                report = boot.verify_chain(self.chain, self.info, availability=avail)
                self.assertEqual(report["deferred_seqs"], [])
                self.assertEqual(report["missing_availability"], [0, 1, 4])
                self.assertEqual([row["seq"] for row in report["ineligible_225"]], expected)
        for bad in ([], {"3": {}}, {"3": {"available_lo": False}}, {"3": {"available_lo": str(LATE)}}):
            with self.assertRaisesRegex(boot.RefusalError, "availability"):
                boot.verify_chain(self.chain, self.info, availability=bad)

    def test_earlier_publication_applies_even_if_another_lookup_key_is_later(self):
        self.chain.write_bytes(b"".join(self.lines))
        rec = json.loads(bytes.fromhex(json.loads(self.lines[3])["body"]["Forecast"]["record"]))
        self.avail[rec["question"]] = {"available_lo": EARLY}
        self.assertEqual(self.late(), [2, 3])

    def test_delayed_coverage_retains_first_witness_and_uses_exact_info_sets(self):
        def info_digest(index):
            record = json.loads(self.lines[index])["body"]["Forecast"]["record"]
            return json.loads(bytes.fromhex(record))["info_set"]

        # The first receipt covers forecasts 0 and 1 only. The last three
        # forecasts still need a witness, even though their lines precede it.
        line = boot.decode_strict(self.lines[-1].rstrip(b"\n"))
        receipt = line["body"]["Receipt"]
        head = boot.line_digest_hex(self.lines[1][:-1])
        sets = boot.receipt_info_sets_hex([info_digest(0)])
        receipt.update(head_seq=1, head=head, info_sets=sets,
                       token=token(boot.receipt_manifest_hex(1, head, sets)).hex())
        self.chain.write_bytes(self.prefix + boot.encode_bytes(line) + b"\n")
        self.assertEqual(self.late(), [])
        _, _, remaining, manifest = boot.compute_pending_receipt_inputs(self.chain)
        self.assertNotEqual(info_digest(0), info_digest(2))
        self.assertEqual(remaining, boot.receipt_info_sets_hex([info_digest(2)]))
        digest = boot.append_receipt(self.chain, token(manifest, LATE), LATE, LATE)
        self.assertEqual(self.late(), [2, 3, 4])
        line.update(seq=7, prev=digest)
        with self.chain.open("ab") as f:
            f.write(boot.encode_bytes(line) + b"\n")
        with self.assertRaisesRegex(boot.RefusalError, "head regressed"):
            self.late()


class DailyPush(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        root = Path(scratch.name).resolve()
        self.repo, self.remote = root / "owner", root / "witness.git"
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(GIT_ALLOW_PROTOCOL="file", GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
        subprocess.run(["git", "init", "-q", "--bare", self.remote], check=True, env=self.env)
        subprocess.run(["git", "init", "-q", self.repo], check=True, env=self.env)
        self.git("config", "user.name", "Fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("remote", "add", "origin", self.remote)
        self.chain = self.repo / "chain.ndjson"
        self.before = b"".join((GOLD / "golden.ndjson").read_bytes().splitlines(keepends=True)[:-1])
        self.chain.write_bytes(self.before)
        shutil.copytree(GOLD / "info", self.repo / "info")
        (self.repo / "unrelated").write_bytes(b"staged")
        self.git("add", "unrelated")
        (self.repo / "unrelated").write_bytes(b"newer")

    def git(self, *args):
        return subprocess.check_output(["git", "-C", self.repo, *args], env=self.env)

    def push(self, mode="good", expected=0, *, resume=None, pin=None, file_limit=None):
        args = []
        if resume is not None:
            args.extend(["--resume-commit", resume])
        if pin is not None:
            args.extend(["--expected-head", pin])
        python = [sys.executable, "-BI"]
        if file_limit is not None:
            python.extend(["-c",
                           "import os,resource,signal,sys; signal.signal(signal.SIGXFSZ,signal.SIG_IGN); "
                           f"resource.setrlimit(resource.RLIMIT_FSIZE,({file_limit},{file_limit})); "
                           "os.execv(sys.executable,[sys.executable,'-BI',*sys.argv[1:]])"])
        result = subprocess.run(
            [*python, TOOL / "bootchain.py", "daily-push", "--repo", self.repo,
             "--chain-rel", self.chain.name, "--refname", REF, *args, "--token-hook",
             sys.executable, "-BI", Path(__file__).resolve(), "--fixture", mode, self.chain],
            env=self.env, capture_output=True, timeout=30)
        self.assertEqual(result.returncode, expected, result.stderr)
        self.assertEqual(self.git("show", ":unrelated"), b"staged")
        self.assertEqual((self.repo / "unrelated").read_bytes(), b"newer")
        if expected:
            self.assertEqual(result.stdout, b"")
            refusal = json.loads(result.stderr)
            self.assertEqual(refusal["code"], "FFOREST-REF-5" if expected == 5 else "FFOREST-REF-218")
            self.detail = refusal["detail"]
            return refusal["locator"]
        return json.loads(result.stdout)

    def test_interrupted_receipt_can_resume_the_same_commit(self):
        self.assertEqual(self.push(expected=5, file_limit=len(self.before) + 128), "bootchain.io")
        tip = self.git("rev-parse", "HEAD").decode().strip()
        self.assertIn("--resume-commit " + tip, self.detail)
        self.assertEqual(self.git("ls-remote", "origin", REF).decode(), f"{tip}\t{REF}\n")
        self.assertEqual(self.chain.read_bytes(), self.before)
        self.assertEqual(list(self.repo.glob(".bootchain-*")), [])
        recovered = self.push(resume=tip)
        self.assertEqual(recovered["commit_id"], tip)
        self.assertEqual(self.git("rev-parse", "HEAD").decode().strip(), tip)
        self.assertEqual(self.git("ls-remote", "origin", REF).decode(), f"{tip}\t{REF}\n")
        self.assertEqual(self.chain.read_bytes().splitlines(keepends=True)[:-1],
                         self.before.splitlines(keepends=True))
        self.assertEqual(boot.verify_chain(self.chain, self.repo / "info")["receipts"], 1)

    def test_hard_link_refused_before_git_writes(self):
        (self.repo / "alias").hardlink_to(self.chain)
        self.assertEqual(self.push(expected=8), "bootchain.append.path")
        self.assertEqual(self.git("ls-remote", "origin", REF), b"")
        self.assertEqual(self.git("ls-files"), b"unrelated\n")

    def lose_reply(self):
        self.first = b"".join(self.before.splitlines(keepends=True)[:2])
        self.chain.write_bytes(self.first)
        self.inputs = boot.compute_pending_receipt_inputs(self.chain)
        self.push("fail", 8)
        tip = self.git("rev-parse", "HEAD").decode().strip()
        self.assertEqual(self.git("ls-remote", "origin", REF).decode(), f"{tip}\t{REF}\n")
        self.chain.write_bytes(self.before)
        return tip

    def test_recover_first_witness_then_cover_only_the_later_forecasts(self):
        tip = self.lose_reply()
        pin = boot.line_digest_hex(self.before.splitlines()[-1])
        self.assertEqual(self.push("late", 8), "bootchain.daily_push.pending")
        self.assertIn("--resume-commit " + tip, self.detail)
        self.assertEqual(self.git("rev-parse", "HEAD").decode().strip(), tip)
        self.assertEqual(self.git("show", ":chain.ndjson"), self.first)
        recovered = self.push(resume=tip, pin=pin)
        self.assertEqual(recovered["commit_id"], tip)
        self.assertEqual(recovered["head_seq"], 1)
        self.assertEqual(recovered["info_sets"], self.inputs[2])
        self.assertEqual(recovered["manifest"], self.inputs[3])
        self.assertEqual(recovered["deferred_seqs"], [2, 3, 4])
        self.assertEqual(self.git("ls-remote", "origin", REF).decode(), f"{tip}\t{REF}\n")
        self.assertEqual(self.git("show", ":chain.ndjson"), self.first)
        stored = self.chain.read_bytes()
        self.assertTrue(stored.startswith(self.before))
        receipt = json.loads(stored.splitlines()[-1])
        self.assertEqual((receipt["seq"], receipt["prev"]), (5, pin))
        self.assertEqual(receipt["body"]["Receipt"]["head"], self.inputs[1])
        self.assertEqual(self.push("edit", 8, resume=tip), "bootchain.daily_push.receipted")
        self.assertEqual(self.chain.read_bytes(), stored)
        availability = json.loads((GOLD / "availability.json").read_bytes())
        interim = boot.verify_chain(self.chain, self.repo / "info", availability)
        self.assertEqual(interim["ineligible_225"], [])
        self.assertEqual(interim["deferred_seqs"], [2, 3, 4])
        later = self.push("late", pin=recovered["receipt_digest"])
        self.assertEqual(later["head_seq"], 5)
        record = json.loads(self.before.splitlines()[2])["body"]["Forecast"]["record"]
        next_info = json.loads(bytes.fromhex(record))["info_set"]
        self.assertEqual(later["info_sets"], boot.receipt_info_sets_hex([next_info]))
        self.assertNotEqual(later["info_sets"], self.inputs[2])
        self.assertEqual(self.git("show", "HEAD:chain.ndjson"), stored)
        report = boot.verify_chain(self.chain, self.repo / "info", availability)
        self.assertEqual(report["deferred_seqs"], [])
        self.assertEqual([row["seq"] for row in report["ineligible_225"]], [2, 3, 4])
        finished = self.chain.read_bytes()
        self.assertEqual(self.push("edit", 8, resume=tip), "bootchain.daily_push.resume")
        self.assertEqual(self.chain.read_bytes(), finished)

    def test_recovery_refuses_bad_pins_tokens_and_changed_prefix(self):
        tip = self.lose_reply()
        for bad in ("HEAD", tip[:12], "0" * 40):
            self.assertEqual(self.push("edit", 8, resume=bad), "bootchain.daily_push.resume")
        self.assertEqual(self.push("edit", 8, resume=tip, pin=self.inputs[1]), "bootchain.line_4.head_pin")
        for mode in ("ref", "commit", "manifest", "wide", "fail"):
            with self.subTest(mode=mode):
                self.push(mode, 8, resume=tip)
                self.assertEqual(self.chain.read_bytes(), self.before)
        # A valid shorter chain is still not the received prefix.
        self.chain.write_bytes(self.first.splitlines(keepends=True)[0])
        for resume in (tip, None):
            self.assertEqual(self.push("edit", 8, resume=resume), "bootchain.daily_push.prefix")
        self.assertEqual(self.git("ls-remote", "origin", REF).decode(), f"{tip}\t{REF}\n")
        self.assertEqual(self.chain.read_bytes(), self.first.splitlines(keepends=True)[0])

    def test_recovery_does_not_overwrite_a_concurrent_edit(self):
        tip = self.lose_reply()
        self.assertEqual(self.push("edit", 8, resume=tip), "bootchain.append.changed")
        self.assertEqual(self.chain.read_bytes(), self.before.replace(b'"seq":0', b'"seq":9', 1))

    def test_stale_head_pin_refuses_before_staging(self):
        self.assertEqual(self.push("edit", 8, pin="0" * 64), "bootchain.line_4.head_pin")
        self.assertEqual(self.git("ls-remote", "origin"), b"")
        self.assertEqual(self.git("ls-files"), b"unrelated\n")

    def test_never_send_other_history_even_if_removed_from_the_latest_tree(self):
        self.git("commit", "-qm", "private work")
        self.git("rm", "--cached", "-q", "unrelated")
        self.git("commit", "-qm", "remove from tree")
        (self.repo / "unrelated").write_bytes(b"staged")
        self.git("add", "unrelated")
        (self.repo / "unrelated").write_bytes(b"newer")
        self.assertEqual(self.push("edit", 8), "bootchain.daily_push.history")
        self.assertEqual(self.git("ls-remote", "origin"), b"")
        self.assertEqual(self.chain.read_bytes(), self.before)

    def test_published_chain_never_picks_up_an_unrelated_commit(self):
        original = self.push()
        stored = self.chain.read_bytes()
        self.git("commit", "-qm", "private work")
        self.assertEqual(self.push("edit", 8), "bootchain.daily_push.history")
        self.assertEqual(self.git("ls-remote", "origin", REF).split()[0].decode(), original["commit_id"])
        self.assertEqual(self.chain.read_bytes(), stored)

    def test_recover_from_push_destination_even_with_a_different_fetch_url(self):
        fetch = self.repo.parent / "fetch.git"
        self.git("init", "-q", "--bare", fetch)
        self.git("remote", "set-url", "origin", fetch)
        self.git("remote", "set-url", "--push", "origin", self.remote)
        self.push("fail", 8)
        tip = self.git("rev-parse", "HEAD").decode().strip()
        self.assertIn("--resume-commit " + tip, self.detail)
        self.assertEqual(self.git("ls-remote", "origin"), b"")
        self.assertEqual(self.git("ls-remote", self.remote, REF).split()[0].decode(), tip)
        self.git("remote", "set-url", "--add", "--push", "origin", fetch)
        self.assertEqual(self.push("edit", 8, resume=tip), "bootchain.daily_push.remote")
        self.assertEqual(self.chain.read_bytes(), self.before)
        self.git("remote", "set-url", "--delete", "--push", "origin", "fetch[.]git$")
        self.assertEqual(self.push(resume=tip)["commit_id"], tip)
        self.assertEqual(self.git("ls-remote", "origin"), b"")

    def test_retry_after_push_rejected_reuses_the_local_chain_commit(self):
        self.git("--git-dir", self.remote, "config", "receive.hideRefs", REF)
        self.assertEqual(self.push("edit", 8), "bootchain.daily_push.git")
        self.assertEqual(self.chain.read_bytes(), self.before)
        tip = self.git("rev-parse", "HEAD").decode().strip()
        self.git("--git-dir", self.remote, "config", "--unset", "receive.hideRefs")
        self.assertEqual(self.git("ls-remote", "origin"), b"")
        self.assertEqual(self.push()["commit_id"], tip)
        self.assertEqual(self.git("ls-remote", "origin", REF).split()[0].decode(), tip)

    def test_different_receipt_cannot_replace_the_outstanding_witness(self):
        tip = self.lose_reply()
        # Even a well-formed receipt for the entire local file cannot justify
        # advancing this ref. The remote received just its first two lines.
        manifest = boot.compute_pending_receipt_inputs(self.chain)[3]
        boot.append_receipt(self.chain, token(manifest), EARLY, EARLY)
        stored = self.chain.read_bytes()
        for resume in (None, tip):
            self.assertEqual(self.push("edit", 8, resume=resume), "bootchain.daily_push.prefix")
        self.assertEqual(self.chain.read_bytes(), stored)
        self.assertEqual(self.git("ls-remote", "origin", REF).split()[0].decode(), tip)

    def test_bad_chain_and_missing_information_never_reach_git(self):
        self.chain.write_bytes((GOLD / "neg_broken_prev.ndjson").read_bytes())
        self.push(expected=8)
        self.chain.write_bytes(self.before)
        next((self.repo / "info").glob("*.json")).write_bytes(b"[]")
        self.push(expected=8)
        self.assertEqual(self.git("ls-remote", "origin"), b"")
        self.assertEqual(self.git("ls-files"), b"unrelated\n")

    def test_wrong_hook_responses_preserve_chain_then_retry_the_pushed_commit(self):
        for mode in ("ref", "commit", "manifest", "wide", "string", "invalid", "fail"):
            with self.subTest(mode=mode):
                self.push(mode, 8)
                self.assertEqual(self.chain.read_bytes(), self.before)
        tip = self.git("rev-parse", "HEAD").decode().strip()
        result = self.push()
        self.assertEqual(result["commit_id"], tip)
        self.assertEqual(self.git("ls-remote", "origin", REF).decode(), f"{tip}\t{REF}\n")
        self.assertEqual(self.git("ls-tree", "--name-only", tip), b"chain.ndjson\n")
        self.assertEqual(self.git("show", tip + ":chain.ndjson"), self.before)
        self.assertEqual(boot.verify_chain(self.chain, self.repo / "info")["head_digest"], result["receipt_digest"])
        self.assertEqual(self.push()["head_seq"], 5)
        self.assertEqual(boot.verify_chain(self.chain, self.repo / "info")["receipts"], 2)

    def test_hook_time_chain_change_does_not_append_or_undo_the_edit(self):
        self.assertEqual(self.push("edit", 8), "bootchain.append.changed")
        self.assertEqual(self.chain.read_bytes(), self.before.replace(b'"seq":0', b'"seq":9', 1))


if __name__ == "__main__":
    if sys.argv[1:2] == ["--fixture"]:
        hook(*sys.argv[2:])
    else:
        unittest.main()
