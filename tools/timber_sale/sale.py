"""Single-sale Sim inputs. All money in cents, volume in thousandths."""

from __future__ import annotations

import csv
from dataclasses import dataclass, field
from datetime import date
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


def amount(row, column, where, places=2):
    try:
        return number(row[column], places)
    except ValueError as error:
        raise ValueError(f"{where} column {column} {error}") from error


def iso_day(value):
    """A calendar day as 2026-10-01, or as the 10/1/2026 that Excel writes in its place."""
    iso, slashed = value, re.fullmatch(r"([0-9]{1,2})/([0-9]{1,2})/([0-9]{4}|[0-4][0-9])", value)
    if slashed:
        month, day, year = slashed.groups()
        iso = f"{'20' if len(year) == 2 else ''}{year}-{month:0>2}-{day:0>2}"
    try:
        day = date.fromisoformat(iso)
    except ValueError:
        day = None
    if day is None or day.isoformat() != iso:
        raise ValueError(f"expected a date as YYYY-MM-DD or month/day/year, got {value!r}")
    return day


def label(value):
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9 ._/-]{0,63}", value):
        raise ValueError(f"invalid identifier {value!r}")
    return value


def rows(path, header, allow_empty=False):
    fields = header.split()
    with path.open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.reader(stream, strict=True)
        top, width = next(reader, []), len(fields)
        if top[:width] != fields or any(v.strip() for v in top[width:]):
            raise ValueError(f"{path.name} needs header {','.join(fields)}")
        seen = False
        for values in reader:
            if not any(v.strip() for v in values):
                continue
            # A spreadsheet's blank columns run past the header too. A stray comma on one row may be a shifted value.
            if len(values) <= len(top) and not any(v.strip() for v in values[width:]):
                values = values[:width]
            location = f"{path.name} line {reader.line_num}"
            if len(values) != width:
                raise ValueError(f"{location} has {len(values)} columns, expected {width}")
            for name, value in zip(fields, values):
                if value.strip() != value:
                    raise ValueError(f"{location} column {name} has a space before or after {value.strip()!r}")
            seen = True
            yield location, dict(zip(fields, values))
        if not seen and not allow_empty:
            raise ValueError(f"{path.name} has no data rows")


@dataclass(frozen=True)
class Rate:
    price: int
    logging: int
    haul: int

    def amounts(self, quantity):
        return dict(gross_cents=extension(quantity, self.price),
                    logging_cents=extension(quantity, self.logging),
                    haul_cents=extension(quantity, self.haul))


def extension(quantity, price):
    return rounded(quantity * price, 1000)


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


def stumpage_terms(directory, sale, tracts):
    """Agreed units, prices and one minimum across all products of a tract."""
    terms = {}
    for where, row in rows(directory / "stumpage.csv", "sale tract product unit rate_usd minimum_usd"):
        same_sale(row, sale, where)
        name = row["tract"]
        if name not in tracts:
            raise ValueError(f"{where} unknown tract or fixed purchase")
        grade = label(row["product"])
        minimum = amount(row, "minimum_usd", where)
        entry = terms.setdefault(name, dict(minimum_cents=minimum, rates_cents={}, units={}))
        if entry["minimum_cents"] != minimum or grade in entry["rates_cents"]:
            raise ValueError(f"{where} repeated product or inconsistent tract minimum")
        entry["rates_cents"][grade] = amount(row, "rate_usd", where)
        entry["units"][grade] = label(row["unit"])
    return terms


def load(directory):
    sale, cases, units = None, {}, {}
    for where, row in rows(directory / "volumes.csv", "sale case probability_pct signal product unit quantity"):
        if sale is None:
            sale = label(row["sale"])
        same_sale(row, sale, where)
        name = label(row["case"])
        product, unit = label(row["product"]), label(row["unit"])
        weight, signal = amount(row, "probability_pct", where), label(row["signal"])
        case = cases.setdefault(name, Case(weight, signal))
        if not weight or (weight, signal) != (case.weight, case.signal):
            raise ValueError(f"{where} inconsistent signal or invalid probability for {name}")
        if units.setdefault(product, unit) != unit or product in case.quantities:
            raise ValueError(f"{where} duplicate product or inconsistent unit for {product}")
        case.quantities[product] = amount(row, "quantity", where, 3)
    if sum(c.weight for c in cases.values()) != BASIS:
        raise ValueError("case probabilities must sum to 100% counting each case once")
    for name, case in cases.items():
        if case.quantities.keys() != units.keys():
            raise ValueError(f"missing product in {name}, supply an explicit zero for no volume")

    _, _, bids = load_terms(directory, sale, units)
    return sale, dict(sorted(units.items())), dict(sorted(cases.items())), bids


def load_terms(directory, sale=None, units=None):
    """Post-sale checks need the agreed terms, independently of the original forecasts."""
    bids = {}
    infer_products = units is None
    if infer_products:
        units = {}
    for where, row in rows(directory / "bids.csv", "sale bid form lump_usd fixed_cost_usd commission_pct"):
        if sale is None:
            sale = label(row["sale"])
        same_sale(row, sale, where)
        key, form = label(row["bid"]), row["form"]
        if key in bids or form not in ("lump", "pay_as_cut", "delivered"):
            raise ValueError(f"{where} duplicate bid or unknown form")
        if (form == "lump") != bool(row["lump_usd"]):
            raise ValueError(f"{where} only lump bids must have a lump price")
        lump = amount(row, "lump_usd", where) if form == "lump" else None
        commission = amount(row, "commission_pct", where)
        if commission >= BASIS:
            raise ValueError(f"{where} commission must be less than 100%")
        bids[key] = Bid(form, lump, amount(row, "fixed_cost_usd", where), commission)

    header = "sale bid product unit price_usd logging_usd haul_usd"
    for where, row in rows(directory / "rates.csv", header, allow_empty=True):
        same_sale(row, sale, where)
        bid = bids.get(row["bid"])
        if infer_products:
            units.setdefault(label(row["product"]), label(row["unit"]))
        product = product_key(row, units, where)
        if bid is None or bid.form == "lump" or product in bid.rates:
            raise ValueError(f"{where} unknown bid, lump bid or duplicate rate")
        rate = Rate(*(amount(row, f + "_usd", where) for f in ("price", "logging", "haul")))
        if bid.form == "pay_as_cut" and (rate.logging or rate.haul):
            raise ValueError(f"{where} buyer bears logging and haul on pay_as_cut")
        bid.rates[product] = rate
    for key, bid in bids.items():
        if bid.form != "lump" and (not bid.rates or bid.rates.keys() != units.keys()):
            raise ValueError(f"missing rate for {key} on {sorted(units.keys() - bid.rates.keys())}")
    return sale, units, dict(sorted(bids.items()))
