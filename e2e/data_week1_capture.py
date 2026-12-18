"""BD-115 e2e driver, run by e2e/data_week1_capture.sh (python3 -I).

FIXTURE MODE (default) is an integration test of the capture tool against a local 127.0.0.1 HTTP server serving
e2e/fixtures/week1/. It is NOT the live capture: no publisher is contacted and no real dataset or terms page is
fetched. Role injection uses tools/week1/inject_role.py, a test harness that the real command never goes through.

LIVE MODE (`--live registries/m0_week1_mirror.toml`) is the actual Week-1 run, started by the owner as the
`fforest-mirror` account. It runs tools/week1/capture.py directly (no injection) and logs steps 1-4 for that manifest.

One JSON line per step goes to stdout and e2e/logs/data_week1_capture.jsonl (E2E_LOG_DIR overrides the directory):
ts, bead, step, input_sha256, expected, observed, verdict, exit_code. Exit 0 iff every step passes, else 8.
"""

import datetime
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOOL = os.path.join(ROOT, "tools", "week1")
sys.path.insert(0, TOOL)

import manifest  # noqa: E402

FIX = os.path.join(ROOT, "e2e", "fixtures", "week1")
PY = sys.executable
LOG_DIR = os.environ.get("E2E_LOG_DIR") or os.path.join(ROOT, "e2e", "logs")
LOG = os.path.join(LOG_DIR, "data_week1_capture.jsonl")
FAILED = []


def sha(b):
    return hashlib.sha256(b).hexdigest()


def sha_file(path):
    with open(path, "rb") as f:
        return sha(f.read())


def emit(step, input_sha, expected, observed, exit_code):
    ok = expected == observed
    if not ok:
        FAILED.append(step)
    line = json.dumps({
        "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), "bead": "BD-115",
        "step": step, "input_sha256": input_sha, "expected": expected, "observed": observed,
        "verdict": "pass" if ok else "fail", "exit_code": exit_code,
    }, sort_keys=True)
    print(line, flush=True)
    with open(LOG, "a", encoding="utf-8") as f:
        f.write(line + "\n")


def scratch_dir():
    base = os.environ.get("BUILD_SSD")
    parent = os.path.join(base, "tmp") if base and os.path.isdir(os.path.join(base, "tmp")) else os.path.join(ROOT, ".scratch")
    os.makedirs(parent, exist_ok=True)
    return tempfile.mkdtemp(prefix="w1e2e.", dir=parent)


def parse_out(stdout):
    for line in stdout.splitlines():
        try:
            obj = json.loads(line)
        except ValueError:
            continue
        if "summary" in obj or "refusal" in obj or "terms_sha256" in obj:
            return obj
    return {}


def run_capture(args, inject=True):
    script = os.path.join(TOOL, "inject_role.py" if inject else "capture.py")
    p = subprocess.run([PY, "-I", script, *args], capture_output=True, text=True, timeout=300, check=False)
    return p.returncode, parse_out(p.stdout), p.stderr


def codes(summary):
    return [r["refusal"]["code"] for r in summary.get("pending_rows", [])]


def live(manifest_path):
    os.makedirs(LOG_DIR, exist_ok=True)
    with open(LOG, "w", encoding="utf-8"):
        pass
    path = os.path.abspath(manifest_path)
    with open(path, "rb") as f:
        data = f.read()
    rows = manifest.load_manifest(path)
    emit("manifest_parse", sha(data), {"rows": len(rows)}, {"rows": len(rows)}, 0)
    code, out, err = run_capture(["--manifest", path, "--require-expected-issues"], inject=False)
    summary = out.get("summary", {})
    emit("capture_run", sha(data), {"exit_in": [0, 4]}, {"exit_in": [0, 4] if code in (0, 4) else [code]}, code)
    emit("identity", sha(data), {"captured_plus_pending": len(rows), "manifest_len": len(rows)},
         {"captured_plus_pending": summary.get("captured", 0) + summary.get("pending", 0),
          "manifest_len": summary.get("manifest_len", -1)}, code)
    emit("rehash", sha(data), {"mismatches": 0}, {"mismatches": len(summary.get("digest_mismatches", [])) if summary else -1}, code)
    return 8 if FAILED else 0


def fixture():
    os.makedirs(LOG_DIR, exist_ok=True)
    with open(LOG, "w", encoding="utf-8"):
        pass
    work = scratch_dir()
    port_file, req_log, control = (os.path.join(work, n) for n in ("port", "requests.jsonl", "control"))
    with open(req_log, "w", encoding="utf-8"):
        pass
    server = subprocess.Popen([PY, "-I", os.path.join(FIX, "serve.py"), "--port-file", port_file, "--log", req_log,
                               "--control", control], stdout=subprocess.DEVNULL)
    try:
        for _ in range(100):
            if os.path.exists(port_file) and os.path.getsize(port_file):
                break
            time.sleep(0.05)
        with open(port_file, encoding="utf-8") as pf:
            base = f"http://127.0.0.1:{pf.read().strip()}"
        steps(work, base, req_log, control)
    finally:
        server.terminate()
        server.wait(10)
        for dirpath, dirs, files in os.walk(work):
            for n in dirs + files:
                try:
                    os.chmod(os.path.join(dirpath, n), 0o700)
                except OSError:
                    pass
        shutil.rmtree(work, ignore_errors=True)
    return 8 if FAILED else 0


def request_count(req_log):
    with open(req_log, encoding="utf-8") as f:
        return sum(1 for _ in f)


def steps(work, base, req_log, control):
    expected_terms = sha_file(os.path.join(FIX, "terms.html"))
    terms_sha = None  # populated by the operator command below
    lock = os.path.join(work, "stack.lock")
    curl = None
    for d in ("/usr/bin", "/bin", "/opt/homebrew/bin", "/usr/local/bin"):
        if os.access(os.path.join(d, "curl"), os.X_OK):
            curl = os.path.join(d, "curl")
            break
    version = subprocess.run([curl, "--version"], capture_output=True, text=True, timeout=30, check=True).stdout.split()[1]
    with open(lock, "w") as f:
        f.write(f'[[foundation]]\nid = "FF-ORA-CURL"\nversion = "{version}"\nbinary_sha256 = "{sha_file(curl)}"\n')

    def write_inputs(tag, rows, contacts):
        man, sel, ids = [], ["# e2e selection\n", "**Owner review: approved** synthetic test only\n"], []
        for sid, rel, path, tier in rows:
            if terms_sha is not None:
                man.append(f'[[source]]\nsource_id = "{sid}"\nurl = "{base}{path}"\nrelease = "{rel}"\nterms_sha256 = "{terms_sha}"\n')
            sel.append(f"- {sid} {rel} | tier={tier} | verified=2026-11-28 | terms={base}/terms.html | fixture row\n")
        for pub, hosts in contacts.items():
            ids.append(f'[[contact]]\npublisher = "{pub}"\nuser_agent = "week1-e2e-fixture/0"\n'
                       f'redirect_hosts = [{", ".join(chr(34) + h + chr(34) for h in hosts)}]\nmax_requests_per_s = 1000\n\n')
        paths = {k: os.path.join(work, f"{tag}.{k}") for k in ("manifest", "selection", "identity")}
        for key, text in (("manifest", "\n".join(man)), ("selection", "".join(sel)), ("identity", "".join(ids))):
            with open(paths[key], "w") as f:
                f.write(text)
        return paths

    def args(paths, root, *extra):
        mode = [] if "--observe-terms" in extra else ["--manifest", paths["manifest"]]
        return [*mode, "--identity", paths["identity"], "--selection", paths["selection"],
                "--stack-lock", lock, "--root", root, "--stall-timeout", "2", *extra]

    four = [("usfs.fixture_ok", "1", "/normal.txt", "T1"), ("usfs.fixture_gz", "1", "/sample.csv.gz", "T3"),
            ("usfs.fixture_404", "1", "/missing", "T1"), ("nopub.fixture_nocontact", "1", "/normal.txt", "T1")]
    root1 = os.path.join(work, "run1")
    draft = write_inputs("before_pin", four, {"usfs": []})
    code, out, _ = run_capture(args(draft, root1, "--observe-terms", "usfs.fixture_ok", "1"))
    terms_sha = out.get("terms_sha256")
    with open(req_log, encoding="utf-8") as f:
        requests = [json.loads(line)["path"] for line in f]
    private = os.path.join(root1, "custody", "week1", "raw", expected_terms)
    emit("observe_terms", sha_file(draft["selection"]),
         {"exit": 0, "requests": ["/terms.html"], "terms_sha256": expected_terms,
          "private_copy": True, "manifest_empty": True, "public_files": []},
         {"exit": code, "requests": requests, "terms_sha256": terms_sha,
          "private_copy": os.path.isfile(private) and sha_file(private) == expected_terms,
          "manifest_empty": os.path.getsize(draft["manifest"]) == 0,
          "public_files": [n for _, _, names in os.walk(os.path.join(root1, "mirror")) for n in names]}, code)
    if terms_sha != expected_terms:
        return
    p4 = write_inputs("four", four, {"usfs": []})  # a contact file lacking the `nopub` publisher
    man_sha = sha_file(p4["manifest"])

    # 1
    rows = manifest.load_manifest(p4["manifest"])
    emit("manifest_parse", man_sha, {"rows": 4}, {"rows": len(rows)}, 0)

    # 2
    before = request_count(req_log)
    code, out, err = run_capture(args(p4, root1))
    s = out.get("summary", {})
    emit("capture_run", man_sha, {"exit": 4, "captured": 2, "pending": 2, "codes": ["FFOREST-REF-268", "FFOREST-REF-268"]},
         {"exit": code, "captured": s.get("captured"), "pending": s.get("pending"), "codes": codes(s)}, code)

    # 3
    emit("identity", man_sha, {"captured_plus_pending": 4, "manifest_len": 4},
         {"captured_plus_pending": s.get("captured", 0) + s.get("pending", 0), "manifest_len": s.get("manifest_len")}, code)

    # 4: an independent recomputation, not the tool's own verifier
    bad, seen = [], 0
    for tier in ("mirror", "custody"):
        raw = os.path.join(root1, tier, "week1", "raw")
        for name in sorted(os.listdir(raw)) if os.path.isdir(raw) else []:
            seen += 1
            if sha_file(os.path.join(raw, name)) != name:
                bad.append(name)
    rdir = os.path.join(root1, "mirror", "week1", "receipts")
    for name in sorted(os.listdir(rdir)) if os.path.isdir(rdir) else []:
        with open(os.path.join(rdir, name), encoding="utf-8") as rf:
            rec = json.load(rf)
        for key, custody in (("content_sha256", None), ("terms_sha256", None), ("headers_sha256", True)):
            found = [t for t in ("mirror", "custody") if os.path.exists(os.path.join(root1, t, "week1", "raw", rec[key]))]
            seen += 1
            if not found:
                bad.append(f"{name}:{key}")
    emit("rehash", man_sha, {"mismatches": 0, "objects_checked_gt_0": True}, {"mismatches": len(bad), "objects_checked_gt_0": seen > 0}, 0)

    # 5: tamper in a scratch copy
    copy = os.path.join(work, "tampered")
    shutil.copytree(root1, copy)
    gz_digest = sha_file(os.path.join(FIX, "sample.csv.gz"))
    victim = os.path.join(copy, "custody", "week1", "raw", gz_digest)
    os.chmod(victim, 0o600)
    with open(victim, "r+b") as f:
        b = f.read(1)
        f.seek(0)
        f.write(bytes([b[0] ^ 0xFF]))
    code, out, err = run_capture(args(p4, copy, "--verify-only"))
    mism = out.get("summary", {}).get("digest_mismatches", [])
    rel = os.path.join("custody", "week1", "raw", gz_digest)
    emit("tamper", sha_file(victim), {"exit": 8, "code": "FFOREST-REF-218", "path": rel},
         {"exit": code, "code": mism[0]["code"] if mism else None, "path": mism[0]["path"] if mism else None}, code)

    # 6: substitute curl
    fake = os.path.join(work, "curl")
    with open(fake, "w") as f:
        f.write('#!/bin/sh\necho "curl 0.0.0 (substitute)"\n')
    os.chmod(fake, 0o755)
    before = request_count(req_log)
    code, out, err = run_capture(args(p4, os.path.join(work, "run_pin"), "--curl", fake))
    emit("pin_mismatch", sha_file(fake), {"exit": 6, "code": "FFOREST-REF-526", "fetches": 0},
         {"exit": code, "code": out.get("refusal", {}).get("code"), "fetches": request_count(req_log) - before}, code)

    # 7: rerun on the same fixtures
    def digests(root):
        d = {}
        for n in sorted(os.listdir(os.path.join(root, "mirror", "week1", "receipts"))):
            with open(os.path.join(root, "mirror", "week1", "receipts", n), encoding="utf-8") as rf:
                r = json.load(rf)
            d[n] = (r["content_sha256"], r["terms_sha256"])
        return d
    first = digests(root1)
    code, out, err = run_capture(args(p4, root1))
    second = digests(root1)
    emit("rerun_idempotent", man_sha, {"same_digests": True, "receipts": 2}, {"same_digests": first == second, "receipts": len(second)}, code)

    # 8: layout
    ok_digest = sha_file(os.path.join(FIX, "normal.txt"))
    layout = {
        "receipts_dir": sorted(os.listdir(rdir)),
        "t1_in_mirror": os.path.isfile(os.path.join(root1, "mirror", "week1", "raw", ok_digest)),
        "t3_in_custody": os.path.isfile(os.path.join(root1, "custody", "week1", "raw", gz_digest)),
        "t3_in_mirror": os.path.exists(os.path.join(root1, "mirror", "week1", "raw", gz_digest)),
        "t1_in_custody": os.path.exists(os.path.join(root1, "custody", "week1", "raw", ok_digest)),
        "custody_mode": oct(os.stat(os.path.join(root1, "custody")).st_mode & 0o777),
    }
    emit("layout", man_sha, {
        "receipts_dir": ["usfs.fixture_gz__1.json", "usfs.fixture_ok__1.json"], "t1_in_mirror": True, "t3_in_custody": True,
        "t3_in_mirror": False, "t1_in_custody": False, "custody_mode": "0o700"}, layout, 0)

    # 9: terms change
    one = write_inputs("terms", [("usfs.fixture_ok", "1", "/normal.txt", "T1")], {"usfs": []})
    with open(control, "w") as f:
        f.write("changed")
    root9 = os.path.join(work, "run_terms")
    code, out, err = run_capture(args(one, root9))
    s = out.get("summary", {})
    prow = (s.get("pending_rows") or [{}])[0]
    changed_sha = sha_file(os.path.join(FIX, "terms_changed.html"))
    observed = {
        "exit": code, "code": prow.get("refusal", {}).get("code"),
        "event": (prow.get("events") or [{}])[0].get("kind"),
        "content_in_custody": os.path.isfile(os.path.join(root9, "custody", "week1", "raw", ok_digest)),
        "content_in_mirror": os.path.exists(os.path.join(root9, "mirror", "week1", "raw", ok_digest)),
        "terms_snapshot_in_custody": os.path.isfile(os.path.join(root9, "custody", "week1", "raw", changed_sha)),
    }
    with open(control, "w") as f:
        f.write("")
    emit("terms_change", sha_file(one["manifest"]), {
        "exit": 4, "code": "FFOREST-REF-268", "event": "TermsChange", "content_in_custody": True, "content_in_mirror": False,
        "terms_snapshot_in_custody": True}, observed, code)

    # 10: redirect off the list
    red = write_inputs("redirect", [("usfs.fixture_red", "1", "/redirect", "T1")], {"usfs": []})
    before = request_count(req_log)
    code, out, err = run_capture(args(red, os.path.join(work, "run_redirect")))
    s = out.get("summary", {})
    with open(req_log, encoding="utf-8") as f:
        paths = [json.loads(x)["path"] for x in f.read().splitlines()[before:]]
    emit("redirect_off_list", sha_file(red["manifest"]), {"exit": 4, "codes": ["FFOREST-REF-268"], "requested": ["/redirect"]},
         {"exit": code, "codes": codes(s), "requested": paths}, code)

    # 11: role check, no injection: this account is not fforest-mirror
    before = request_count(req_log)
    root11 = os.path.join(work, "run_role")
    code, out, err = run_capture(args(p4, root11), inject=False)
    emit("role_check", man_sha, {"exit": 7, "code": "FFOREST-REF-330", "requests": 0, "root_created": False},
         {"exit": code, "code": out.get("refusal", {}).get("code"), "requests": request_count(req_log) - before,
          "root_created": os.path.exists(root11)}, code)

    # 12: mirror-user.sh --dry-run
    plan_root = os.path.join(work, "plan_root")
    os.makedirs(plan_root)
    try:
        import pwd
        before_user = pwd.getpwnam("fforest-mirror").pw_uid
    except KeyError:
        before_user = None
    p = subprocess.run(["bash", os.path.join(ROOT, "scripts", "host", "mirror-user.sh"), "--dry-run", "--root", plan_root],
                       capture_output=True, text=True, timeout=60, check=False)
    try:
        after_user = pwd.getpwnam("fforest-mirror").pw_uid
    except KeyError:
        after_user = None
    out = p.stdout
    emit("mirror_user_dry_run", sha_file(os.path.join(ROOT, "scripts", "host", "mirror-user.sh")),
         {"exit": 0, "user": True, "group": True, "custody_0700": True, "nothing_changed": True},
         {"exit": p.returncode, "user": "user=fforest-mirror" in out, "group": "group=fforest-mirror" in out,
          "custody_0700": f"-m 0700 {plan_root}/custody" in out,
          "nothing_changed": os.listdir(plan_root) == [] and before_user == after_user and "nothing was changed" in out},
         p.returncode)

    # extra: a stalled path is Pending/268 and does not hang the run
    stall = write_inputs("stall", [("usfs.fixture_stall", "1", "/stall", "T1")], {"usfs": []})
    t0 = time.monotonic()
    code, out, err = run_capture(args(stall, os.path.join(work, "run_stall")))
    emit("stall_timeout", sha_file(stall["manifest"]), {"exit": 4, "codes": ["FFOREST-REF-268"], "bounded": True},
         {"exit": code, "codes": codes(out.get("summary", {})), "bounded": time.monotonic() - t0 < 30}, code)


if __name__ == "__main__":
    if len(sys.argv) >= 2 and sys.argv[1] == "--live":
        if len(sys.argv) != 3:
            sys.exit("usage: data_week1_capture.sh --live registries/m0_week1_mirror.toml")
        rc = live(sys.argv[2])
    elif len(sys.argv) == 1:
        rc = fixture()
    else:
        sys.exit("usage: data_week1_capture.sh [--live MANIFEST]")
    sys.exit(rc)
