"""Route a single landing's whole truckloads to explicitly participating mills."""

from __future__ import annotations

from collections import Counter, defaultdict
import csv
from dataclasses import dataclass
import heapq
from itertools import combinations
import re
import sys

from sale import amount, dollars, label, load_terms, product_key, rows, same_sale


@dataclass(frozen=True)
class Load:
    product: str
    quantity: int
    current: str
    locked: bool
    excluded: frozenset[str] = frozenset()


@dataclass
class Intake:
    slots: int
    limits: dict[str, int]


def slots(row, key, where):
    if not re.fullmatch("[0-9]{1,9}", row[key]):
        raise ValueError(f"{where} needs whole nonnegative {key}")
    return int(row[key])


def read_dispatch(directory, terms=None):
    sale, units, bids = terms if terms is not None else load_terms(directory)
    mills, loads = {}, {}
    header = "sale bid slots product unit product_slots"
    for where, row in rows(directory / "intake.csv", header):
        same_sale(row, sale, where)
        name = row["bid"]
        if name not in bids or bids[name].form != "delivered":
            raise ValueError(f"{where} needs a delivered bid")
        product = product_key(row, units, where)
        cap = slots(row, "slots", where)
        mill = mills.setdefault(name, Intake(cap, {}))
        if cap != mill.slots or product in mill.limits:
            raise ValueError(f"{where} conflicting intake or duplicate product")
        mill.limits[product] = slots(row, "product_slots", where)
    for name, mill in mills.items():
        if mill.limits.keys() != units.keys():
            raise ValueError(f"incomplete product limits for {name}, use zero for excluded grades")
    if sum(bids[k].fixed > 0 for k in mills) > 8:
        raise ValueError("at most eight mills with fixed charges for exact subset search")

    header = "sale load product unit quantity current_bid locked"
    for where, row in rows(directory / "loads.csv", header):
        same_sale(row, sale, where)
        key = label(row["load"])
        product = product_key(row, units, where)
        current = row["current_bid"]
        if current and current not in mills:
            raise ValueError(f"{where} current bid absent from intake.csv")
        if row["locked"] not in ("0", "1") or (row["locked"] == "1" and not current):
            raise ValueError(f"{where} use locked=0 or locked=1 with a current destination")
        quantity = amount(row, "quantity", where, 3)
        if key in loads or not quantity:
            raise ValueError(f"{where} duplicate load or zero quantity")
        loads[key] = Load(product, quantity, current, row["locked"] == "1")
    if len({bool(v.current) for v in loads.values()}) != 1:
        raise ValueError("give a current destination for every load or leave all blank")
    return (sale, units, {k: bids[k] for k in sorted(mills)},
            dict(sorted(mills.items())), dict(sorted(loads.items())))


def ticket(bid, load):
    rate = bid.rates[load.product]
    line = rate.amounts(load.quantity)
    fee = bid.fee(line["gross_cents"])
    net = line["gross_cents"] - fee - line["logging_cents"] - line["haul_cents"]
    return dict(**line, price_cents=rate.price, commission_cents=fee, before_fixed_cents=net)


@dataclass
class Edge:
    to: int
    reverse: int
    capacity: int
    cost: int


class Network:
    """Integer min-cost maximum flow by shortest residual paths."""

    def __init__(self):
        self.edges = []

    def node(self):
        self.edges.append([])
        return len(self.edges) - 1

    def connect(self, start, end, capacity, cost=0):
        forward = Edge(end, len(self.edges[end]), capacity, cost)
        reverse = Edge(start, len(self.edges[start]), 0, -cost)
        self.edges[start].append(forward)
        self.edges[end].append(reverse)
        return reverse  # remaining reverse capacity is the quantity actually routed

    def send(self, source, sink):
        # Forward costs start nonnegative. Potentials preserve that property
        # for reachable residual edges, including reassignments of earlier loads.
        potential = [0] * len(self.edges)
        while True:
            dist = [None] * len(self.edges)
            prev = [None] * len(self.edges)
            dist[source] = 0
            queue = [(0, source)]
            while queue:
                distance, node = heapq.heappop(queue)
                if distance != dist[node]:
                    continue
                for edge in self.edges[node]:
                    if not edge.capacity:
                        continue
                    candidate = distance + edge.cost + potential[node] - potential[edge.to]
                    if dist[edge.to] is None or candidate < dist[edge.to]:
                        dist[edge.to] = candidate
                        prev[edge.to] = (node, edge)
                        heapq.heappush(queue, (candidate, edge.to))
            if dist[sink] is None:
                return
            for node, distance in enumerate(dist):
                if distance is not None:
                    potential[node] += distance
            path = []
            node = sink
            while node != source:
                node, edge = prev[node]
                path.append(edge)
            count = min(e.capacity for e in path)
            for edge in path:
                edge.capacity -= count
                self.edges[edge.to][edge.reverse].capacity += count


class Market:
    def __init__(self, sale, units, bids, mills, loads):
        self.sale, self.units = sale, units
        self.bids, self.mills, self.loads = bids, mills, loads
        self.groups = defaultdict(list)
        for key, load in loads.items():
            self.groups[load].append(key)
        self.prices = {(load, name): ticket(bid, load) for load in self.groups
                       for name, bid in bids.items() if mills[name].limits[load.product]
                       and name not in load.excluded
                       and (not load.locked or name == load.current)}
        self.cache = {}

    def allocate(self, caps):
        """With the available mills fixed, route loads through grade then shared slots."""
        key = tuple(sorted((k, n) for k, n in caps.items() if n))
        if key in self.cache:
            return self.cache[key]
        graph = Network()
        source, sink = graph.node(), graph.node()
        lanes = {}
        for name, slots_available in key:
            mill = graph.node()
            graph.connect(mill, sink, slots_available)
            for product, count in sorted(self.mills[name].limits.items()):
                if count:
                    lane = graph.node()
                    lanes[name, product] = lane
                    graph.connect(lane, mill, count)
        flows = {}
        for load, ids in self.groups.items():
            group = graph.node()
            graph.connect(source, group, len(ids))
            options = {k: self.prices[load, k]["before_fixed_cents"]
                       for k, _ in key if (load, k) in self.prices}
            top = max(options.values(), default=0)
            flows[load] = {}
            for name, net in options.items():
                # One penny of owner value outranks every possible tie-breaking move.
                cost = (top - net) * (len(self.loads) + 1) + int(bool(load.current) and name != load.current)
                flows[load][name] = graph.connect(group, lanes[name, load.product], len(ids), cost)
        graph.send(source, sink)
        assignment = {}
        for load, options in flows.items():
            ids = iter(self.groups[load])
            for name, reverse in options.items():
                for _ in range(reverse.capacity):
                    assignment[next(ids)] = name
        self.cache[key] = assignment
        return assignment

    def score(self, assignment):
        net = sum(self.prices[self.loads[k], name]["before_fixed_cents"] for k, name in assignment.items())
        net -= sum(self.bids[k].fixed for k in set(assignment.values()))
        moves = sum(1 for k, name in assignment.items() if self.loads[k].current not in ("", name))
        return net, -moves

    def optimize(self, caps):
        # A complete optimum uses some subset of the fee-bearing mills. In the
        # solve for that subset the variable optimum pays at most those fees.
        full = self.allocate(caps)
        if len(full) != len(self.loads):
            return self.shortfall(full)
        best, score = full, self.score(full)
        paid = [k for k, n in caps.items() if n and self.bids[k].fixed]
        for size in range(1, len(paid) + 1):
            for excluded in combinations(paid, size):
                allowed = {k: n for k, n in caps.items() if k not in excluded}
                if sum(allowed.values()) < len(self.loads):
                    continue
                trial = self.allocate(allowed)
                if len(trial) == len(self.loads):
                    value = self.score(trial)
                    if value > score:
                        best, score = trial, value
        return self.plan(best)

    def shortfall(self, assignment):
        # A witness to the maximum count, never a valued partial dispatch.
        missing = sorted(self.loads.keys() - assignment.keys())
        return dict(feasible=False, max_loads=len(assignment), unplaced_example=missing, net_cents=None)

    def current(self):
        prior = {k: v.current for k, v in self.loads.items() if v.current}
        if not prior:
            return None
        counts = Counter(prior.values())
        by_product = Counter((name, self.loads[k].product) for k, name in prior.items())
        errors = []
        for name, mill in self.mills.items():
            if counts[name] > mill.slots:
                errors.append(f"{name} over shared limit by {counts[name] - mill.slots}")
            for product, limit in sorted(mill.limits.items()):
                if by_product[name, product] > limit:
                    errors.append(f"{name} over {product} limit by {by_product[name, product] - limit}")
        if errors:
            return dict(feasible=False, violations=errors, net_cents=None)
        return self.plan(prior)

    def plan(self, assignment):
        lines = []
        by_mill = {}
        for load_id, load in self.loads.items():
            name = assignment[load_id]
            price = self.prices[load, name]
            fixed = self.bids[name].fixed if name not in by_mill else 0
            mill = by_mill.setdefault(name, Counter())
            mill["loads"] += 1
            mill["fixed_cents"] += fixed
            mill["net_cents"] += price["before_fixed_cents"] - fixed
            for key in ("gross_cents", "commission_cents", "logging_cents", "haul_cents"):
                mill[key] += price[key]
            lines.append(dict(load=load_id, product=load.product, unit=self.units[load.product],
                              quantity_thousandths=load.quantity, current_bid=load.current, locked=int(load.locked),
                              bid=name, **price, fixed_on_first_load_cents=fixed))
        totals = {key: sum(line[key] for line in lines)
                  for key in ("gross_cents", "commission_cents", "logging_cents", "haul_cents")}
        fixed = sum(self.bids[k].fixed for k in by_mill)
        upfront = fixed + totals["logging_cents"] + totals["haul_cents"]
        net = totals["gross_cents"] - totals["commission_cents"] - upfront
        moves = [line["load"] for line in lines if line["current_bid"] not in ("", line["bid"])]
        return dict(feasible=True, **totals, fixed_cents=fixed, upfront_cents=upfront, net_cents=net,
                    by_mill=by_mill, changed_loads=moves, lines=lines)

    def report(self):
        caps = {name: mill.slots for name, mill in self.mills.items()}
        prior = self.current()
        optimum = self.optimize(caps)
        improvement = None
        if prior and prior["feasible"]:
            improvement = optimum["net_cents"] - prior["net_cents"]

        def scenario(name, count):
            result = self.optimize({**caps, name: count})
            change = None
            if optimum["feasible"] and result["feasible"]:
                change = result["net_cents"] - optimum["net_cents"]
            return dict(**result, change_cents=change)

        limits = {k: dict(slots=m.slots, product_slots=m.limits) for k, m in self.mills.items()}
        return dict(sale=self.sale, loads=len(self.loads), intake=limits,
                    committed={k: v.current for k, v in self.loads.items() if v.locked},
                    current=prior, optimal=optimum, improvement_cents=improvement,
                    closed={k: scenario(k, 0) for k in caps},
                    extra_slot={k: scenario(k, n + 1) for k, n in caps.items()})


def decimal_text(n, places):
    unit = 10 ** places
    whole, frac = divmod(abs(n), unit)
    return f"{'-' if n < 0 else ''}{whole}.{frac:0{places}}"


def export_dispatch(report, scenario, mill):
    if mill is not None and mill not in report["intake"]:
        raise ValueError("unknown intake bid for dispatch scenario")
    plan = report[scenario] if mill is None else report[scenario][mill]
    if not plan["feasible"]:
        print("No complete dispatch. Run without --dispatch-csv for shortages.", file=sys.stderr)
        return 1
    context = dict(sale=report["sale"], scenario=scenario, scenario_bid=mill)
    identity = ("load", "product", "unit", "current_bid", "locked", "bid")
    if "credit_as_of" in report:
        context.update(credit_as_of=report["credit_as_of"], buyer="")
    if "reconciliation" in report:
        context["credit_basis"] = "invoices_plus_ticket_reserve"
    money = ("price", "gross", "logging", "haul", "commission", "before_fixed", "fixed_on_first_load")
    fields = [*context, *identity, "quantity", *(k + "_usd" for k in money), "net_usd"]
    writer = csv.DictWriter(sys.stdout, fieldnames=fields, lineterminator="\n")
    writer.writeheader()
    for line in plan["lines"]:
        row = {k: line[k] for k in identity}
        if "credit_as_of" in report:
            row["buyer"] = report["buyer_by_bid"][line["bid"]]
        row["quantity"] = decimal_text(line["quantity_thousandths"], 3)
        for k in money:
            row[k + "_usd"] = decimal_text(line[k + "_cents"], 2)
        row["net_usd"] = decimal_text(line["before_fixed_cents"] - line["fixed_on_first_load_cents"], 2)
        writer.writerow({**context, **row})
    return 0


def display_plan(report):
    count = report["loads"]
    prior, optimum = report["current"], report["optimal"]
    print(f"Sim mill dispatch  |  {report['sale']}  |  {count} whole loads"
          f"  |  {len(report['committed'])} committed")
    if prior is None:
        print("No current plan supplied.")
    elif prior["feasible"]:
        print(f"Current net {dollars(prior['net_cents'])}  |  "
              f"improvement {dollars(report['improvement_cents'])}  |  "
              f"{len(optimum['changed_loads'])} changes")
    else:
        print("Current plan infeasible  |  " + "  |  ".join(prior["violations"]))

    if optimum["feasible"]:
        print(f"Best net {dollars(optimum['net_cents'])}  |  gross {dollars(optimum['gross_cents'])}"
              f"  |  commission {dollars(optimum['commission_cents'])}")
        print(f"Upfront {dollars(optimum['upfront_cents'])}  |  logging {dollars(optimum['logging_cents'])}"
              f"  |  haul {dollars(optimum['haul_cents'])}  |  fixed {dollars(optimum['fixed_cents'])}")
        print("\nMill totals  |  assigned / available loads")
        for name, mill in sorted(optimum["by_mill"].items()):
            print(f"  {name}  {mill['loads']}/{report['intake'][name]['slots']}"
                  f"  |  gross {dollars(mill['gross_cents'])}  |  net {dollars(mill['net_cents'])}")
        print("\nDestinations  |  contribution before mill setup fees")
        for line in optimum["lines"]:
            before = line["current_bid"]
            move = f"{before} -> " if before and before != line["bid"] else ""
            if line["locked"]:
                move = "locked to "
            q = decimal_text(line["quantity_thousandths"], 3)
            print(f"  {line['load']}  {line['product']}  {q} {line['unit']}"
                  f"  {move}{line['bid']}  {dollars(line['before_fixed_cents'])}")
    elif "max_loads" in optimum:
        print(f"At most {optimum['max_loads']} of {count} loads fit. Example unplaced loads  "
              + ", ".join(optimum["unplaced_example"]))
    else:
        print("No full dispatch fits current buyer credit.")


def display_dispatch(report):
    display_plan(report)
    count = report["loads"]

    def effect(plan):
        if not plan["feasible"]:
            return f"{count - plan['max_loads']} unplaced"
        if plan["change_cents"] is None:
            return f"full net {dollars(plan['net_cents'])}"
        return dollars(plan["change_cents"])

    print("\nNet change from the optimized plan, one change at a time")
    for name, intake in report["intake"].items():
        print(f"  {name} ({intake['slots']} slots)  |  closed {effect(report['closed'][name])}"
              f"  |  one more shared slot {effect(report['extra_slot'][name])}")
    print("Fixed grade limits. Assumes the seller can fund the upfront costs and collect in full.")
