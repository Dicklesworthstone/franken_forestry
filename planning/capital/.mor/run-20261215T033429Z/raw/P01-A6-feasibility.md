RESULT_STATUS: MATERIAL_INCREMENT

P01-A6-feasibility · Constraint satisfaction · fe22194

I inspected E003–E007 and enumerated the examples below with integer and rational arithmetic. These are proposed Sim fixtures. No product execution, booked balances, mandate approval or measured benefit. E006 (§§25.5, 34.2) requires certified evidence for booked balances. Treat disputed amounts as labelled sensitivity inputs only.

### P01-1 · deductive · E003–E004, E007 (.31–.32)

The sign restriction on replanning gain depends on the held assignment remaining feasible. E003 feedback.rs 333–367 and harvest.rs 107–124 apply to physical constraints. E004’s 1,037¢ gain is fixture-specific.

Take two one-acre stands, each with an explicit idle alternative, slack physical limits, zero opening cash, floor, interest and terminal marks. X receives 100¢ at t1. Y pays 100¢ at t2 then receives 151¢ at t3. Under reserve.rs timing, of idle, X, Y and XY, only Y is unfunded. XY wins at 151¢. Change X to 99¢. Held XY now gaps by 1¢ at t2 despite a 150¢ PV. X wins at 99¢. The −51¢ difference compares against an unavailable choice. A jointly funded report needs separate held PV, breach date/amount and replacement outcome. Recheck all four with 1¢ opening to restore XY. Whether actual projections produce this pattern is unknown.

### P01-2 · design_option · E003, E005 §20.4, E007 BD-519/522/523/641

Prototype shared Sim cash using the existing row search. For each settlement date and stand alternative compute exact area-scaled cumulative costs through that date less receipts strictly before it. Subtract each stand’s minimum coefficient for that row from its alternatives and subtract their summed minima from opening cash less floor. Exactly one choice per stand makes this equivalent, including negative coefficients before shifting. A negative shifted cap proves impossibility. Otherwise use lower bound zero (harvest.rs imports regime/rows.rs 149–169). Preserve physical rows and independently replay the winner.

Move X’s 100¢ receipt to t2. Period netting passes XY, costs-first requires 100¢. Promote only on agreement with exhaustive signed replay including fractional areas and ties. Retain the search limit error (242) separately from proven infeasibility. Retire this encoding for nonadditive funding or rounding. Keep M4 lender dates, objective and financing with BD-522. Period floors alone leave intraperiod authority unresolved.

### P01-3 · deductive · E005 §26.4, E007 BD-220/522/523

With three equiprobable joint draws, do-nothing constant 1, α=2/3 and limit 1, mutually exclusive feasible A=(0,1,3), B=(0,2,2) tie at EV 4/3 and loss CVaR 1. BD-522 picks A if its candidate ID sorts first. B strictly SSD-dominates A (lower quantile integrals equal at 1/3 and 1, higher by 1/3 at 2/3). The card picks B. Test both contracts on this common slate. Distinct labelled outputs can coexist. If a single choice is required, resolve precedence before transferring stability frequencies. No shared-slate divergence follows if this pair is excluded.
