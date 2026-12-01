"""Independent stdlib Fraction oracle for §15.1 recurring cash identities.

The Rust kernel compounds to harvest and subtracts capitalized annual carry.
This oracle discounts every cash leg, including each individual annual carry
payment, then divides cycle PV by the geometric-series denominator.
No Rust output is read. Run this file to reproduce lev_known_answers.tsv.
"""
from fractions import Fraction
from pathlib import Path

def wide_integer(value):
    sign, value = int(value < 0), abs(value)
    limbs = []
    while value:
        limbs.append(value & 0xFFFFFFFF)
        value >>= 32
    return bytes([sign]) + len(limbs).to_bytes(2, "little") + b"".join(
        limb.to_bytes(4, "little") for limb in limbs
    )

def lev(years, thinned, carry):
    beta = Fraction(20, 21)
    terminal = 2150 + 125 * (years - 28) - 6 * (years - 28) ** 2
    flows = [(0, -300), (years, terminal)]
    if thinned:
        flows.append((15, 160))
    flows.extend((year, -carry) for year in range(1, years + 1))
    cycle_pv = sum(cash * beta**year for year, cash in flows)
    return cycle_pv / (1 - beta**years)

rows = ["# T\tthin\tannual_carry\texact_major_units_hex\trounded_cents"]
for years in range(16, 41):
    for thinned in (False, True):
        for carry in (0, 35):
            value = lev(years, thinned, carry)
            encoded = wide_integer(value.numerator) + wide_integer(value.denominator)
            rows.append(f"{years}\t{int(thinned)}\t{carry}\t{encoded.hex()}\t{round(value * 100)}")
Path(__file__).with_name("lev_known_answers.tsv").write_text("\n".join(rows) + "\n")

