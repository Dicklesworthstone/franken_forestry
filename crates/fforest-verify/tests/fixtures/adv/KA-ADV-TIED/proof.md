# KA-ADV-TIED Reviewed Proof (§10.6, ADR-FCST-08, M01)

- Legacy midrank rule on constant zeros (`u = 0.5/101`) crosses `1/alpha = 100` at draw 20 with `e = 111.98989219670906` (`max_{n<20} e_n < 100`).
- Repaired insertion-rank rule draws `R ~ Uniform({lo, ..., hi})` where `lo = 1 + #(<x)` and `hi = 1 + #(<=x)`.
- On constant zeros, `lo = 1, hi = n`, so `P(R = r) = 1/n` for every `r in {1..n}`.
- On the 4-element tied multiset `[(0,0),(0,1),(1,0),(2,0)]`, the insertion ranks over all 24 permutations factor exactly as `{1} x {1,2} x {1,2,3} x {1,2,3,4}`.
- Independent reviewer: `adv-reviewer-independent`.
