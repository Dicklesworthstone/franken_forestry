#!/usr/bin/env python3
"""Quantitative wedge, economics, and sibling base-rate probe for Pass B5 (PQ-5).

Pure Python stdlib only (run with `python3 -I`).
1. Quantifies single-stand vs spatial wood-basket economic leverage on MOR_CASE E207-E239 inputs.
2. Computes exact infinite-horizon Faustmann LEV (missing from the industry report, E205).
3. Verifies live read-only sibling repo metrics (franken_mining, frankensim, franken_accounting)
   so all sibling base-rate facts are freshly checked against disk.
"""

import json
import os
import re
from pathlib import Path


def faustmann_lev(net_harvest_rev: float, reforest_cost: float, annual_carry: float, r: float, T: int) -> float:
    """Exact infinite-horizon Faustmann Land Expectation Value ($/acre).

    LEV = (R_T - C_0 * (1+r)^T) / ((1+r)^T - 1) - a / r
    (assuming reforestation C_0 at t=0, harvest R_T at t=T repeated forever, annual carry a).
    """
    growth_factor = (1.0 + r) ** T
    return (net_harvest_rev - reforest_cost * growth_factor) / (growth_factor - 1.0) - annual_carry / r


def finite_20yr_irr(
    purchase_per_ac: float,
    harvest_frac_per_yr: float,
    gross_stumpage_per_ac: float,
    reforest_per_ac: float,
    carry_per_ac: float,
    g_timber: float,
    g_land: float,
    horizon: int = 20,
) -> float:
    """Reconstructs the illustrative 20-year normalized-harvest DCF from E207/E210."""
    def npv(r: float) -> float:
        val = -purchase_per_ac
        for t in range(1, horizon + 1):
            stump_t = gross_stumpage_per_ac * ((1.0 + g_timber) ** t)
            ref_t = reforest_per_ac * ((1.0 + g_timber) ** t)
            carry_t = carry_per_ac * ((1.0 + g_timber) ** t)
            cf = harvest_frac_per_yr * (stump_t - ref_t) - carry_t
            if t == horizon:
                cf += purchase_per_ac * ((1.0 + g_land) ** horizon)
            val += cf / ((1.0 + r) ** t)
        return val

    lo, hi = -0.10, 0.30
    for _ in range(100):
        mid = 0.5 * (lo + hi)
        if npv(mid) > 0:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def probe_economics() -> None:
    print("=== 1. SPATIAL WOOD-BASKET VS SINGLE-STAND ECONOMIC LEVERAGE (E207-E239) ===")
    # Base E207 southern pine stand at age 28: 100 green tons/ac
    # 20% pulpwood ($8/t), 25% chip-and-saw ($18/t), 55% sawtimber ($28/t) => $2,150/ac
    tons = 100.0
    p_pulp, p_cns, p_saw = 8.0, 18.0, 28.0
    base_gross = tons * (0.20 * p_pulp + 0.25 * p_cns + 0.55 * p_saw)
    print(f"  Base final-harvest gross stumpage (E207/E208): ${base_gross:,.2f}/ac")

    # (a) Haul distance sensitivity (E230): incremental freight at $0.15/ton-mile (typical southern log truck ~25t load, $3.75/loaded-mi)
    for extra_miles in [20, 40, 60]:
        freight_hit = 0.15 * extra_miles  # $/ton
        # Stumpage netback floors at $0 if pulpwood cannot cover haul (left on site or chipped at loss)
        eff_pulp = max(0.0, p_pulp - freight_hit)
        eff_cns = max(0.0, p_cns - freight_hit)
        eff_saw = max(0.0, p_saw - freight_hit)
        rev = tons * (0.20 * eff_pulp + 0.25 * eff_cns + 0.55 * eff_saw)
        pct = (rev - base_gross) / base_gross * 100.0
        print(f"  +{extra_miles:2d} mi haul (@$0.15/t-mi => -${freight_hit:.2f}/t): gross=${rev:,.2f}/ac ({pct:+.1f}%) | pulp net=${eff_pulp:.2f}/t")

    # (b) Merchandising / bucking misallocation (E189, E214): 20% of sawtimber downgraded to CNS, 20% of CNS downgraded to pulp
    rev_misbuck = tons * (
        (0.20 + 0.20 * 0.25) * p_pulp
        + (0.80 * 0.25 + 0.20 * 0.55) * p_cns
        + (0.80 * 0.55) * p_saw
    )
    print(f"  Merchandising/bucking error (20% one-grade downgrade): gross=${rev_misbuck:,.2f}/ac ({(rev_misbuck-base_gross)/base_gross*100:+.1f}%)")

    # (c) Residue / pulp-mill closure shock (E229, E238): pulpwood stumpage -> $0 + thinning delayed/uncommercial
    rev_nopulp = tons * (0.20 * 0.0 + 0.25 * p_cns + 0.55 * p_saw)
    print(f"  Pulp-mill closure (pulp stumpage -> $0, direct only): gross=${rev_nopulp:,.2f}/ac ({(rev_nopulp-base_gross)/base_gross*100:+.1f}%)")
    # Also on sawmill side (E218, E239): $10m residue loss + $2m disposal = -$12m = -100% of $12m base EBITDA!
    print("  Sawmill residue-buyer loss (E218/E239): -$12.0M vs $12.0M base EBITDA (-100.0% EBITDA)")

    # (d) Pure biological yield drift (+/-15% on FVS-SN intensive plantation error, E256)
    rev_bio_lo = 0.85 * base_gross
    rev_bio_hi = 1.15 * base_gross
    print(f"  Pure biological +/-15% yield error: ${rev_bio_lo:,.2f} to ${rev_bio_hi:,.2f}/ac (+/-15.0%)")

    # (e) Reconstruct E207/E210 20-year normalized IRR & compute missing infinite-horizon Faustmann LEV
    irr_333 = finite_20yr_irr(2000.0, 333.0 / 10000.0, base_gross, 300.0, 35.0, 0.02, 0.02, 20)
    irr_357 = finite_20yr_irr(2000.0, 1.0 / 28.0, base_gross, 300.0, 35.0, 0.02, 0.02, 20)
    print(f"  Reconstructed 20-yr IRR (333 ac/yr, 2%/2% escalation): {irr_333*100:.2f}% (report E210 claims ~3.8%)")
    print(f"  Reconstructed 20-yr IRR (357 ac/yr = 10k/28, 2%/2%):   {irr_357*100:.2f}%")
    print("  Exact infinite-horizon Faustmann LEV (T=28, R=$2150, C0=$300, a=$35/yr):")
    for r in [0.03, 0.04, 0.05, 0.06]:
        lev = faustmann_lev(base_gross, 300.0, 35.0, r, 28)
        print(f"    real r={r*100:.0f}%: LEV = ${lev:,.2f}/ac (vs $2,000/ac acquisition price in E207)")


def probe_siblings() -> None:
    print("\n=== 2. LIVE READ-ONLY SIBLING REPO VERIFICATION (2026-11-27) ===")
    root = Path("~/projects").expanduser()

    # franken_mining
    fm = root / "franken_mining"
    crates_dir = fm / "crates"
    fmine_crates = sorted(p.name for p in crates_dir.iterdir() if p.is_dir() and p.name.startswith("fmine-"))
    delivery = fm / "docs" / "delivery"
    amends = sorted(p.name for p in delivery.glob("BUDGET-AMEND-*.md"))
    gates = sorted(p.name for p in delivery.glob("GATE-*.md"))
    ints = sorted(p.name for p in delivery.glob("INT-*.md"))
    kills = sorted(p.name for p in delivery.glob("KILL-*.md"))
    beads_path = fm / ".beads" / "issues.jsonl"
    status_counts: dict[str, int] = {}
    with beads_path.open() as f:
        for line in f:
            if line.strip():
                st = json.loads(line).get("status", "unknown")
                status_counts[st] = status_counts.get(st, 0) + 1
    print(f"  franken_mining: {len(fmine_crates)} fmine-* crate dirs (+ xtask)")
    print(f"  franken_mining docs/delivery: {len(amends)} BUDGET-AMEND, {len(gates)} GATE, {len(ints)} INT, {len(kills)} KILL")
    print(f"  franken_mining beads: total={sum(status_counts.values())}, by_status={status_counts}")

    # frankensim
    fs = root / "frankensim"
    cap_path = fs / "capability-maturity.json"
    caps = json.loads(cap_path.read_text()).get("capabilities", [])
    lvl_counts: dict[str, int] = {}
    for c in caps:
        lv = c.get("level", "unknown")
        lvl_counts[lv] = lvl_counts.get(lv, 0) + 1
    acq_lines = (fs / "data" / "vv-corpus" / "level-c" / "acquisition-log-v1.tsv").read_text().splitlines()[1:]
    acq_decisions = [ln.split("\t")[0] for ln in acq_lines if ln.strip()]
    admit_n = acq_decisions.count("admit")
    reject_n = acq_decisions.count("reject")
    print(f"  frankensim capabilities: total={len(caps)}, levels={lvl_counts}")
    print(f"  frankensim level-c acquisition log: {len(acq_decisions)} candidates -> {admit_n} admit, {reject_n} reject ({reject_n/len(acq_decisions)*100:.1f}% reject)")

    # franken_accounting
    fa = root / "franken_accounting"
    units_txt = (fa / "registries" / "units.toml").read_text()
    unit_codes = re.findall(r'^code\s*=\s*"([^"]+)"', units_txt, flags=re.M)
    fa_crates = sorted(p.name for p in (fa / "crates").iterdir() if p.is_dir())
    print(f"  franken_accounting: {len(fa_crates)} crate dirs; {len(unit_codes)} registered units = {unit_codes}")


def probe_mvc_resolution_calendar() -> None:
    print("\n=== 3. DUAL-CLOCK PROSPECTIVE RESOLUTION COUNT OVER 6 / 12 / 18 / 24 MONTHS ===")
    # Conservative counts of prospective public ground-truth releases after M0 freeze (month 3)
    # Note: registration starts at M3 (Month 3), so elapsed prospective window at Month M is (M - 3) months.
    streams = [
        ("East TX TTPT stumpage (bimonthly, 3 pine products)", 0.5, 3, "stumpage"),
        ("LA LDAF stumpage (quarterly, 5 areas x 3 pine)", 1.0 / 3.0, 3, "stumpage"),
        ("WA DNR trust timber sales (monthly auctions, ~8 sales/mo)", 1.0, 8, "auction_bid"),
        ("BCTS auction results (quarterly releases, ~15 licences/qtr)", 1.0 / 3.0, 15, "auction_bid"),
        ("Public REIT 10-Q regional harvest/price (WY+RYN, quarterly)", 1.0 / 3.0, 4, "macro_check"),
        ("MTBS/LCMS/LANDFIRE annual disturbance release", 1.0 / 12.0, 1, "disturbance"),
    ]
    for horizon_m in [6, 12, 18, 24]:
        active_m = max(0, horizon_m - 3)
        print(f"  Program Month {horizon_m:2d} (prospective scoring window = {active_m:2d} months):")
        tot_releases = 0
        tot_obs = 0
        for name, rel_per_mo, obs_per_rel, kind in streams:
            n_rel = int(active_m * rel_per_mo)
            n_obs = n_rel * obs_per_rel
            tot_releases += n_rel
            tot_obs += n_obs
            print(f"    - {name:60s}: {n_rel:2d} releases (~{n_obs:3d} raw rows, {kind})")
        print(f"    TOTAL prospective: {tot_releases} release epochs, ~{tot_obs} raw observations (+ retrospective FIA temporal-cut holdouts)")


if __name__ == "__main__":
    probe_economics()
    probe_siblings()
    probe_mvc_resolution_calendar()
