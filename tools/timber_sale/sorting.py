"""Optional product-by-product destinations for a standing timber purchase."""

from dataclasses import replace
from itertools import product
from math import prod

from compare import settle
from finance import day, installments
from sale import BASIS, Bid, Rate, amount, label, product_key, rows, same_sale


class ProductMarket:
    """Retain the original delivered contracts and add specialty-only offers."""

    def __init__(self, directory, book):
        self.terms = {name: t.contracts.copy() for name, t in book.tracts.items()}
        path = directory / "specialty.csv"
        if path.exists():
            self.read_specialties(path, book)
        self.choices = {
            name: {grade: sorted(mill for mill, (bid, _) in self.terms[name].items() if grade in bid.rates)
                   for grade in tract.products}
            for name, tract in book.tracts.items()
        }
        self.assignments = prod(1 + prod(len(mills) for mills in options.values())
                                for options in self.choices.values())

    def read_specialties(self, path, book):
        original = {mill for mill, _ in book.limits}
        header = ("sale tract bid product unit capacity price_usd logging_usd haul_usd "
                  "fixed_cost_usd commission_pct payment_day")
        for where, row in rows(path, header, allow_empty=True):
            same_sale(row, book.name, where)
            name, mill = row["tract"], label(row["bid"])
            if name not in self.terms or mill in original:
                raise ValueError(f"{where} expected a known tract and a separate specialty mill")
            grade = product_key(row, book.tracts[name].products, where)
            key = mill, grade
            capacity = amount(row, "capacity", where, 3)
            if (book.units.setdefault(key, row["unit"]) != row["unit"]
                    or book.limits.setdefault(key, capacity) != capacity):
                raise ValueError(f"{where} inconsistent shared mill capacity or unit")
            fee = amount(row, "fixed_cost_usd", where)
            commission = amount(row, "commission_pct", where)
            schedule = {day(row, "payment_day", where): BASIS}
            bid, dates = self.terms[name].setdefault(mill, (Bid("delivered", None, fee, commission), schedule))
            if commission >= BASIS or (bid.fixed, bid.commission, dates) != (fee, commission, schedule):
                raise ValueError(f"{where} expected matching setup, commission below 100% and payment day")
            if grade in bid.rates:
                raise ValueError(f"{where} repeated specialty offer")
            bid.rates[grade] = Rate(*(amount(row, k + "_usd", where) for k in ("price", "logging", "haul")))
            if len(bid.rates) == len(book.tracts[name].products):
                raise ValueError(f"{where} place whole-tract offers in the tract bid and rate sheets")

    def routes(self, bought):
        pairs = [(name, grade) for name in bought for grade in self.choices[name]]
        for mills in product(*(self.choices[name][grade] for name, grade in pairs)):
            outlets = {name: {} for name in bought}
            for (name, grade), mill in zip(pairs, mills):
                outlets[name][grade] = mill
            yield outlets

    def flows(self, name, assignment, case):
        # Combine grades on the same contract before commission and installment
        # rounding. A reserved outlet incurs its setup even in a zero-volume case.
        grades = {}
        for grade, mill in assignment.items():
            grades.setdefault(mill, []).append(grade)
        for mill, products in sorted(grades.items()):
            bid, dates = self.terms[name][mill]
            selected = replace(bid, rates={g: bid.rates[g] for g in products})
            flow = settle(selected, case)
            receipts = installments(flow["gross_cents"] - flow["commission_cents"], dates)
            yield mill, flow, receipts
