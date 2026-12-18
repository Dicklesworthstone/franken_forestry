"""Exact F-pivot archive drill statistics (BD-116, GATE-FCST-03, B3D-WP-03-52).

Computes F_0.05 by exact inversion of the regularized incomplete beta function I_x(a, b)
using modified Lentz continued fraction evaluation (never Monte Carlo).
"""

from __future__ import annotations

import csv
from collections.abc import Iterator
from datetime import date
import math
import re
from typing import Any

from p8 import ref218

_HEX64_RE = re.compile(r"^[0-9a-f]{64}$")

REQUIRED_ARCHIVE_COLUMNS = (
    "stream_id",
    "quarter",
    "outcome_id",
    "date",
    "value",
    "unit",
    "content_sha256",
    "locator",
)


def _betacf(a: float, b: float, x: float) -> float:
    """Evaluate continued fraction for incomplete beta via modified Lentz's method."""
    max_iter = 400
    eps = 3.0e-15
    fpmin = 1.0e-300
    qab = a + b
    qap = a + 1.0
    qam = a - 1.0
    c = 1.0
    d = 1.0 - qab * x / qap
    if abs(d) < fpmin:
        d = fpmin
    d = 1.0 / d
    h = d
    for m in range(1, max_iter + 1):
        m2 = 2 * m
        aa = m * (b - m) * x / ((qam + m2) * (a + m2))
        d = 1.0 + aa * d
        if abs(d) < fpmin:
            d = fpmin
        c = 1.0 + aa / c
        if abs(c) < fpmin:
            c = fpmin
        d = 1.0 / d
        h *= d * c
        aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2))
        d = 1.0 + aa * d
        if abs(d) < fpmin:
            d = fpmin
        c = 1.0 + aa / c
        if abs(c) < fpmin:
            c = fpmin
        d = 1.0 / d
        delta = d * c
        h *= delta
        if abs(delta - 1.0) <= eps:
            return h
    return h


def regularized_incomplete_beta(x: float, a: float, b: float) -> float:
    """Exact regularized incomplete beta I_x(a, b) for 0 <= x <= 1, a > 0, b > 0."""
    if x <= 0.0:
        return 0.0
    if x >= 1.0:
        return 1.0
    log_bt = (
        math.lgamma(a + b)
        - math.lgamma(a)
        - math.lgamma(b)
        + a * math.log(x)
        + b * math.log1p(-x)
    )
    bt = math.exp(log_bt)
    if x < (a + 1.0) / (a + b + 2.0):
        return bt * _betacf(a, b, x) / a
    return 1.0 - bt * _betacf(b, a, 1.0 - x) / b


def f_cdf(f_val: float, d1: int, d2: int) -> float:
    """CDF of F(d1, d2) at f_val >= 0."""
    if f_val <= 0.0:
        return 0.0
    x = (d1 * f_val) / (d1 * f_val + d2)
    return regularized_incomplete_beta(x, d1 / 2.0, d2 / 2.0)


def f_lower_quantile(p: float, d1: int, d2: int) -> float:
    """Exact lower quantile of F(d1, d2) by inverting I_x(d1/2, d2/2) = p."""
    if not (0.0 < p < 1.0) or d1 <= 0 or d2 <= 0:
        raise ValueError(f"invalid quantile args p={p}, d1={d1}, d2={d2}")
    lo, hi = 0.0, 1.0
    for _ in range(100):
        mid = 0.5 * (lo + hi)
        if regularized_incomplete_beta(mid, d1 / 2.0, d2 / 2.0) < p:
            lo = mid
        else:
            hi = mid
        if hi - lo <= 1e-16:
            break
    x = 0.5 * (lo + hi)
    return (d2 * x) / (d1 * (1.0 - x))


def compute_rho_hat(f_stat: float, m: int) -> float:
    """ICC point estimate rho_hat = max(0, F - 1) / (m + max(0, F - 1))."""
    excess = max(0.0, f_stat - 1.0)
    if excess == 0.0:
        return 0.0
    return excess / (m + excess)


def compute_rho_upper(f_stat: float, q: int, m: int, alpha: float = 0.05) -> tuple[float, float]:
    """Return (F_alpha, rho_upper) for balanced design (Q quarters, m outcomes/quarter)."""
    d1 = q - 1
    d2 = q * (m - 1)
    f_crit = f_lower_quantile(alpha, d1, d2)
    if f_stat <= f_crit:
        return f_crit, 0.0
    a_excess = max(0.0, f_stat / f_crit - 1.0)
    return f_crit, a_excess / (m + a_excess)


def compute_out_of_span_rate(diffs: list[float], spans: list[float]) -> float:
    """Share of slots with |d_i| > s_i."""
    if not diffs or len(diffs) != len(spans):
        raise ValueError("diffs and spans must be non-empty and equal length")
    breaches = sum(1 for d, s in zip(diffs, spans) if abs(d) > s)
    return breaches / len(diffs)


def _csv_rows(text: str) -> Iterator[list[str]]:
    """Keep one record per line so a broken quote cannot swallow the next sale."""
    for number, line in enumerate(text.splitlines(), 1):
        if line.strip():
            try:
                yield [cell.strip() for cell in next(csv.reader([line], strict=True))]
            except csv.Error as exc:
                raise ref218("bootchain.archive.csv_row", f"line {number}: {exc}") from exc


def parse_ids_csv(text: str) -> dict[str, dict[str, str]]:
    """Parse frozen docs/delivery/archive_drill/ids.csv (B3D-WP-03-52, -11)."""
    reader = _csv_rows(text)
    header = next(reader, None)
    if not header:
        raise ref218("bootchain.archive.ids_empty", "ids.csv is empty")
    expected = ["stream_id", "resolver_id", "lane_id", "series_id", "region_id"]
    if header != expected:
        raise ref218("bootchain.archive.ids_header", f"expected {expected}, got {header}")
    out: dict[str, dict[str, str]] = {}
    for cells in reader:
        if len(cells) != 5 or any(not c for c in cells):
            raise ref218("bootchain.archive.ids_row", f"incomplete ids.csv row: {cells!r}")
        sid = cells[0]
        if "/" in sid or "\\" in sid or "\0" in sid:
            raise ref218("bootchain.archive.ids_row", f"invalid stream filename {sid!r}")
        if sid in out:
            raise ref218("bootchain.archive.ids_dup", f"duplicate stream_id {sid!r}")
        out[sid] = {
            "lane_id": cells[2],
            "region_id": cells[4],
            "resolver_id": cells[1],
            "series_id": cells[3],
            "stream_id": sid,
        }
    if not out:
        raise ref218("bootchain.archive.ids_empty", "ids.csv has no streams")
    return out


def _number(text: str, field: str) -> float:
    try:
        value = float(text)
    except ValueError as exc:
        raise ref218("bootchain.archive.bad_number", f"invalid {field}: {text!r}") from exc
    if not math.isfinite(value):
        raise ref218("bootchain.archive.bad_number", f"non-finite {field}")
    return value


def load_archive_stream_csv(
    text: str,
    bd115_sha256s: set[str],
    expected_stream: str | None = None,
) -> list[dict[str, Any]]:
    """Load and validate one transcribed archive CSV against BD-115 content_sha256s (218)."""
    reader = _csv_rows(text)
    fields = next(reader, None)
    if not fields:
        raise ref218("bootchain.archive.csv_empty", "archive CSV is empty")
    if len(set(fields)) != len(fields) or "" in fields:
        raise ref218("bootchain.archive.csv_header", "duplicate or empty column")
    if ("baseline_score" in fields) != ("forecast_score" in fields):
        raise ref218("bootchain.archive.bad_score", "supply both score columns or neither")
    for req in REQUIRED_ARCHIVE_COLUMNS:
        if req not in fields:
            raise ref218("bootchain.archive.csv_col", f"missing column {req!r}")
    rows: list[dict[str, Any]] = []
    seen: set[tuple[str, str]] = set()
    for number, cells in enumerate(reader, 2):
        if len(cells) != len(fields):
            raise ref218("bootchain.archive.csv_row", f"wrong field count at row {number}")
        row = dict(zip(fields, cells))
        if any(not row[key] for key in REQUIRED_ARCHIVE_COLUMNS):
            raise ref218("bootchain.archive.csv_row", f"missing evidence at row {number}")
        sid = row["stream_id"]
        if expected_stream is not None and sid != expected_stream:
            raise ref218("bootchain.archive.stream_mismatch", f"expected {expected_stream!r}, got {sid!r}")
        q = row["quarter"]
        try:
            day = date.fromisoformat(row["date"])
        except ValueError as exc:
            raise ref218("bootchain.archive.bad_date", f"invalid date {row['date']!r}") from exc
        if day.isoformat() != row["date"] or q != f"{day.year:04d}Q{(day.month - 1) // 3 + 1}":
            raise ref218("bootchain.archive.bad_quarter", f"expected YYYY-MM-DD in {q!r}, got {row['date']!r}")
        key = (sid, row["outcome_id"])
        if key in seen:
            raise ref218("bootchain.archive.duplicate", f"repeated outcome {key!r}")
        seen.add(key)
        digest = row["content_sha256"]
        if not _HEX64_RE.match(digest):
            raise ref218("bootchain.archive.bad_sha256", f"invalid sha256 {digest!r}")
        if digest not in bd115_sha256s:
            raise ref218(
                "bootchain.archive.digest_not_capture",
                f"cited content_sha256 {digest} absent from BD-115 receipts",
            )
        entry: dict[str, Any] = {
            "content_sha256": digest,
            "date": row["date"],
            "locator": row["locator"],
            "outcome_id": row["outcome_id"],
            "quarter": q,
            "stream_id": sid,
            "unit": row["unit"],
            "value": _number(row["value"], "value"),
        }
        # Optional pre-evaluated retrospective score difference columns (baseline_score, forecast_score, span).
        if "baseline_score" in row:
            entry["diff"] = (_number(row["baseline_score"], "baseline_score")
                             - _number(row["forecast_score"], "forecast_score"))
            if not math.isfinite(entry["diff"]):
                raise ref218("bootchain.archive.bad_score", "non-finite score difference")
        if "span" in row and row["span"]:
            sp = _number(row["span"], "span")
            if sp <= 0.0:
                raise ref218("bootchain.archive.bad_span", "invalid per-slot span")
            entry["span"] = sp
        rows.append(entry)
    if not rows:
        raise ref218("bootchain.archive.csv_empty", f"no outcomes for {expected_stream!r}")
    return rows


def balance_by_quarter(
    rows: list[dict[str, Any]],
) -> tuple[dict[str, list[dict[str, Any]]], list[dict[str, str]], int, int]:
    """Keep first m outcomes per quarter in (date, outcome_id) order; record dropped rows."""
    by_q: dict[str, list[dict[str, Any]]] = {}
    for r in rows:
        by_q.setdefault(r["quarter"], []).append(r)
    if not by_q:
        return {}, [], 0, 0
    joint = len({r["stream_id"] for r in rows}) > 1
    for q in by_q:
        by_q[q].sort(key=lambda r: (r["date"], r["outcome_id"], r["stream_id"]))
    q_count = len(by_q)
    m = min(len(v) for v in by_q.values())
    kept: dict[str, list[dict[str, Any]]] = {}
    dropped: list[dict[str, str]] = []
    for q in sorted(by_q):
        items = by_q[q]
        kept[q] = items[:m]
        for d in items[m:]:
            dropped.append(
                {
                    "date": d["date"],
                    "outcome_id": d["outcome_id"],
                    "quarter": q,
                    "reason": "truncated_to_min_quarter_count",
                    **({"stream_id": d["stream_id"]} if joint else {}),
                }
            )
    return kept, dropped, q_count, m


def run_lane_drill(
    lane_name: str,
    rows: list[dict[str, Any]],
    constant_span: float | None = None,
) -> dict[str, Any]:
    """Compute exact balanced archive-drill outputs for one lane without spending live resolutions."""
    kept, dropped, q_count, m = balance_by_quarter(rows)
    scored = all("diff" in r for r in rows)
    if not scored and any("diff" in r for r in rows):
        raise ref218("bootchain.archive.bad_score", f"mixed scored and unscored outcomes in {lane_name!r}")
    reason = None
    if q_count < 2 or m < 2:
        reason = f"inadmissible archive: Q={q_count}, m={m} (requires Q >= 2 and m >= 2)"
    elif not scored and len({r["unit"] for r in rows}) > 1:
        reason = "different outcome units require comparable retrospective scores"
    if reason:
        return {
            "dropped_rows": dropped,
            "f_0_05": None,
            "f_stat": None,
            "lane": lane_name,
            "max_abs_d_over_sd": None,
            "n": sum(len(v) for v in kept.values()),
            "out_of_span_rate": None,
            "quarter_design": {"m": m, "q": q_count},
            "reason": reason,
            "rho_hat": None,
            "rho_upper": None,
            "sd_d": None,
            "status": "descriptive",
        }

    # Build retrospective score differences d_i = S(B_i, y) - S(F_i, y).
    # With only raw outcomes, compare persistence to the prior mean within each
    # stream for diagnosis. The first observation ties and enters history once.
    quarter_diffs: list[list[float]] = []
    all_diffs: list[float] = []
    all_spans: list[float] = []
    history: dict[str, tuple[float, float, int]] = {}
    for q in sorted(kept):
        q_list: list[float] = []
        for r in kept[q]:
            if scored:
                d_val = r["diff"]
            else:
                y = r["value"]
                sid = r["stream_id"]
                prev_val, total, count = history.get(sid, (y, 0.0, 0))
                mean_pred = total / count if count else y
                d_val = abs(y - prev_val) - abs(y - mean_pred)
                history[sid] = (y, total + y, count + 1)
            q_list.append(d_val)
            all_diffs.append(d_val)
            span = r.get("span", constant_span)
            if span is not None:
                all_spans.append(span)
        quarter_diffs.append(q_list)

    n = len(all_diffs)
    grand_mean = math.fsum(all_diffs) / n
    ss_total = math.fsum((d - grand_mean) ** 2 for d in all_diffs)
    sd_d = math.sqrt(ss_total / (n - 1)) if n > 1 else 0.0
    max_abs = max(abs(d) for d in all_diffs)
    out_of_span = compute_out_of_span_rate(all_diffs, all_spans) if len(all_spans) == n else None
    if not scored:
        reason = "diagnostic persistence versus trailing mean, retrospective scores absent"
    elif out_of_span is None:
        reason = "missing registered span for one or more retained outcomes"

    means = [math.fsum(qd) / m for qd in quarter_diffs]
    ss_between = m * math.fsum((mean - grand_mean) ** 2 for mean in means)
    ss_within = math.fsum((d - mean) ** 2 for qd, mean in zip(quarter_diffs, means) for d in qd)
    ms_between = ss_between / (q_count - 1)
    ms_within = ss_within / (q_count * (m - 1))
    if sd_d == 0.0 or ms_within == 0.0:
        return {
            "dropped_rows": dropped,
            "f_0_05": None,
            "f_stat": None,
            "lane": lane_name,
            "max_abs_d_over_sd": None,
            "n": n,
            "out_of_span_rate": out_of_span,
            "quarter_design": {"m": m, "q": q_count},
            "reason": reason or "inadmissible archive: zero within-quarter variance",
            "rho_hat": None,
            "rho_upper": None,
            "sd_d": sd_d,
            "status": "descriptive",
        }

    f_stat = ms_between / ms_within
    rho_hat = compute_rho_hat(f_stat, m)
    f_crit, rho_upper = compute_rho_upper(f_stat, q_count, m, alpha=0.05)

    return {
        "dropped_rows": dropped,
        "f_0_05": f_crit,
        "f_stat": f_stat,
        "lane": lane_name,
        "max_abs_d_over_sd": max_abs / sd_d,
        "n": n,
        "out_of_span_rate": out_of_span,
        "quarter_design": {"m": m, "q": q_count},
        "reason": reason,
        "rho_hat": rho_hat,
        "rho_upper": rho_upper,
        "sd_d": sd_d,
        "status": "descriptive" if reason else "admissible",
    }
