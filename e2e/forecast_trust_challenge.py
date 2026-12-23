"""Independent process challenge for forecast time, identity, procedure, and info-set trust
(ff-wp-08-w8c.6).

Runs fresh compiled `fforest` CLI processes against disposable stores, independently checks
committed ledger/CAS state against ordered evidence expectations, and emits one structured
NDJSON record per step.
"""

import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import resource
import shutil
import subprocess
import sys
import time


def p8(obj) -> str:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"))


def main() -> int:
    fforest_bin, probe_bin, work_root_s, log_path_s, git_rev = sys.argv[1:6]
    work_root = Path(work_root_s)
    log_path = Path(log_path_s)
    plat = f"{platform.system()}-{platform.machine()}"
    evidence_hex = "ee" * 32
    dist_json = '{"Closed":{"Normal":{"mu":32,"sd":2}}}'
    dist_alt = '{"Closed":{"Normal":{"mu":33,"sd":2}}}'
    dist_alt2 = '{"Closed":{"Normal":{"mu":34,"sd":2}}}'

    records = []
    failed = 0

    def probe(store: Path, world: str, cmd: str, *extra: str):
        out = subprocess.check_output(
            [probe_bin, cmd, str(store), world, *extra], timeout=60
        )
        return json.loads(out)

    def run_fforest(store: Path, world: str, argv: list[str], env_extra: dict[str, str]):
        env = {
            "PATH": os.environ.get("PATH", ""),
            "HOME": str(work_root),
            "FFOREST_STORE": str(store),
            "FFOREST_STORAGE_EVIDENCE": evidence_hex,
        }
        env.update(env_extra)
        full_argv = [fforest_bin, "forecast", *argv, "--world", world, "--json"]
        t0 = time.monotonic()
        proc = subprocess.run(full_argv, env=env, capture_output=True, text=True, timeout=60)
        elapsed_ms = round((time.monotonic() - t0) * 1000.0, 3)
        rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        # macOS reports ru_maxrss in bytes; Linux reports KiB.
        peak_rss_kb = int(rss // 1024) if sys.platform == "darwin" else int(rss)
        payload = None
        if proc.stdout.strip():
            try:
                payload = json.loads(proc.stdout)
            except json.JSONDecodeError:
                payload = {"raw_stdout": proc.stdout.strip()}
        return proc.returncode, payload, proc.stderr.strip(), elapsed_ms, peak_rss_kb, full_argv

    def record_case(
        case: str,
        expected_class: str,
        actual_class: str,
        expected_refusal,
        actual_refusal,
        exit_code: int,
        expected_exit: int,
        commit_digest,
        before_head,
        after_head,
        elapsed_ms: float,
        peak_rss_kb: int,
        command: list[str],
        ok: bool,
        note: str = "",
    ):
        nonlocal failed
        verdict = "pass" if ok else "fail"
        if not ok:
            failed += 1
        row = {
            "ts": datetime.datetime.now(datetime.timezone.utc).isoformat(),
            "bead": "ff-wp-08-w8c.6",
            "case": case,
            "expected_class": expected_class,
            "actual_class": actual_class,
            "expected_refusal": expected_refusal,
            "actual_refusal": actual_refusal,
            "exit_code": exit_code,
            "expected_exit": expected_exit,
            "commit_digest": commit_digest,
            "before_head": before_head,
            "after_head": after_head,
            "elapsed_ms": elapsed_ms,
            "peak_rss_kb": peak_rss_kb,
            "verdict": verdict,
            "command": command,
            "revision": git_rev,
            "platform": plat,
            "note": note,
        }
        records.append(row)
        with log_path.open("a", encoding="utf-8") as fh:
            fh.write(json.dumps(row, sort_keys=True) + "\n")

    # ------------------------------------------------------------------
    # Store 1: Real world — primary trust boundary & negative controls
    # ------------------------------------------------------------------
    s_real = work_root / "store_real"
    meta = probe(s_real, "real:public", "setup")
    q_json = meta["question_json"]
    info_hist = meta["info_hist"]
    empty_info = meta["empty_info_digest"]
    early_s = str(meta["clock_early_us"])
    bound_s = str(meta["clock_boundary_us"])
    after_s = str(meta["clock_after_us"])
    ov_lo_s = str(meta["clock_overlap_lo_us"])
    ov_hi_s = str(meta["clock_overlap_hi_us"])
    due_s = str(meta["now_due_us"])

    proc_v1 = p8({
        "data_contract": "55" * 32,
        "fitting_and_update": "44" * 32,
        "model": "11" * 32,
        "pooling_rule": "66" * 32,
        "prompt_and_config": "22" * 32,
        "tools": "33" * 32,
    })
    proc_v2 = p8({
        "data_contract": "55" * 32,
        "fitting_and_update": "44" * 32,
        "model": "aa" * 32,
        "pooling_rule": "66" * 32,
        "prompt_and_config": "22" * 32,
        "tools": "33" * 32,
    })
    base_reg_args = [
        "register", "--question", q_json, "--dist", dist_json,
        "--rule", "strict", "--baseline", "persistence",
    ]

    # Case 1: Missing clock (uninitialized EPOCH) refuses 222/3, head unchanged.
    h0 = probe(s_real, "real:public", "inspect")["head"]
    rc, pay, err, ms, rss, cmd = run_fforest(
        s_real, "real:public", base_reg_args,
        {"FFOREST_PRINCIPAL": "human:alice:analyst", "FFOREST_INFO_SET": info_hist, "FFOREST_PROCEDURE": proc_v1},
    )
    h1 = probe(s_real, "real:public", "inspect")["head"]
    ref = pay.get("code") if isinstance(pay, dict) else None
    record_case(
        "missing_clock_epoch_refused", "write_refused", "write_refused" if rc == 3 else "unexpected",
        "FFOREST-REF-222", ref, rc, 3, None, h0, h1, ms, rss, cmd,
        rc == 3 and ref == "FFOREST-REF-222" and h0 == h1,
    )

    # Case 2: Missing FFOREST_INFO_SET refuses 224/3 (never fabricates b"[]").
    rc, pay, err, ms, rss, cmd = run_fforest(
        s_real, "real:public", base_reg_args,
        {"FFOREST_PRINCIPAL": "human:alice:analyst", "FFOREST_LEDGER_CLOCK_US": early_s, "FFOREST_PROCEDURE": proc_v1},
    )
    h1 = probe(s_real, "real:public", "inspect")["head"]
    ref = pay.get("code") if isinstance(pay, dict) else None
    record_case(
        "missing_info_set_refused", "write_refused", "write_refused" if rc == 3 else "unexpected",
        "FFOREST-REF-224", ref, rc, 3, None, h0, h1, ms, rss, cmd,
        rc == 3 and ref == "FFOREST-REF-224" and h0 == h1,
    )

    # Cases 3-5: Exact boundary (== window.lo), after (> window.lo), interval overlap -> 222/3.
    for cname, clock_env in [
        ("strict_exact_boundary_222", {"FFOREST_LEDGER_CLOCK_US": bound_s}),
        ("strict_after_window_222", {"FFOREST_LEDGER_CLOCK_US": after_s}),
        ("strict_interval_overlap_222", {"FFOREST_LEDGER_CLOCK_LO_US": ov_lo_s, "FFOREST_LEDGER_CLOCK_HI_US": ov_hi_s}),
    ]:
        env = {"FFOREST_PRINCIPAL": "human:alice:analyst", "FFOREST_INFO_SET": info_hist, "FFOREST_PROCEDURE": proc_v1, **clock_env}
        rc, pay, err, ms, rss, cmd = run_fforest(s_real, "real:public", base_reg_args, env)
        h1 = probe(s_real, "real:public", "inspect")["head"]
        ref = pay.get("code") if isinstance(pay, dict) else None
        record_case(
            cname, "write_refused", "write_refused" if rc == 3 else "unexpected",
            "FFOREST-REF-222", ref, rc, 3, None, h0, h1, ms, rss, cmd,
            rc == 3 and ref == "FFOREST-REF-222" and h0 == h1,
        )

    # Cases 6-9: Principal refusal (missing, baseline, reference string, reference JSON) -> 235/3.
    for cname, pval in [
        ("principal_missing_235", ""),
        ("principal_baseline_235", "baseline:persistence"),
        ("principal_reference_235", "reference:tx.tfs.ttpt:tx.ttpt.pine_saw"),
        ("principal_reference_json_235", p8({"Reference": {"institution": "tx.tfs.ttpt", "series": "tx.ttpt.pine_saw"}})),
    ]:
        env = {"FFOREST_PRINCIPAL": pval, "FFOREST_INFO_SET": info_hist, "FFOREST_LEDGER_CLOCK_US": early_s, "FFOREST_PROCEDURE": proc_v1}
        rc, pay, err, ms, rss, cmd = run_fforest(s_real, "real:public", base_reg_args, env)
        h1 = probe(s_real, "real:public", "inspect")["head"]
        ref = pay.get("code") if isinstance(pay, dict) else None
        record_case(
            cname, "write_refused", "write_refused" if rc == 3 else "unexpected",
            "FFOREST-REF-235", ref, rc, 3, None, h0, h1, ms, rss, cmd,
            rc == 3 and ref == "FFOREST-REF-235" and h0 == h1,
        )

    # Case 10: Deliberately unqualified fixture registration (HostClock, no witness yet).
    # Must record TimeSource::HostClock + receipt:null (NEVER Mirror) and remain ineligible (225) on ledger read!
    rc, pay, err, ms, rss, cmd = run_fforest(
        s_real, "real:public", base_reg_args,
        {"FFOREST_PRINCIPAL": "agent:cli:m:1:sess-fixture", "FFOREST_INFO_SET": info_hist,
         "FFOREST_LEDGER_CLOCK_US": early_s, "FFOREST_PROCEDURE": proc_v1},
    )
    insp1 = probe(s_real, "real:public", "inspect")
    fixture_cand = insp1["records"][-1]
    led_rc, led_pay, _, _, _, _ = run_fforest(
        s_real, "real:public", ["ledger"],
        {"FFOREST_PRINCIPAL": "human:owner:owner", "FFOREST_LEDGER_CLOCK_US": early_s},
    )
    led_row = [r for r in led_pay["records"] if r["id"] == fixture_cand["id"]][0]
    ok10 = (
        rc == 0 and led_rc == 0
        and fixture_cand["recorded"]["evidence"] == {"receipt": None, "source": "HostClock"}
        and fixture_cand["author"] == {"Agent": {"model": "m", "program": "cli", "session": "sess-fixture", "version": "1"}}
        and led_row["eligibility"] == "ineligible"
        and led_row["eligibility_refusal"] == "FFOREST-REF-225"
        and led_row["witness"] is None
    )
    record_case(
        "unqualified_fixture_hostclock_and_225", "unqualified_ineligible", led_row["eligibility"],
        "FFOREST-REF-225", led_row["eligibility_refusal"], rc, 0, pay.get("id") if isinstance(pay, dict) else None,
        h0, insp1["head"], ms, rss, cmd, ok10,
        note="verifies HostClock (not Mirror) and ineligible 225 without witness",
    )

    # Case 11: Timely witness covers Batch 1 (timely qualified control -> eligible!).
    w1 = probe(s_real, "real:public", "sign_head_at", "15")
    h_w1 = w1["head"]
    rc, pay, _, ms, rss, cmd = run_fforest(s_real, "real:public", ["ledger"], {})
    led_b1 = [r for r in pay["records"] if r["id"] == fixture_cand["id"]][0]
    ok11 = (
        rc == 0
        and led_b1["eligibility"] == "eligible"
        and led_b1["eligibility_refusal"] is None
        and led_b1["witness"] is not None
    )
    record_case(
        "timely_qualified_control_eligible", "eligible", led_b1["eligibility"],
        None, led_b1["eligibility_refusal"], rc, 0, fixture_cand["id"],
        h_w1, h_w1, ms, rss, cmd, ok11,
        note="independent timely GitReceive witness strictly before window.lo",
    )

    # Case 12: Batch 2 registered AFTER Batch 1's witness with changed procedure (proc_v2) + JSON Model principal.
    # Batch 1's witness covers ONLY another/earlier batch -> Batch 2 MUST stay ineligible (225) and have distinct procedure!
    model_p_json = p8({"Model": {"id": "pine-model", "version": {"major": 2, "minor": 1, "patch": 0}}})
    rc, pay, _, ms, rss, cmd = run_fforest(
        s_real, "real:public",
        ["register", "--question", q_json, "--dist", dist_alt, "--rule", "strict", "--baseline", "persistence"],
        {"FFOREST_PRINCIPAL": model_p_json, "FFOREST_INFO_SET": info_hist,
         "FFOREST_LEDGER_CLOCK_US": early_s, "FFOREST_PROCEDURE": proc_v2},
    )
    insp2 = probe(s_real, "real:public", "inspect")
    b2_cand = insp2["records"][-1]
    _, led2, _, _, _, _ = run_fforest(s_real, "real:public", ["ledger"], {})
    led_b2 = [r for r in led2["records"] if r["id"] == b2_cand["id"]][0]
    ok12 = (
        rc == 0
        and b2_cand["procedure"] != fixture_cand["procedure"]
        and b2_cand["author"] == {"Model": {"id": "pine-model", "version": {"major": 2, "minor": 1, "patch": 0}}}
        and led_b2["eligibility"] == "ineligible"
        and led_b2["eligibility_refusal"] == "FFOREST-REF-225"
        and led_b2["witness"] is None
    )
    record_case(
        "other_batch_witness_does_not_cover_new_segment", "ineligible", led_b2["eligibility"],
        "FFOREST-REF-225", led_b2["eligibility_refusal"], rc, 0, b2_cand["id"],
        h_w1, insp2["head"], ms, rss, cmd, ok12,
        note="distinct FMT-FORECASTER-1 segment; earlier witness does not qualify batch 2",
    )

    # Case 13: Late same-batch witness (day 35 >= window.lo day 30) -> Batch 2 STILL ineligible (225)!
    w_late = probe(s_real, "real:public", "sign_head_at", "35")
    rc, pay, _, ms, rss, cmd = run_fforest(s_real, "real:public", ["ledger"], {})
    led_b2_late = [r for r in pay["records"] if r["id"] == b2_cand["id"]][0]
    ok13 = (
        rc == 0
        and led_b2_late["eligibility"] == "ineligible"
        and led_b2_late["eligibility_refusal"] == "FFOREST-REF-225"
        and led_b2_late["witness"] is None
        and led_b2_late["witness_bounds"] is not None
    )
    record_case(
        "late_same_batch_witness_ineligible", "ineligible", led_b2_late["eligibility"],
        "FFOREST-REF-225", led_b2_late["eligibility_refusal"], rc, 0, b2_cand["id"],
        insp2["head"], w_late["head"], ms, rss, cmd, ok13,
        note="witness at day 35 >= window.lo day 30 must not qualify batch 2",
    )

    # Case 14: Store-bound ledger_clock.p8.json + principal.p8.json + procedure.p8.json ignore caller env hints!
    admitted_clock = {
        "evidence": {"receipt": "ab" * 32, "source": "Witness"},
        "hi": meta["clock_early_us"] + 86_400_000_000,
        "lo": meta["clock_early_us"],
    }
    bound_principal = {"Human": {"person": "bound-op", "role": "forecaster"}}
    bound_proc = {
        "correction": {"correction": "77" * 32, "kind": "Corrected"},
        "identity": json.loads(proc_v1),
    }
    (s_real / "ledger_clock.p8.json").write_text(p8(admitted_clock), encoding="utf-8")
    (s_real / "principal.p8.json").write_text(p8(bound_principal), encoding="utf-8")
    (s_real / "procedure.p8.json").write_text(p8(bound_proc), encoding="utf-8")

    h_pre_bound = probe(s_real, "real:public", "inspect")["head"]
    rc_a, pay_a, _, ms_a, rss_a, cmd_a = run_fforest(
        s_real, "real:public",
        ["register", "--question", q_json, "--dist", dist_alt2, "--rule", "strict", "--baseline", "persistence"],
        {"FFOREST_PRINCIPAL": "baseline:persistence", "FFOREST_LEDGER_CLOCK_US": after_s,
         "FFOREST_PROCEDURE": "00" * 32, "FFOREST_INFO_SET": info_hist},
    )
    h_post_a = probe(s_real, "real:public", "inspect")["head"]
    rc_b, pay_b, _, _, _, _ = run_fforest(
        s_real, "real:public",
        ["register", "--question", q_json, "--dist", dist_alt2, "--rule", "strict", "--baseline", "persistence"],
        {"FFOREST_PRINCIPAL": "human:spoof:admin", "FFOREST_LEDGER_CLOCK_US": early_s,
         "FFOREST_PROCEDURE": "ff" * 32, "FFOREST_INFO_SET": info_hist},
    )
    insp3 = probe(s_real, "real:public", "inspect")
    b3_cand = insp3["records"][-1]
    ok14 = (
        rc_a == 0 and rc_b == 0 and pay_a == pay_b and h_post_a == insp3["head"]
        and b3_cand["author"] == bound_principal
        and b3_cand["recorded"] == admitted_clock
        and b3_cand["correction"] == {"correction": "77" * 32, "kind": "Corrected"}
    )
    record_case(
        "store_bound_context_ignores_env_hints", "admitted_context_invariant",
        "admitted_context_invariant" if ok14 else "drifted",
        None, None, rc_a, 0, b3_cand["id"], h_pre_bound, insp3["head"], ms_a, rss_a, cmd_a, ok14,
        note="changing ignored FFOREST_LEDGER_CLOCK_US/PRINCIPAL/PROCEDURE yields identical commit",
    )

    # Case 15: Real process restart with projection/cache removed ONLY in a scratch copy ->
    # compare original immutable ledger vs rebuilt projection at the exact same cut!
    _, led_before_restart, _, _, _, _ = run_fforest(s_real, "real:public", ["ledger"], {})
    _, due_before_restart, _, _, _, _ = run_fforest(s_real, "real:public", ["due", "--now", due_s], {})
    s_real_copy = work_root / "store_real_rebuild_copy"
    if s_real_copy.exists():
        shutil.rmtree(str(s_real_copy))
    shutil.copytree(str(s_real), str(s_real_copy))
    for stray in [s_real_copy / "forecast_questions.p8.json", s_real_copy / "projections"]:
        if stray.is_dir():
            shutil.rmtree(str(stray))
        elif stray.is_file():
            stray.unlink()
    rc_l, led_after_restart, _, ms_l, rss_l, cmd_l = run_fforest(s_real_copy, "real:public", ["ledger"], {})
    rc_d, due_after_restart, _, _, _, _ = run_fforest(s_real_copy, "real:public", ["due", "--now", due_s], {})
    orig_head_cut = probe(s_real, "real:public", "inspect")["head"]
    copy_head_cut = probe(s_real_copy, "real:public", "inspect")["head"]
    ok15 = (
        rc_l == 0 and rc_d == 0
        and orig_head_cut == copy_head_cut
        and led_before_restart == led_after_restart
        and due_before_restart == due_after_restart
    )
    record_case(
        "process_restart_rebuilt_projection_parity", "rebuild_parity",
        "rebuild_parity" if ok15 else "mismatch",
        None, None, rc_l, 0, None, orig_head_cut, copy_head_cut, ms_l, rss_l, cmd_l, ok15,
        note="deleted advisory/projection caches only in scratch copy; fresh process reproduces original ledger & due byte-for-byte",
    )

    # ------------------------------------------------------------------
    # Store 2: Shadow world — uninitialized EPOCH record + later timely witness,
    #          unretained empty info_set, and late first publication (Availability)
    # ------------------------------------------------------------------
    s_shadow = work_root / "store_shadow"
    m_sh = probe(s_shadow, "shadow:pilot", "setup")
    # Case 16: Inject raw EPOCH+receipt:None registration, retain empty info_set, add timely witness -> STILL ineligible (225)!
    probe(s_shadow, "shadow:pilot", "retain_empty")
    ep = probe(s_shadow, "shadow:pilot", "inject_epoch", m_sh["empty_info_digest"])
    w_ep = probe(s_shadow, "shadow:pilot", "sign_head_at", "15")
    rc, pay, _, ms, rss, cmd = run_fforest(s_shadow, "shadow:pilot", ["ledger"], {})
    ep_row = [r for r in pay["records"] if r["id"] == ep["candidate_id"]][0]
    ok16 = (
        rc == 0
        and ep_row["eligibility"] == "ineligible"
        and ep_row["eligibility_refusal"] == "FFOREST-REF-225"
        and ep_row["witness"] is not None
    )
    record_case(
        "epoch_record_not_promoted_by_later_witness", "ineligible", ep_row["eligibility"],
        "FFOREST-REF-225", ep_row["eligibility_refusal"], rc, 0, ep["candidate_id"],
        ep["head"], w_ep["head"], ms, rss, cmd, ok16,
        note="uninitialized EPOCH+receipt:None stays ineligible 225 even after timely witness",
    )

    # Case 17: Unretained empty info_set stays ineligible (225) after witnessing.
    s_empty = work_root / "store_empty"
    m_em = probe(s_empty, "shadow:empty-check", "setup")
    ep2 = probe(s_empty, "shadow:empty-check", "inject_epoch", m_em["empty_info_digest"])
    # Also test normal non-epoch registration with unretained empty info_set via deleting info/<hex>.json after register!
    s_unret = work_root / "store_unretained_empty"
    m_ur = probe(s_unret, "shadow:unret", "setup")
    # Register using retained history, then remove its info/<hex>.json to verify unretained manifest exclusion -> 225.
    rc_u, pay_u, _, ms_u, rss_u, cmd_u = run_fforest(
        s_unret, "shadow:unret",
        ["register", "--question", m_ur["question_json"], "--dist", dist_json, "--rule", "strict", "--baseline", "persistence"],
        {"FFOREST_PRINCIPAL": "human:alice:analyst", "FFOREST_INFO_SET": m_ur["info_hist"], "FFOREST_LEDGER_CLOCK_US": str(m_ur["clock_early_us"])},
    )
    probe(s_unret, "shadow:unret", "sign_head_at", "15")
    (s_unret / "info" / f"{m_ur['info_hist']}.json").unlink()
    rc_ul, led_ul, _, ms_ul, rss_ul, cmd_ul = run_fforest(s_unret, "shadow:unret", ["ledger"], {})
    ur_row = [r for r in led_ul["records"] if r["id"] == pay_u["id"]][0]
    ok17 = (
        rc_u == 0 and rc_ul == 0
        and ur_row["eligibility"] == "ineligible"
        and ur_row["eligibility_refusal"] == "FFOREST-REF-225"
        and ur_row["witness"] is not None
    )
    record_case(
        "unretained_manifest_excluded_225", "ineligible", ur_row["eligibility"],
        "FFOREST-REF-225", ur_row["eligibility_refusal"], rc_ul, 0, pay_u["id"],
        None, None, ms_ul, rss_ul, cmd_ul, ok17,
        note="removed info/<hex>.json forces 225 even with valid timely witness",
    )

    # Case 18: Separate late first publication (Availability rule) — after first publication refuses 222/3!
    s_pub = work_root / "store_avail_pub"
    m_pub = probe(s_pub, "shadow:avail", "setup")
    pub_info = probe(s_pub, "shadow:avail", "stage_first_pub", "100")
    h_pub = pub_info["head"]
    rc_p, pay_p, _, ms_p, rss_p, cmd_p = run_fforest(
        s_pub, "shadow:avail",
        ["register", "--question", m_pub["question_json"], "--dist", dist_json, "--rule", "availability", "--baseline", "persistence"],
        {"FFOREST_PRINCIPAL": "human:alice:analyst", "FFOREST_INFO_SET": m_pub["info_hist"],
         "FFOREST_LEDGER_CLOCK_US": str(pub_info["published_us"])},
    )
    h_pub_after = probe(s_pub, "shadow:avail", "inspect")["head"]
    ref_p = pay_p.get("code") if isinstance(pay_p, dict) else None
    ok18 = rc_p == 3 and ref_p == "FFOREST-REF-222" and h_pub == h_pub_after
    record_case(
        "availability_after_first_publication_222", "write_refused", "write_refused" if rc_p == 3 else "unexpected",
        "FFOREST-REF-222", ref_p, rc_p, 3, None, h_pub, h_pub_after, ms_p, rss_p, cmd_p, ok18,
        note="availability rule refuses 222 at first_publication.published.lo",
    )

    # ------------------------------------------------------------------
    # Store 3: Sim world — exempt from external witness
    # ------------------------------------------------------------------
    s_sim = work_root / "store_sim"
    m_sim = probe(s_sim, "sim:W-11", "setup")
    sim_sel = m_sim["world"]
    h_sim0 = probe(s_sim, sim_sel, "inspect")["head"]
    rc_s, pay_s, _, ms_s, rss_s, cmd_s = run_fforest(
        s_sim, sim_sel,
        ["register", "--question", m_sim["question_json"], "--dist", dist_json, "--rule", "strict", "--baseline", "persistence"],
        {"FFOREST_PRINCIPAL": "agent:sim:m:1:sess-sim", "FFOREST_INFO_SET": m_sim["info_hist"],
         "FFOREST_LEDGER_CLOCK_US": str(m_sim["clock_early_us"])},
    )
    h_sim1 = probe(s_sim, sim_sel, "inspect")["head"]
    rc_sl, led_sim, _, _, _, _ = run_fforest(s_sim, sim_sel, ["ledger"], {})
    sim_row = [r for r in led_sim["records"] if r["id"] == pay_s["id"]][0]
    ok19 = rc_s == 0 and rc_sl == 0 and sim_row["eligibility"] == "exempt" and sim_row["eligibility_refusal"] is None
    record_case(
        "sim_world_exempt_from_external_witness", "exempt", sim_row["eligibility"],
        None, sim_row["eligibility_refusal"], rc_s, 0, pay_s["id"],
        h_sim0, h_sim1, ms_s, rss_s, cmd_s, ok19,
    )

    # ------------------------------------------------------------------
    # Store 4: Bootstrap continuity — FMT-BOOTCHAIN-1 preserves BootReceipt evidence ceiling
    # ------------------------------------------------------------------
    s_boot = work_root / "store_boot"
    m_boot = probe(s_boot, "real:public", "setup")
    imp_b = probe(s_boot, "real:public", "import_boot", m_boot["hist_sha"], "15")
    rc_bl, led_boot, _, ms_bl, rss_bl, cmd_bl = run_fforest(s_boot, "real:public", ["ledger"], {})
    ok20 = (
        imp_b["imported"] == 2 and imp_b["ineligible"] == 0 and rc_bl == 0
        and len(led_boot["records"]) == 2
        and all(r["eligibility"] == "eligible" and r["witness"] is not None for r in led_boot["records"])
    )
    record_case(
        "bootstrap_continuity_bootreceipt_ceiling", "eligible",
        led_boot["records"][0]["eligibility"] if led_boot.get("records") else "empty",
        None, None, rc_bl, 0, led_boot["records"][0]["id"] if led_boot.get("records") else None,
        None, imp_b["head"], ms_bl, rss_bl, cmd_bl, ok20,
        note="FMT-BOOTCHAIN-1 imported batch retains original BootReceipt witness bounds",
    )

    summary = {
        "bead": "ff-wp-08-w8c.6",
        "total": len(records),
        "passed": len(records) - failed,
        "failed": failed,
        "revision": git_rev,
        "platform": plat,
        "log": str(log_path),
    }
    print(json.dumps(summary, sort_keys=True))
    return 0 if failed == 0 and len(records) == 20 else 1


if __name__ == "__main__":
    raise SystemExit(main())
