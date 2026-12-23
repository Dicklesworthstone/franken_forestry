"""Exact 0-cent parity check between Python `tools/timber_sale` and Rust `fforest-market`.

Runs standalone on the frozen `Pine40` + half-to-even vectors, and when the compiled Rust
`timber_sale_parity` example binary is present (via `FFOREST_TIMBER_PARITY_BIN` or
`target/debug/examples/timber_sale_parity`), executes BOTH engines live over 50+ shared
lump-sum, pay-as-cut, delivered, scale-ticket, and fractional half-to-even cases and asserts
exact 0-cent agreement on every single line and total.
"""

from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools" / "timber_sale"))

import compare  # noqa: E402
import sale  # noqa: E402
import settlement  # noqa: E402


def find_rust_parity_bin() -> Path | None:
    env_bin = os.environ.get("FFOREST_TIMBER_PARITY_BIN")
    if env_bin:
        p = Path(env_bin)
        return p if p.is_file() and os.access(p, os.X_OK) else None
    candidate = ROOT / "target" / "debug" / "examples" / "timber_sale_parity"
    if candidate.is_file() and os.access(candidate, os.X_OK):
        return candidate
    return None


def build_shared_parity_cases():
    """Return `(payload_for_rust, python_expected_results)` covering Pine40 + 40+ edge cases."""
    ex = ROOT / "tools" / "timber_sale" / "example"
    _, units, cases, bids = sale.load(ex)
    payload_cases = []
    py_expected = []

    # 1. All Pine40 bids x volume cases (Oak lump, Creek pay_as_cut, Ridge delivered).
    for bid_name, bid in sorted(bids.items()):
        for case_name, case in sorted(cases.items()):
            settled = compare.settle(bid, case)
            lines_in = []
            lines_exp = []
            for prod, rate in sorted(bid.rates.items()):
                qty = case.quantities[prod]
                lines_in.append({
                    "haul_cents": rate.haul,
                    "logging_cents": rate.logging,
                    "price_cents": rate.price,
                    "qty_thousandths": qty,
                })
                lines_exp.append(settled["lines"][prod])
            payload_cases.append({
                "commission_bp": bid.commission,
                "fixed_cents": bid.fixed,
                "form": bid.form,
                "lines": lines_in,
                "lump_cents": bid.lump,
            })
            py_expected.append({
                "commission_cents": settled["commission_cents"],
                "gross_cents": settled["gross_cents"],
                "haul_cents": settled["haul_cents"],
                "lines": lines_exp,
                "logging_cents": settled["logging_cents"],
                "net_cents": settled["net_cents"],
                "upfront_cents": settled["upfront_cents"],
            })

    # 2. All Pine40 Ridge scale tickets (S-101..S-105).
    aud = settlement.audit(ex, "Ridge", ex / "statement.csv")
    ridge = bids["Ridge"]
    for row in aud["lines"]:
        acc = row["accepted"]
        if acc is None:
            continue
        qty = acc["quantity_thousandths"]
        price = acc["price_cents"]
        payload_cases.append({
            "commission_bp": 0,
            "fixed_cents": 0,
            "form": "delivered",
            "lines": [{"haul_cents": 0, "logging_cents": 0, "price_cents": price, "qty_thousandths": qty}],
            "lump_cents": None,
        })
        py_expected.append({
            "commission_cents": 0,
            "gross_cents": acc["gross_cents"],
            "haul_cents": 0,
            "lines": [{"gross_cents": acc["gross_cents"], "haul_cents": 0, "logging_cents": 0}],
            "logging_cents": 0,
            "net_cents": acc["gross_cents"],
            "upfront_cents": 0,
        })

    # 3. Fractional half-to-even tie-breaking & deterministic stress grid (40 cases).
    stress_specs = [
        ("delivered", 500, 1, 0, 0, 25),
        ("delivered", 500, 3, 0, 0, 25),
        ("delivered", 500, 5, 0, 0, 25),
        ("delivered", 500, 7, 0, 0, 25),
        ("delivered", 12_345, 3_733, 1_125, 777, 375),
        ("delivered", 25_125, 5_904, 1_301, 903, 215),
        ("pay_as_cut", 17_505, 4_110, 0, 0, 333),
        ("pay_as_cut", 1, 500, 0, 0, 500),
        ("pay_as_cut", 3, 500, 0, 0, 500),
    ]
    # Add 32 deterministic fractional-ton combinations across odd/even thousandths.
    for i in range(1, 33):
        qty = i * 375 + (i % 7)
        price = 1_100 + i * 137
        logging = 950 + (i % 5) * 73
        haul = 625 + (i % 3) * 111
        comm = (i * 25) % 950
        form = "delivered" if i % 2 == 0 else "pay_as_cut"
        if form == "pay_as_cut":
            logging, haul = 0, 0
        stress_specs.append((form, qty, price, logging, haul, comm))

    for form, qty, price, logging, haul, comm in stress_specs:
        bid = sale.Bid(form=form, lump=None, fixed=12_345, commission=comm,
                       rates={"P": sale.Rate(price=price, logging=logging, haul=haul)})
        case = sale.Case(weight=10_000, signal="S", quantities={"P": qty})
        settled = compare.settle(bid, case)
        payload_cases.append({
            "commission_bp": comm,
            "fixed_cents": 12_345,
            "form": form,
            "lines": [{"haul_cents": haul, "logging_cents": logging, "price_cents": price, "qty_thousandths": qty}],
            "lump_cents": None,
        })
        py_expected.append({
            "commission_cents": settled["commission_cents"],
            "gross_cents": settled["gross_cents"],
            "haul_cents": settled["haul_cents"],
            "lines": [settled["lines"]["P"]],
            "logging_cents": settled["logging_cents"],
            "net_cents": settled["net_cents"],
            "upfront_cents": settled["upfront_cents"],
        })

    return {"cases": payload_cases}, py_expected


class TimberSaleRustParityTest(unittest.TestCase):
    def test_python_half_to_even_and_pine40_vectors(self):
        # Verify Python half-to-even ties match the exact Rust contract vectors.
        for qty, price, want in [
            (500, 1, 0), (500, 3, 2), (500, 5, 2), (500, 7, 4),
            (12_345, 3_733, 46_084), (25_125, 5_904, 148_338), (17_505, 4_110, 71_946),
            (1, 500, 0), (3, 500, 2),
        ]:
            self.assertEqual(sale.extension(qty, price), want)
        for gross, bp, want in [
            (200, 25, 0), (600, 25, 2), (1_000, 25, 2), (1_400, 25, 4), (123_456, 375, 4_630),
        ]:
            self.assertEqual(sale.rounded(gross * bp, sale.BASIS), want)

    def test_live_rust_fforest_market_exact_cent_parity(self):
        rust_bin = find_rust_parity_bin()
        if rust_bin is None:
            if os.environ.get("FFOREST_REQUIRE_RUST_PARITY") == "1":
                self.fail("FFOREST_REQUIRE_RUST_PARITY=1 set, but timber_sale_parity binary is missing")
            self.skipTest("compiled Rust timber_sale_parity binary not present (set FFOREST_TIMBER_PARITY_BIN)")
        payload, py_expected = build_shared_parity_cases()
        canonical_in = json.dumps(payload, sort_keys=True, separators=(",", ":"))
        proc = subprocess.run(
            [str(rust_bin)],
            input=canonical_in,
            text=True,
            capture_output=True,
            timeout=60,
            check=False,
        )
        if proc.returncode != 0:
            self.fail(
                f"timber_sale_parity exited {proc.returncode}:\nstdout={proc.stdout}\nstderr={proc.stderr}"
            )
        got = json.loads(proc.stdout)["results"]
        self.assertEqual(len(got), len(py_expected))
        for idx, (rust_row, py_row) in enumerate(zip(got, py_expected)):
            self.assertEqual(rust_row, py_row, f"parity mismatch at case {idx}")


if __name__ == "__main__":
    unittest.main()
