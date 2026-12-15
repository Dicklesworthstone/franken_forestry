"""Synthetic pooled cash in cents. Compare direct replay with physical-style bands."""
from itertools import product

# One alternative per stand. Two successive prefixes, including negative net uses.
paths = list(product((-2, 0, 3), repeat=2))
menus = list(product(paths, repeat=2))
cases = portfolios = 0
for left, right in product(menus, repeat=2):
    # Time 0 and time 1 net cumulative withdrawals, positive for a payment.
    uses = [[(-a, -a-b) for a,b in menu] for menu in (left,right)]
    floors = [[min(v[t] for v in menu) for t in (0,1)] for menu in uses]
    shifted = [[tuple(v[t]-floor[t] for t in (0,1)) for v in menu]
               for menu,floor in zip(uses,floors,strict=True)]
    for cash in (-1,0,1,2,3):
        # Available after all compulsory non-stand payments at each prefix.
        available = (cash, cash-1)
        cap = [available[t]-sum(m[t] for m in floors) for t in (0,1)]
        cases += 1
        for i,j in product((0,1), repeat=2):
            direct = all(available[t] + sum(left[i][:t+1]) + sum(right[j][:t+1]) >= 0 for t in (0,1))
            via_rows = all(0 <= shifted[0][i][t]+shifted[1][j][t] <= cap[t] for t in (0,1))
            if direct != via_rows:
                raise AssertionError((left,right,cash,i,j))
            portfolios += 1
print(f"{cases} two-stand cases, {portfolios} assignments, zero mismatches")
# A high-value infeasible winner and two feasible choices under a one-job cap.
options = ((0,0),(10,8),(7,4))  # PV, opening outflow
print("capacity-only winner",max(options),"funded winner",max(x for x in options if x[1] <= 5))
print("prefix deficits [4,0] and [0,4] need",max(a+b for a,b in zip([4,0],[0,4],strict=True)),"versus sum of peaks",4+4)
