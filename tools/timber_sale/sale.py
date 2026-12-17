"""Single-sale Sim inputs. All money in cents, volume in thousandths."""

import csv
from dataclasses import dataclass, field
import re


BASIS = 10_000
MAX_PRICE = 10**14 - 1  # largest accepted USD input in cents


def rounded(n, d):
    """Nearest integer, ties to even, including negative proceeds."""
    q, r = divmod(n, d)
    return q + int(2 * r > d or (2 * r == d and q % 2))


def dollars(cents):
    sign = "-" if cents < 0 else ""
    whole, frac = divmod(abs(cents), 100)
    return f"{sign}${whole:,}.{frac:02}"


def number(value, places=2):
    if not re.fullmatch(r"[0-9]{1,12}(?:\.[0-9]{1," + str(places) + "})?", value):
        raise ValueError(f"expected unsigned decimal with up to {places} places, got {value!r}")
    whole, _, frac = value.partition(".")
    return int(whole + frac.ljust(places, "0"))


def label(value):
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9 ._/-]{0,63}", value):
        raise ValueError(f"invalid identifier {value!r}")
    return value


def rows(path, header, allow_empty=False):
    fields = header.split()
    with path.open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.reader(stream, strict=True)
        if next(reader, None) != fields:
            raise ValueError(f"{path.name} needs header {','.join(fields)}")
        seen = False
        for values in reader:
            if not values:
                continue
            location = f"{path.name} line {reader.line_num}"
            if len(values) != len(fields) or any(v.strip() != v for v in values):
                raise ValueError(f"{location} has missing or extra columns or surrounding spaces")
            seen = True
            yield location, dict(zip(fields, values))
        if not seen and not allow_empty:
            raise ValueError(f"{path.name} has no data rows")


@dataclass(frozen=True)
class Rate:
    price: int
    logging: int
    haul: int


@dataclass
class Bid:
    form: str
    lump: int | None
    fixed: int
    commission: int
    rates: dict[str, Rate] = field(default_factory=dict)

    def fee(self, gross):
        return rounded(gross * self.commission, BASIS)


@dataclass
class Case:
    weight: int
    signal: str
    quantities: dict[str, int] = field(default_factory=dict)


def same_sale(row, sale, where):
    if row["sale"] != sale:
        raise ValueError(f"{where} belongs to another sale, expected {sale!r}")


def product_key(row, units, where):
    product = label(row["product"])
    if units.get(product) != row["unit"]:
        raise ValueError(f"{where} unknown product or wrong unit for {product!r}")
    return product


def load(directory):
    sale, cases, units, bids = None, {}, {}, {}
    for where, row in rows(directory / "volumes.csv", "sale case probability_pct signal product unit quantity"):
        if sale is None:
            sale = label(row["sale"])
        same_sale(row, sale, where)
        name = label(row["case"])
        product, unit = label(row["product"]), label(row["unit"])
        weight, signal = number(row["probability_pct"]), label(row["signal"])
        case = cases.setdefault(name, Case(weight, signal))
        if not weight or (weight, signal) != (case.weight, case.signal):
            raise ValueError(f"{where} inconsistent signal or invalid probability for {name}")
        if units.setdefault(product, unit) != unit or product in case.quantities:
            raise ValueError(f"{where} duplicate product or inconsistent unit for {product}")
        case.quantities[product] = number(row["quantity"], 3)
    if sum(c.weight for c in cases.values()) != BASIS:
        raise ValueError("case probabilities must sum to 100% counting each case once")
    for name, case in cases.items():
        if case.quantities.keys() != units.keys():
            raise ValueError(f"missing product in {name}, supply an explicit zero for no volume")

    for where, row in rows(directory / "bids.csv", "sale bid form lump_usd fixed_cost_usd commission_pct"):
        same_sale(row, sale, where)
        key, form = label(row["bid"]), row["form"]
        if key in bids or form not in ("lump", "pay_as_cut", "delivered"):
            raise ValueError(f"{where} duplicate bid or unknown form")
        if (form == "lump") != bool(row["lump_usd"]):
            raise ValueError(f"{where} only lump bids must have a lump price")
        lump = number(row["lump_usd"]) if form == "lump" else None
        commission = number(row["commission_pct"])
        if commission >= BASIS:
            raise ValueError(f"{where} commission must be less than 100%")
        bids[key] = Bid(form, lump, number(row["fixed_cost_usd"]), commission)

    header = "sale bid product unit price_usd logging_usd haul_usd"
    for where, row in rows(directory / "rates.csv", header, allow_empty=True):
        same_sale(row, sale, where)
        bid = bids.get(row["bid"])
        product = product_key(row, units, where)
        if bid is None or bid.form == "lump" or product in bid.rates:
            raise ValueError(f"{where} unknown bid, lump bid or duplicate rate")
        rate = Rate(*(number(row[f + "_usd"]) for f in ("price", "logging", "haul")))
        if bid.form == "pay_as_cut" and (rate.logging or rate.haul):
            raise ValueError(f"{where} buyer bears logging and haul on pay_as_cut")
        bid.rates[product] = rate
    for key, bid in bids.items():
        if bid.form != "lump" and bid.rates.keys() != units.keys():
            raise ValueError(f"missing rate for {key} on {sorted(units.keys() - bid.rates.keys())}")
    return sale, dict(sorted(units.items())), dict(sorted(cases.items())), dict(sorted(bids.items()))
