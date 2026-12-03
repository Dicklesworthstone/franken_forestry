## 17. Woodflow: procurement, sale forms, merchandising, logging, haul, dispatch

Reproduce fixtures and every DERIVATION in §17–§20 and §26 with `python3 -I planning/repro/p3b_r2_arith.py`,
`p3b_r3_arith.py` and `r4_p3b_checks.py`.

Woodflow turns a lawful harvest right into accepted, paid, conserved lots (`fforest-market::woodflow` M0–M1 →
`fforest-woodflow` M2; `contracts` stays in `fforest-market`, §31.4; K2 order `market < contracts < woodflow`:
each imports only earlier modules, never the reverse; spine §S9; admission §17.7).

### 17.1 What it owns and decisions served
**Owns:** contract state machines and risk; outlet prices, offers and reservations; bucking and destination; logging
and contractor capacity; road route capacity; haul, yards, inventory, custody and reconciliation. **Decisions:** sale
form, roles, bucking/routing, crews, road upgrades, dispatch, hold/sell/reroute.

| Quantity | Value and basis | Anchor |
|---|---|---|
| Crew [REPORT] | 150–200k green t/yr; high-single to low-teens $/t; 10–20% downtime severe | E215 |
| Cut-and-haul [S] | South $19–24/t; AR Q3-2023 cut-skid-load $13.50/t, haul $0.12/t·loaded mi | P01:35, :113 |

### 17.2 Verdicts on method
Choices and alternatives are in §17.8.

### 17.3 Contract and sale forms (owner §5)
A contract is a typed state machine naming the right transferred, title-transfer and measurement points, payor,
work scope, approved scale and risk settlement (B4:275–277).

| Form | Price set by | Risk borne | Owner levers |
|---|---|---|---|
| Lump-sum standing | cruise and bid | buyer after cruise; extension or default can return it | reserve, term, bond |
| Pay-as-cut | scale × grade schedule | shared by measured outcome | schedule, audit, floor |
| Delivered | mill-gate receipt | supplier: arrival, rejection, downtime, working capital | crews, routing |
| Auction | bids; bidder count a world parameter | as the underlying form | format, reserve, lots |
| Negotiated, long-term | terms; index formula, quotas | per contract (E213); shortfall by remedy | quota, index |
| Cost-plus (proposed) | cost plus fee | owner bears cost; fee incentive tracked apart | caps, allowed costs |

Operational transitions emit separate source-joined operational (cut, scale, acceptance, title), accrual
(`RecognitionEvent`), tax (`TaxDisposalEvent`), invoice (`InvoiceEvent`) and cash (`SettlementEvent`) events
(EC-10; DESIGN; §20.8 `CashflowLine`s consume `SettlementEvent`, never acceptance alone):

| State entered | Lump-sum standing | Pay-as-cut | Delivered |
|---|---|---|---|
| Executed | closing/instalment schedule & bond | bond or advance schedule | contract `PaymentTerms` active |
| Cutting | operational cut only | cut recorded (`TaxDisposalEvent`) | supplier incurs logging & haul |
| Measuring | inventory reconciliation only | scale × grade `InvoiceEvent` | mill accept `InvoiceEvent` |
| Defaulted | bond forfeit; uncut reverts | same + unpaid invoices/recoveries | rejects stay supplier's |
| Settled, Closed | escrow/bond released on cash | `DisputeLedger`/holdbacks closed | `DisputeLedger`/holdbacks |

- **Settlement vs accrual (EC-10).** `SaleContract` carries `PaymentTerms` (`net_days`, holdbacks, advance-offset,
  default-recovery) independent of `QuoteBook`. DCF (§20) discounts `SettlementEvent` cash; §25 consumes
  `RecognitionEvent`; §631 uses `TaxDisposalEvent` (prepaid retained-interest sales never double-count at cut).
  **KA (`r6_P3B_checks.py`):** $100k net-0 vs net-60 at 5% (`Act/365`) gives equal $100k accrual but cash PV
  $100,000.00 vs $99,201.18 ($798.82 gap); partials, advances and disputed holdbacks carry dated schedules.

- **Transitions.** Draft → Offered → Executed → Cutting → Measuring → Settled → Closed. Cutting may suspend and
  resume; ReliefPending freezes cutting and fee accrual (§23). Default can follow execution, cutting, suspension
  or measurement, then close by settlement. Extensions require the signed cap (169). Keep escrow as a liability
  until adjudicated settlement; apply only the signed remedy. Reconcile undelivered rights to standing inventory
  and keep cut lots in custody. Terms pin price, quotas, deductions and remedies; long-term terms bind §16 and §20.
- **Roles & auctions (EC-22).** `RoleMap` assigns cruise, appraisal, prescriptions, buying and routing. Stress bidder
  counts {1,2,4,8} (OPEN-WOOD-4) across `BidderModel` families: `PrivateValueEquilibrium`, `CommonValueAffiliated`,
  `CapacityConstrained`, `AdversarialBuyer` and `NegativeControlZeroShade` (zero shading is a negative control ONLY,
  never central prior — on 2 `U[0,100]` bidders with reserve $20, zero shading yields $19.20 vs $36.27 oral, a
  $17.07 artifact, while equilibrium first-price `b(v)=(v²+R²)/(2v)` matches oral at `544/15 = $36.27`, zero free
  format uplift; `r6_P3B_checks.py`). Seller reserve, lotting, participation cost, increments and default/extension
  share one participation model across formats; no eligible bidder gives no sale. Keep uncalibrated labels and
  observational identification rules.
  K3 `fforest-schedule::quota_adapter` (§16.4; §31.5 K3 → K2, never K2 → K3) projects each committed `Quota` of
  every form (negotiated and long-term once BD-211 admits them) into one `SharedRow::ContractQuota` +
  `QuotaBinding` (`RowId`), preserving outlet, `ProductSpec`,
  period, basis and bounds, and reports `(RowId, BoundSide, Money)` duals from `PlanCertificate.shadow`. M4 covenants
  use §20.4.
- **Cost-plus** is Sim-only (OPEN-WOOD-3): non-Sim refuses P4 `308`, baseline use or missing `cost_cap` refuses
  `FFOREST-REF-169`. Apply the fee to reimbursable costs within the signed cap. FS-1 year-1: 10% on $2.425m is
  $242,500, reducing hybrid uplift from $277,500 to $35,000 (DERIVATION).
- **Recognition & tax disposal** belong to §25: woodflow emits the events above and never posts them.
  `TaxDisposalEvent` dates a lump-sum `OutrightSale` at closing [verify per filer], a pay-as-cut
  `RetainedInterestCut` at cut or elected prepayment and a delivered `OwnerCut` per accepted ticket (R4:639–657);
  `SettlementEvent` holds actual cash, holdback and advance-offset.

### 17.4 Merchandising and bucking: the stem-to-board chain (IW-14; EC-24)
Products span veneer, poles, sawtimber, chip-and-saw, pulpwood, ties, treating, panels, mass timber and fuel (owner
§5); the wedge uses pulpwood, chip-and-saw and sawtimber (B5:178). Stable §8.4 `ProductClass` covers coarse wedge
classes; extensible `registries/products.toml` (`FMT-PRODUCT-1`, `BD-703`, §30.6 TOML `[[product_spec]]`,
`derive_key("FMT-PRODUCT-1")`) separates physical `MaterialIdentity` from `SalesSku` and edition-pinned
`IntendedUseSpec` (species, geometry/sweep/defect, structural/visual grade, moisture, treatment retention/penetration/
use category, certification, substitutions, scale rules, acceptance). A log may physically qualify for multiple
products without double-selling; treatment/use-category mismatch refuses `161`, and standard revisions supersede
affected price/contract cards. The DAG DP's vertices are feasible cuts (trim, kerf, swept diameter, defect
boundaries) at discrete heights, so non-linear log rules (§8) score each log exactly; an arc is a qualified log to
a destination, or cut-to-waste. The recursion is `V[i] = max_{j,d}(netback(i,j,d) − λ_d·q(i,j,d) + V[j])`, netback
= price-matrix entry − incremental haul − processing penalty (E214), `q` log volume on quota `d`'s basis. `λ_d=0`
when slack at zero, else coordinate bisection on [0, max netback/unit] (30 halvings/quota in canonical order,
up to five sweeps or max |Δλ| ≤ 10⁻⁶ per unit). Bisect on `q>cap`; if no bracket keep the better endpoint bound.
Nonnegative λ gives `U(λ)=Σ_stems max_pattern(value−λ·q)+λ·cap`. For feasible L, start from slack or waste and
rank upgrades by descending gain per quota unit, ties by lot id. Use one pattern per stem and check every
residual quota before accepting an upgrade. Replay L before claiming a gap.
**KAs (DESIGN, DERIVATION).** Stations 0…4 with arcs 0→1
($7), 0→2 ($18), 0→3 ($23), 1→4 ($22), 2→4 ($8), 3→4 ($0): greedy pays $23, the DP $29. Two stems, sawlog $29 on one
quota unit or pulp $23, quota 1: λ = 6, L = U = $52. Once §16's solver unlocks, LP duals on shared mill-period rows
may replace bisection. Target certified gap (U−L)/max(|L|, one minor unit) ≤1%; otherwise report
bounds or solve jointly. Dispatch uses integer min-cost arcs through landings and yards to mills, plus
capacity-limited deferral. **Wrong-destination cost** (owner §5) is chosen-routing regret and quota duals, per lot and
product, so a binding quota never reads as mis-routing. The chain runs tree list (§14) → taper → DP against each
mill's price matrix → sort and destination (E214) → mill recovery card (§18; E217, E220) → grade and price. FrankenSim
supplies geometry and quality evidence only (`fs-query`, `fs-geocon`); bucking is ours (R3:1388–1395) and log rules
stay downstream as business rules (R3:1384). **Cost.** M0's GATE-GROW-COST-01a (`BD-157`, §14.8) times c_buck
(≤ 2.0 µs/stem) and t_table on the X-B2-1 synthetic K1 kernel, never on this DP, which `BD-192` builds in K2 at M1;
§14.8's M1 re-timing on this DP (KILL-GROW-COST) owns its cost check.

### 17.5 Logging systems, contractors and roads (owner §6)
- **Logging-system card:** feller-buncher/skidder, harvester/forwarder, cable, in-woods chipping; t per productive
  machine-hour by slope class, tree size, skid distance, layout, trafficability and restriction windows. Southern
  $ levels (DOE BT23, USFS SRS/Treesearch, BLS QCEW/OEWS wages, EIA Gulf Coast diesel) are `ModelledUncalibrated`
  with a ±25% `UuTerm::RefClass` band, checked top-down by the 10-K bridge below (B5:146; OPEN-WOOD-2).
  $/t = Σ_machines (own + fuel·diesel + crew·wage·(1 + fringe) + R&M per scheduled hour) ÷ (t/PMH × utilization);
  KA (DERIVATION): $60, 5 gal at $4, 1 crew-h at $25 × 1.4, $15, 25 t/PMH at 80% → $6.50/t.
- **10-K bridge (KILL-WOOD-2, DESIGN).** Inputs: P5B's REIT-MACRO-CHECK capture (`BD-907`, FMT-SNAP-1; per issuer,
  fiscal year with a pinned TTPT issue and Southern segment, $/t and tons per product with sale basis), same-year
  mean TTPT stumpage `S_p` (§19) and §17.6 `FreightCard` haul `H` over the OPEN-WOOD-2 digest's declared distance
  band. Only delivered-basis rows count; a filing-year without a product split is dropped, never imputed. With
  delivered-ton weights `w_p` pooled over qualifying filing-years,
  `C_top = Σ_p w_p·(R_p − S_p)/Σ_p w_p − H` is an interval; KILL-WOOD-2 fires iff all of it lies outside ±25% of the
  prior at the same weights. Under 2 qualifying filing-years it records the shortfall and does not fire.
- **Contractor card:** P&L (revenue, labour, fuel, maintenance, financing, insurance, replacement, utilization,
  cash), solvency `Active | Stressed | Exited`, and commitments across ownerships, so a crew booked elsewhere is
  unavailable, not cheaper; E215 seeds scenarios only. B3 conditions cover contractor exit, equipment lead times,
  labour shortage, seasonal downtime and payment-term stress; scarcity can starve a mill with a full forest (E215).
- **Roads:** a segment is a §13 Landbase edge with `RoadClass`, season, axle limit and §23 access/easement ref. A
  build/upgrade is an M2 `RoadCandidateId` (`fforest-woodflow`, wrapped as a §20 `CapitalCandidate` at M4) priced by
  `RoadCostCard` (±25%, OPEN-WOOD-6); `RoadCostCard.maint_per_km_yr` is sustaining expenditure per km-yr in the card's
  basis, consumed by §25.3 QoE class 4 with §23's obligation schedule. Capacity updates only at `ready_at` (later of
  completion and last approval; earlier booking refuses 163). On one `ScenarioIndexRef` (S0, §8.4),
  `net = PV(with) − PV(without) − PV(build, upkeep, §23 obligations)`, where `without` re-evaluates unlocked units
  over the horizon (default 30 yr) on the existing §17.6 route set with non-unlocked §16 schedules fixed. KA
  (DERIVATION): `420 ac`, `$441,000` stumpage, `5%` real, `$120,000` at `t=0`, `ready_at=1`: `with=$420,000.00`;
  reachable at `t=3` `net=−$80,952.38`; at `t=10` `+$29,264.26` (`−$735.74` at `+25%`, flagged band-sensitive).

### 17.6 Haul, yards and inventory (owner §14)
- **Routes:** a §13.4 `RouteClaim` ends at the node §13.4 `MarketAttach` binds in its §19.9 `haul_cell`, with §13
  `UnitTerrain`. M1 `woodflow check` (`BD-193` route-check slice; `BD-197` adds fixed-price/shocks/G-SEP-1) emits
  `routes[]` (`Vec<RouteEntry>`): `Bookable`, `Conditional` on a seasonal window (or M2 `RoadAppraisal.ready_at`,
  §17.5/`BD-212`), or `Unbookable` for a closed/unopened node (reason given; booking refuses 163). Per product/season
  subtract stumpage, logging, handling and margin ($0/t default, OPEN-WOOD-2) from mill $/t and divide by positive
  freight $/t·mi (E230); negative netback admits no economic route. Outbound freight attaches `FreightCard` by
  `MarketNodeId` on §18 mills and §17 woodflow lookups.
- **Road replay.** Freeze the appraisal period, pre/post route-set digests and policy digest for non-unlocked
  units. Re-solve only unlocked units on each pinned network; the upgrade applies from `ready_at` (§17.5).
- **Truck Fermi (DERIVATION):** `5 × 3` trips (`9 h/d`, `150 min` cycles) `× 25 t = 375 t/d` (`15,000 t/40 d`).
  `HaulLeg` prices `Loaded`, `EmptyReturn`, `Backhaul`, `LoadDelay`, `Queue` and `Unload` separately.
- **Nodes and inventory.** Use yards only when the netback improves by more than both handling charges.
  `DegradeRule` queues stain, downgrade and expiry from the causal event. On salvage fixtures, retained price
  factor is 1 until stain, then max(0, 1−daily_loss·days_since_stain) until downgrade; reprice against the
  registered lower product until expiry. Default Southern-pine salvage rows for surviving stain, insect or
  char lots (ASSUMED, Sim only, OPEN-WOOD-5): warm Apr–Oct 14/30/90 d and 1.5%/d, cool Nov–Mar 45/90/180 d
  and 0.5%/d. Dates are days after the causal event. Known destruction books immediately under §21.5.
  Expired lots stay in custody. Unmatched field rules remain Indeterminate pending an in-domain card.
- **No emergency sink (B4:303–306):** deferred wood stays in forest state; stranded cut wood stays on the landing,
  degrades, and leaves custody only by a dated `Dispose` event with its route and evidence, or by delivery.

### 17.7 Data gate, dispatch, reservations and reconciliation
- **Data gate.** No MVC-0/1 public source has offer expiry, mill daily slots or crew capacity (count 0,
  Appendix E), so `OutletOffer`, `QuoteBook` and `DispatchReservation` stay DESIGN types and quoting, reserving and
  dispatch run only after GATE-WOOD-05. Until then, and throughout M0–M1, woodflow uses **fixed-price checks** (below;
  the §16.3 shared-row checker joins at M2) and **outlet shocks** (§19 `MarketEvent`s); an offer-shaped object
  built from synthetic inputs refuses 162 (in a real gate, P5B's 259).
- **Fixed-price check (M1, `BD-197`).** `woodflow check --prices fixed --shocks <world>` reads the plan's cut
  volume per `(UnitId, ProductSpec, period)` on its declared basis. An outlet's period headroom is the exact sum
  over days of `feed_band.hi / days(period)` from its `FixedOutletPrice`, times 0 from a `MillClosure`'s
  `effective_at`, times `shifts / Running.shifts` (§18.9 `MillState`) on `Curtailment` days, else 1 (events as
  known at the check's as-of; HalfEven at the quantity scale). Units in `UnitId` order fill their `Bookable`
  routes by descending §17.6 netback (ties by `MarketNodeId`) up to remaining headroom; a negative netback takes
  nothing. **`unmatched_volume`** is Σ max(0, cut − filled) per `(ProductSpec, period)`, with a total per basis.
  **`stranded_lots[]`** holds one custody `Lot` per `(landing, ProductSpec, period)` with unmatched volume, at
  that landing's `NodeRef` with its `DegradeRule` clock from the cut date (ADR-WOOD-04); their quantities sum to
  `unmatched_volume`. KA (`r8_P3B_checks.py`): 1,000 t sawlog from one landing in a 30-day period; outlet A
  (`hi` 600 t, higher netback) curtailed to 1 of 2 shifts on days 21–30 fills 400 + 100 = 500 t, outlet B (`hi`
  300 t) closing on day 11 fills 100 t, and 400 t is unmatched in one stranded lot.
- **Ledgers (M2+, post-GATE-WOOD-05):** one ledger per crew, truck, landing slot, gate window, quota and shift
  (INV-WOOD-2). Commits use one §28 `Reservation` CAS (`fforest-effects`), listing `shared` ledgers in canonical
  `CapacityLedgerId` order, atomically or none (leases §28.7). Buckets bind equipment, crew-hours, slope/distance
  productivity, truck duty/cycle/axle limits, landing slots, bridge/wet-road access and gate windows.
-  **Effects and mandates.** Work orders use §28 occurrence id and uncertain-send receipt. FS-1's 422,000 t/yr at 25
  t/load implies ≈4,162 loads/90 d (422,000/25 × 90/365).
  GATE-WOOD-03 supplies evidence only; §28.16 owns dispatch eligibility.
- **Accepted-volume 95% forecast & registration (M2+, post-GATE-WOOD-05, `BD-217`).** Unit: accepted green tons
  per `(QuoteBookId, window)`: one scored window-total `DispatchVolumeForecast` (`cell: None`) plus diagnostic
  `(MarketNodeId, ProductClass)` cells. Before `window.lo`, `woodflow quote` runs `fnx-algorithms =0.4.1`
  `network_simplex_int` over `W = 64` paired `ScenarioIndexRef` draws (§14 belief + §17.5 crew/truck availability +
  `QuoteBook` caps), sums each draw, sorts `x₍₁₎ ≤ … ≤ x₍₆₄₎`, takes type-1 quantiles `[x₍₂₎, x₍₆₃₎]`
  (`⌈0.025·64⌉ = 2`, `⌈0.975·64⌉ = 63`) and widens them to `[(1−ε)·x₍₂₎, (1+ε)·x₍₆₃₎]`, `ε` = `UuTerm::RefClass`
  `eps` (else 0.25, `OPEN-WOOD-2`), HalfEven at the quantity scale (KA `x₍ᵢ₎ = 900 + 5i` t → `[910, 1,215]` →
  `[682.5, 1,518.75]`; `r6_P3B_checks.py`). Each registers a §10.6 `ForecastRecord` in `CELL-FCST`:
  `dist: Quantiles`, `ScoringRule::Interval { level: 19/20 }`, `rule: Strict`, `world: Shadow`,
  `lane: woodflow.dispatch`, `resolver` the tenant's scale-ticket `resolvers.toml` row (OPEN-WOOD-1),
  `vintage: FirstPublicationHashed`, and `baselines` a persistence record (last resolved window total; none → 224).
- **Reconciliation (IW-07, EC-04, M18):** cruise→harvester→deck→scale→mill, each hop a `HopObservation` (measurand,
  basis, mode, optional half-width; unquantified `Assertion`→`UnvalidatedComparison`, never zero). Propagate `Tᵢ` by
  `ReconBoundMode`, never `Tᵢ(hᵢ)` unless homogeneous linear (affine `a·q+b` uses `|a|·hᵢ`): (1)
  `DeterministicEnclosure`: outward-rounded `I_pred = Tᵢ([qᵢ−hᵢ, qᵢ+hᵢ], param_box)`, diff
  `D = [qᵢ₊₁−hᵢ₊₁, qᵢ₊₁+hᵢ₊₁] − I_pred` (conflict iff `0 ∉ D`); (2) `ProbabilisticJoint`: joint `(qᵢ, qᵢ₊₁, θ_T)`
  at false-conflict budget α (summed 95% ≠ joint 95%; RSS only for independent Gaussians, P2 §7.4); (3)
  `DiagnosticThreshold`: non-certified screen. Beyond certified bounds, FFOREST-REF-166 names the highest-VOI
  candidate from `measurements.toml` `confounds_with` (else P2 104). **KAs (`r6_P3B_checks.py`):** (a) linear 3%
  shrink: deck 1,000±20 t, `0.97q`→970±19.4, scale 880±5, conv ±10 → bound 34.4 t, gap −90 t → 166 (moisture/SG),
  55.6 t ($528.20 at $9.50/t); 945 t closes; (b) §8 moisture `w/(1−w)` at `0.50±0.05` → `[9/11, 11/9]` (upper
  `0.22222`; `T(0.05)` understates `38/9 ≈ 4.22×`); (c) knots `T(9,10,11)=(81,100,121)`, `10±1`→`[81,121]`,
  `T(1)`→210; (d) affine `2q+50` at `100±5` has hw `10`, not `60`; (e) `σ₁=σ₂=10` diff SD `6.32` (`ρ=+0.8`) vs
  `18.97` (`ρ=−0.8`, > RSS `14.14`).
- **Dispute ledgers (EC-09).** On pay-as-cut/delivered lots, excess `max(0, |gap|−bound)` opens a `DisputeLedger`
  keeping expected/observed quantities and evidence while separating `PhysicalStatus`, `TitleStatus`, claim,
  `ReceivableStatus` and `ImpairmentStatus` (IAS 2). Investigation never fabricates stock or suppresses credible loss
  (stolen load, denied claim, partial recovery); later recovery/recalibration dates separately. Lump-sum reconciles
  inventory only.
- **Dispatch escalation (EC-11).** Static `LinearFlowDispatch` (`fnx-algorithms`) is exact only when
  `DispatchAdmissionPredicate` holds (linear separable costs; no coupled trucks/loaders, return slots, spillback or
  queue degrade). Simplex stays the fast lower bound; coupled cases escalate to `TimeExpandedFlow`,
  `ResourceConstrainedSchedule` and deterministic `ChokepointDes`. Every relaxation logs `omitted_constraints` and
  needs `PhysicalReplayReceipt` before claiming feasibility.

### 17.8 Decisions
- **ADR-WOOD-01 — Type contract states and allocate risk.** *Why:* Dated cash depends on where custody and title
  pass and who bears volume, quality, price, weather, access and execution risk (E188). A cash rule per state
  (§17.3) makes forms comparable exactly.
  *Rejected:* A scalar price per form hides who bears which risk and when cash moves. Cost-plus in baselines would
  rank a form with no observed practice (OPEN-WOOD-3).
- **ADR-WOOD-02 — Use downstream cut-DAG bucking.** *Why:* Log value depends on where every cut falls, and log
  rules are nonlinear. A DP over discrete cut stations scores each log exactly and finds the stem optimum ($29
  against greedy's $23, §17.4), with quota prices in the same recursion.
  *Rejected:* Greedy misses better combinations. Static sort tables ignore live netbacks. An upstream DP mixing
  prices into geometry rebuilds the graph on every price change.
- **ADR-WOOD-03 — Use a fenced ledger per physical capacity.** *Why:* Crews, trucks, slots, gate windows and quotas
  are each scarce at one place and time. A §28 compare-and-swap per ledger gives one winner per unit, and canonical
  ledger order keeps multi-ledger commits deadlock-free.
  *Rejected:* Unkeyed pools hide which unit is scarce. Locks taken in request order deadlock.
- **ADR-WOOD-04 — Keep stranded lots in custody.** *Why:* Cut wood that cannot reach a mill still exists, degrades
  and costs money. Custody with a degrade clock dates the loss, and conservation (INV-WOOD-1, INV-WOOD-4) catches
  a lot that vanishes.
  *Rejected:* An unbounded disposal arc lets the optimizer dump wood free, hiding infeasible routes.
- **ADR-WOOD-05 — Use regional uncalibrated cost priors.** *Why:* No public source calibrates Southern logging and
  haul cost at plan resolution, so the honest prior is a modelled level with a ±25% band. The band shows where a
  choice flips (§17.5 road KA), and KILL-WOOD-2's 10-K check can falsify the level.
  *Rejected:* BC dollar levels import another terrain and wage basis. A point prior hides the deciding uncertainty.
- **ADR-WOOD-06 — Keep observations distinct from offers.** *Why:* A price series is a retrospective weighted mean
  over a reporting support (§19.4); an offer is a forward commitment with expiry and quantity. Distinct types and
  G-OFFER-1 stop a plan booking wood against a price nobody bid.
  *Rejected:* Casting aggregates into offers fabricates expiry, quantity and acceptance (162).
- **ADR-WOOD-07 — Certify separability (checker from M2) instead of solving jointly.** *Why:* Stand optima are
  jointly optimal only when no shared haul, mill or quota row binds. The §16 checker (M2) proves that at fixed
  prices or names the binding row, settling most FS-1 plans without a joint solver; M1 reports `not_certified`.
  *Rejected:* An early joint MILP exceeds the wedge budget and has no in-process certifying solver (X3).
- **ADR-WOOD-08 — Use integer network simplex inside its admitted domain, with scheduling and replay escalation
  (EC-11).** *Why:* `fnx-algorithms =0.4.1` `network_simplex_int` solves linear separable flows and §19.3 clearing
  exactly with byte-replayable i64 costs, and serves as a fast lower bound. Where shared trucks, loaders, return
  legs, queue spillback, degrade or backhauls violate separability (`DispatchAdmissionPredicate`), static flow is
  only a relaxation, so `TimeExpandedFlow`, `ResourceConstrainedSchedule`, deterministic `ChokepointDes` and
  mandatory `PhysicalReplayReceipt` verification close feasibility without abandoning determinism.
  *Rejected:* Treating static min-cost flow as exact when queues/sequencing alter routing (produces infeasible
  schedules). Unbounded black-box simulation or per-dispatch model calls (cannot replay).
- **ADR-WOOD-09 — Apply §17.7 before executing quotes or reservations.** *Why:* Execution needs offer expiry, mill
  slots and crew capacity, and the MVC-0/1 recount found no public source with them. Machinery built first
  would be tested only on invented inputs.
  *Rejected:* Early execution has no admissible feed. Synthetic books are not commitments (162).

### 17.9 Types and interfaces (DESIGN)
Persisted: `SaleContract`, `FixedOutletPrice`, `OutletOffer`, `QuoteBook`, `FreightCard` (FMT-OFFER-1); `Lot`,
`CustodyEvent`, `DispatchReservation`, `ReconciliationRecord`, `RecognitionEvent`, `InvoiceEvent`,
`TaxDisposalEvent`, `SettlementEvent` (FMT-LOT-1; contracts encodes the four events, woodflow the rest).
```rust
// fforest-market::contracts: stays in fforest-market at M2 (§31.4); K2 order market < contracts < woodflow, so
// contracts never imports woodflow and names lots by S0 LotId. FMT-OFFER-1 lives here, except FixedOutletPrice
// (market, below). Amounts: ExactQty/Money; Id/Ref: §12.4.
pub struct OfferId(pub Digest32); pub struct FormulaRef(pub Digest32); pub struct StreamRef(pub Digest32);
pub struct TriggerRef(pub Digest32); pub struct DegradeRuleRef(pub Digest32); pub struct CostPriorRef(pub Digest32);
pub struct CashModelRef(pub Digest32); // S0 fforest-core::ids (§12.4)
pub struct LotId(pub Digest32); // S0 fforest-core::ids (§12.4); contracts and §18.9 mill name lots by this id
pub enum AuctionKind { SealedBidFirstPrice, OralAscending }
pub enum BidderModel { NegativeControlZeroShade, PrivateValueEquilibrium, CommonValueAffiliated,
    CapacityConstrained, AdversarialBuyer }
pub struct Bidder { pub id: Digest32, pub bidder_type: u16, pub model: BidderModel, pub delivered_value: Money,
    pub cut_haul_cost: Money, pub shading_share: Ratio, pub participation_cost: Money, pub default_prob: Ratio }
pub enum ContractForm { LumpSumStanding, PayAsCut, Delivered, Auction(AuctionKind), Negotiated,
    LongTermSupply { term: Interval<ForestTime> }, CostPlusProposed { fee_rate: Ratio, cost_cap: Option<Money> } }
pub enum Party { Owner(Digest32), Buyer(Digest32), Contractor(Digest32), Mill(Digest32), ThirdParty(Digest32) }
pub enum TransferPoint { Stump, Landing, Truck, MillGate }
pub enum MeasurementPoint { Cruise, Harvester, Deck, Scale, MillGate }
pub struct RoleMap { cruiser: Party, appraiser: Party, prescriber: Party, buyer: Party, router: Party }
pub struct Quota { outlet: MarketNodeId, product: ProductSpec, band: QtyBand, period: Interval<ForestTime> }
pub struct Remedy { trigger: String, cap: Option<Money>, revert_uncut: bool }
pub struct Surcharge { kind: String, formula: FormulaRef }
pub struct QualityDeduction { defect: String, per: MeasurandId, rate: Money }
pub struct RiskAssignment { volume: Bearer, quality: Bearer, price: Bearer, weather: Bearer, access: Bearer,
    execution: Bearer }
pub struct SaleContract { id: ContractId, form: ContractForm, right: RightsBundleRef,
    title_transfer: TransferPoint, measurement: MeasurementPoint, payor: Party, roles: RoleMap,
    risk: RiskAssignment, price: PriceFormula, payment: PaymentTerms, commitment: Option<QtyBand>,
    quotas: Vec<Quota>, remedies: Vec<Remedy>, obligations: Vec<ObligationRef>, bond: Option<Money>,
    period: Interval<ForestTime>, extensions_used: u8, max_extensions: u8, world: WorldKind,
    state: ContractState, digest: Digest32 }
pub enum ContractState { Draft, Offered, Executed, Cutting, Suspended(SuspendReason),
    Measuring, Settled, Defaulted, Closed }
pub enum SuspendReason { Weather, ReliefPending, ForceMajeure }
pub enum Bearer { Owner, Buyer, Contractor, Shared(FormulaRef) }
pub struct PaymentTerms { net_days: u16, holdback: Ratio, advance_offset: Option<Money>,
    default_recovery: Option<String> }
pub enum SaleRoute { OutrightSale, RetainedInterestCut, OwnerCut }
pub struct RecognitionEvent { contract: ContractId, route: SaleRoute, state: ContractState, at: ForestTime,
    qty: Option<ExactQty>, per: MeasurandId, amount: Money, lots: Vec<LotId>, source_id: Digest32,
    evidence: EvidenceRef }
pub struct InvoiceEvent { contract: ContractId, source_id: Digest32, issued_at: ForestTime, due_at: ForestTime,
    gross: Money, holdback: Money, advance_offset: Money, lots: Vec<LotId> }
pub struct TaxDisposalEvent { contract: ContractId, route: SaleRoute, source_id: Digest32,
    legal_date: CivilDate, qty: ExactQty, per: MeasurandId, proceeds: Money, evidence: EvidenceRef }
pub struct SettlementEvent { contract: ContractId, source_id: Digest32, paid_at: ForestTime,
    cash: Money, holdback_release: Money, recovery: Money, evidence: EvidenceRef }
pub struct PriceFormula { per: MeasurandId, money: MoneyBasis, index: Option<StreamRef>, lag_days: u32,
    reopener: Option<TriggerRef>, surcharges: Vec<Surcharge>, deductions: Vec<QualityDeduction> }
pub enum HaulLegKind { Loaded, EmptyReturn, Backhaul, LoadDelay, Queue, Unload }
pub struct HaulLeg { kind: HaulLegKind, rate: ClaimRef, per: MeasurandId }
pub enum FreightMode { Truck, Rail, Barge, Ocean }
pub struct FreightCard { mode: FreightMode, product: ProductSpec, legs: Vec<HaulLeg>, domain: ValidityBox,
    source: ClaimRef }
// DESIGN only until GATE-WOOD-05 admits a Shadow/MVC-2 feed.
pub struct QtyPriceCurve { steps: Vec<(ExactQty, Money)> } // monotone non-increasing marginal
pub struct Slot { window: Interval<ForestTime>, max_qty: ExactQty }
pub struct DailySlots { day: Interval<ForestTime>, slots: Vec<Slot> }
pub struct CrewCapacity { window: Interval<ForestTime>, crew_hours: ExactQty, max_qty: ExactQty }
pub struct Prereq { kind: String, edition: Option<RuleEditionId> }
pub struct ValidityWindows { quote_expiry: Option<Interval<ForestTime>>, cutting_period: Option<Interval<ForestTime>>,
    measurement_period: Option<Interval<ForestTime>>, credit_terms: Option<PaymentTerms>,
    regulatory_validity: Option<Interval<ForestTime>> }
pub struct RejectionRule { max_defect: Ratio, disposition: String }
pub struct OutletOffer { id: OfferId, buyer: MarketNodeId, product: ProductSpec, per: MeasurandId,
    curve: QtyPriceCurve, slots: Vec<Slot>, valid: Interval<ForestTime>, windows: ValidityWindows,
    prerequisites: Vec<Prereq>, substitution: Vec<ProductSpec>, payment: PaymentTerms,
    rejection: RejectionRule, source: OfferSource }
pub struct AdmissionWindowCorpus { feed: Digest32, windows: Vec<Interval<ForestTime>>, retrospective: bool }
pub enum OfferSource { Quote(QuoteBookId), Contract(ContractId) }
pub struct QuoteBook { id: QuoteBookId, tenant: TenantId, as_of: ForestTime, offers: Vec<OutletOffer>,
    mill_slots: Vec<(MarketNodeId, DailySlots)>, crews: Vec<(ContractorId, CrewCapacity)>,
    admission: GateRecordId, digest: Digest32 }
// fforest-market::market (stays; shared K2 vocabulary like §19.9 ProductSpec). §16.4 UnitColumn and §18.9 Stage
// read these, so neither fforest-market::regime nor fforest-mill imports fforest-woodflow.
pub struct QtyBand { lo: ExactQty, hi: ExactQty, per: MeasurandId }  // lo ≤ hi; §26 PlanLine, P4 headroom
pub struct FixedOutletPrice { outlet: MarketNodeId, product: ProductSpec, price: Money, per: MeasurandId,
    money: MoneyBasis, feed_band: QtyBand, shocks: Vec<MarketEventRef>, source: ClaimRef } // FMT-OFFER-1
pub enum SystemKind { FellerBuncherSkidder, HarvesterForwarder, Cable, Tethered, InWoodsChipping }
pub struct DurationDist { spec: DistSpec, unit: MeasUnit }
// fforest-market::woodflow (→ fforest-woodflow, M2): imports market and contracts, never the reverse.
pub struct CapacityLedgerId(pub Digest32);   pub struct RoadCandidateId(pub Digest32); // M2; M4 wraps in §20
// Bucking I/O (§17.4): --stems/--from-stdin are P-8 arrays of StemInput; --matrix names a PriceMatrix digest.
pub struct CutStation { height_mm: u32, sed_mm: u16, swept_mm: u16, defect_boundary: bool } // Floor to mm
pub struct StemInput { id: Digest32, species: SpeciesId, draw: u32, weight: Ratio /* tpa × stand acres */,
    stations: Vec<CutStation> }                       // id: LotLineage.stem
pub struct MatrixCell { product: ProductSpec, len_mm: u32, min_sed_mm: u16, price: Money, haul: Money,
    penalty: Money }                                  // netback = price − haul − penalty per PriceMatrix.per
pub struct PriceMatrix { outlet: MarketNodeId, per: MeasurandId, stump_mm: u32, trim_mm: u32, kerf_mm: u32,
    step_mm: u32, cells: Vec<MatrixCell> }
pub struct BuckQuota { outlet: MarketNodeId, product: ProductSpec, cap: ExactQty, per: MeasurandId }
pub struct PatternArc { from: u32, to: u32, dest: Option<(MarketNodeId, u32)> /* matrix cell; None = waste */,
    qty: ExactQty, value: Money }                     // qty includes StemInput.weight
pub struct BuckPattern { stem: Digest32, arcs: Vec<PatternArc>, value: Money } // digest: LotLineage.pattern
pub struct BuckResult { patterns: Vec<BuckPattern>, lower: Money, upper: Money, gap: Ratio,
    duals: Vec<(u32 /* BuckQuota index */, Money)>, regret: Vec<(LotId, Money)> }
pub enum ReconStage { Cruise, Harvester, Deck, Scale, Mill }
pub enum ReconBoundMode { DeterministicEnclosure, ProbabilisticJoint { alpha: Ratio, joint_model: Digest32 },
    DiagnosticThreshold, UnvalidatedComparison }
pub enum ConversionClass { HomogeneousLinear { factor: Ratio }, Affine { slope: Ratio, offset: ExactQty },
    NonlinearEnclosed { param_box: ValidityBox } }
pub struct HopObservation { stage: ReconStage, claim: ClaimRef, measurand: MeasurandId,
    half_width: Option<ExactQty> /* None on unquantified Assertion -> UnvalidatedComparison */,
    mode: ReconBoundMode }
pub enum PhysicalStatus { OnHand(NodeRef), InTransit, Missing, Destroyed }
pub enum TitleStatus { Owner, Buyer, DisputedTitle }
pub enum ReceivableStatus { Expected(Money), Partial { expected: Money, share: Ratio }, Denied, Collected(Money) }
pub enum ImpairmentStatus { None, Allowance(Money), LossRecognized(Money) }
pub struct DisputeLedger { lot: LotId, expected_qty: ExactQty, observed_qty: ExactQty, physical: PhysicalStatus,
    title: TitleStatus, claim_open: bool, receivable: ReceivableStatus, impairment: ImpairmentStatus,
    evidence: Vec<EvidenceRef>, recovery_at: Option<ForestTime> }
pub struct ReconciliationRecord { lot: LotId, hops: Vec<HopObservation>, conversions: Vec<CardId>,
    tickets: Vec<ScaleTicketRef>, gaps: Vec<GapReport>, disputed: ExactQty,
    dispute_ledgers: Vec<DisputeLedger>, anchor: AnchorRef }
pub struct NetbackInputs { node: MarketNodeId, product: ProductSpec, season: SeasonMask, per: MeasurandId,
    mill: Money, stumpage: Money, logging: Money, handling: Money, margin: Money, freight: FreightCard }
    // radius = (mill − stumpage − logging − handling − margin − per-t legs) ÷ per-t·mi legs (§17.6)
pub enum RouteDisposition { Bookable, Conditional { reason: String, ready_at: Option<ForestTime> },
    Unbookable { reason: String } }
pub struct RouteEntry { pub from: UnitId, pub to: MarketNodeId, pub distance: ExactQty,
    pub radius: Option<ExactQty>, pub disposition: RouteDisposition } // woodflow check routes[]
    // m, scale 3: distance = RouteClaim.distance; radius in mi × 1,609.344 exactly, HalfEven once
pub struct PlanCut { unit: UnitId, landing: NodeRef, product: ProductSpec, period: Interval<ForestTime>,
    qty: ExactQty, per: MeasurandId } // woodflow check --plan: P-8 list in CAS, sorted by (unit, product, period)
pub struct LotLineage { stem: Option<Digest32>, pattern: Option<Digest32>, tickets: Vec<ScaleTicketRef>,
    destination: Option<MarketNodeId> }
pub struct Lot { id: LotId, lineage: LotLineage, product: ProductSpec, qty: ExactQty, per: MeasurandId,
    at: NodeRef, degrade: Option<DegradeRuleRef> }
pub enum RejectReason { SpecMismatch, Defect, Stain, QuotaFull, GateClosed }
pub enum CustodyEvent { Move(LotId, NodeRef), Split(LotId, Vec<(LotId, ExactQty)>), Merge(Vec<LotId>, LotId),
    Scale(LotId, ScaleTicketRef), Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, ExactQty),
    Dispute(LotId, ExactQty), Resolve(LotId, EvidenceRef),
    Dispose(LotId, DisposalKind, ForestTime, EvidenceRef) }
pub enum DisposalKind { SalvageSale, PermittedBurnOrLeave, Casualty }
pub enum InventoryStage { Standing, Landing, Yard, MillYard }
pub struct DecayCurve { stain_days: u16, downgrade_days: u16, unmerchantable_days: u16,
    daily_value_loss: Ratio, salvage_floor: Option<ProductSpec> }
pub struct DegradeRule { id: DegradeRuleRef, edition: RuleEditionId, product: ProductSpec, stage: InventoryStage,
    season: SeasonMask, loss: DecayCurve, basis: MeasurandId, evidence: EvidenceClass }
pub struct DegradeClock { rule: DegradeRuleRef, start: ForestTime, cause: EvidenceRef }
pub enum MachineKind { FellerBuncher, Skidder, Harvester, Forwarder, Yarder, Loader, Chipper }
pub enum Solvency { Active, Stressed, Exited }
pub struct LoggingSystemCard { kind: SystemKind, machines: Vec<MachineRate>, cost: CostPriorRef,
    domain: ValidityBox }
pub struct MachineRate { machine: MachineKind, own_per_smh: Money, fuel_gal_per_smh: ExactQty,
    crew_h_per_smh: ExactQty, rm_per_smh: Money, t_per_pmh: CurveRef, util: Ratio }
pub struct ContractorCard { id: ContractorId, systems: Vec<LoggingSystemCard>, pnl: CashModelRef,
    solvency: Solvency, commitments: Vec<ReservationId> }
pub enum ContractorCondition { Exit { contractor: ContractorId, from: ForestTime }, EquipmentLead(DurationDist),
    LabourShortage { factor: Ratio, from: ForestTime }, SeasonalDowntime(SeasonMask),
    PaymentTermStress { net_days_add: u16 } } // §17.5 world conditions; §27.4 MisspecKind::Contractor
pub struct GapReport { lot: LotId, hop: (ReconStage, ReconStage), mode: ReconBoundMode,
    conversion_class: ConversionClass, enclosure: Interval<ExactQty>, bound: ExactQty, observed: ExactQty,
    separating: Option<MeasurementId>, net_voi: Option<ClaimRef> }
pub struct RoadCostCard { from: RoadClass, to: RoadClass, per_km: ClaimRef, fixed: ClaimRef,
    permit_lead: DurationDist, maint_per_km_yr: ClaimRef, domain: ValidityBox }
pub struct RoadAppraisal { segment: EdgeId, from: RoadClass, to: RoadClass, candidate: RoadCandidateId,
    unlocked: Vec<UnitId>, with_road: ClaimRef, without: ClaimRef, cost: ClaimRef, net: ClaimRef,
    period: Interval<ForestTime>, route_sets: (Digest32, Digest32), fixed_policy: PolicyDigest,
    ready_at: ForestTime, pending: Vec<ObligationRef>, index: ScenarioIndexRef }
// DESIGN only until GATE-WOOD-05 admits a Shadow/MVC-2 feed.
pub struct DispatchValidationRun { holdout_windows: Vec<Interval<ForestTime>>, admission: GateRecordId,
    uninspected_holdout: bool }
pub struct DispatchVolumeForecast { pub quotes: QuoteBookId, pub window: Interval<ForestTime>,
    pub cell: Option<(MarketNodeId, ProductClass)> /* None = scored window total */,
    pub band_95: Interval<ExactQty>, pub per: MeasurandId, pub forecast: ForecastId } // registered before window.lo
pub enum DispatchMode { LinearFlowDispatch, TimeExpandedFlow, ResourceConstrainedSchedule, ChokepointDes }
pub struct DispatchAdmissionPredicate { linear_separable: bool, shared_resources_coupled: bool,
    queue_spillback_risk: bool, degrade_in_queue: bool }
pub struct PhysicalReplayReceipt { schedule_digest: Digest32, feasible: bool, violations: Vec<String>,
    omitted_constraints: Vec<String> }
pub struct DispatchReservation { reservation: ReservationId, ledgers: Vec<CapacityLedgerId>,
    quotes: QuoteBookId, window: Interval<ForestTime>, mode: DispatchMode,
    admission: DispatchAdmissionPredicate, replay: Option<PhysicalReplayReceipt> }
```
**Agent view.** §17–§26 fields are Claims in FMT-ENV-1 `data` (INV-ENV-2): `pricing_mode` (`fixed_price` or
`quote_book:<d>`), `routes[]`, `shocks_applied[]`, `unmatched_volume`, `stranded_lots[]` (§17.7), `separability`
(`not_certified` at M1, G-SEP-1); `next_actions` cites registered verbs (`market stress`, `decision voi`).
Before M2, quote/reserve are §29.4 locked names (FFOREST-REF-322); at M2 without a GATE-WOOD-05 pass their
executable paths stay held (FFOREST-REF-162, BD-210). After the pass they run only in Shadow. Real uses
`effect prepare` (§28).

### 17.10 Invariants and guards
- **INV-WOOD-1** Custody moves the same lot or emits a conserving split/merge; mass on the declared basis is
  conserved within measurement bounds.
- **INV-WOOD-2** One ledger per physical capacity; nothing is reserved twice across owners, plans or forms.
- **INV-WOOD-3** Price × quantity needs one basis (unit, moisture, log rule, thickness), else FFOREST-REF-105/107.
- **INV-WOOD-4** Merchantable volume leaves only by accepted delivery, a dated `Dispose` or a degrade rule; excess
  gaps open a `DisputeLedger` separating physical existence, title, contractual claim, receivable recoverability and
  impairment without fabricating physical inventory or suppressing credible loss.
- **INV-WOOD-5** Lump-sum exposes no per-load owner action (B7:202); one stem feeds one pattern per draw.
- **INV-WOOD-6** Every `OutletOffer` and `DispatchReservation` traces to a QuoteBook admitted by GATE-WOOD-05 or to
  a signed contract; no executable offer exists before admission.
- **G-OFFER-1** No code path lets a `MarketObservation` or a world-spec draw fill an `OutletOffer` slot.
- **G-SEP-1** "Jointly optimal" requires a passing every-draw `RowCheckReceipt` (INV-SCHED-8; §16.3 checker, M2)
  at stated fixed prices and no responsive market or cross-unit state (INV-SCHED-7). Under `ExpectedOverR`, the
  feasible independent winner stays optimal with binding rows. `MaxRegret` and `Cvar` need dominance in every
  draw and a fixed benchmark (ADR-SCHED-01, §16.3; tested in `BD-354`). M1 has no checker, so every M1
  `woodflow check` returns `separability: not_certified` and never labels a plan jointly optimal.

### 17.11 Refusals
Every refusal table in this part follows §29.7: a `fix_cmd` the principal cannot run is null, and
`requires_input` names the role.

| Code | Name | Exit | `fix_cmd` or `requires_input` |
|---|---|---|---|
| FFOREST-REF-160 | PerLoadActionUnderLumpSum | 3 | `fforest woodflow contract compare --tract <t> --forms <f>` |
| FFOREST-REF-161 | OfferPrerequisiteUnmet | 3 | quote holder: supply live prerequisite |
| FFOREST-REF-162 | ObservationAsOffer | 3 | `fforest woodflow check --plan <p> --prices fixed --shocks <w>` |
| FFOREST-REF-163 | RouteUnbookable | 3 | planner: supply a lawful open route or wait for the named `ready_at` |
| FFOREST-REF-165 | CustodyNotConserved | 8 | `fforest woodflow reconcile --lot <l>` |
| FFOREST-REF-166 | ReconciliationGap | 4 | `fforest decision voi --card <c> --measurement <m>` (named in the gap) |
| FFOREST-REF-167 | MerchantableVolumeVanishes | 3 | operator: book custody or disposal |
| FFOREST-REF-169 | ContractTermsIncomplete | 3 | drafter: complete terms, cap or drop CostPlus baseline |

Retired, never emitted (App. I keeps each line): 164 → P4 313/327 and P2 214; 168 → P2 210 (edge `domain.region`).

### 17.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest woodflow contract compare` | `--tract <id> --forms <tokens> --world <id>` | M1 |
| `fforest woodflow buck` | `--matrix <id>` with one source below and optional `--compare greedy` | M1 |
| `fforest woodflow check` | `--plan <digest> --prices fixed --shocks <world>` → receipt, `routes[]`, cert | M1 |
| `fforest woodflow reconcile` | `--lot <id>` or `--tract <id>` → gap report | M2 |
| `fforest woodflow road appraise` | `--segment <e> --upgrade-class <a>:<b> --world <w> --index <i> --rate <r>` | M2 |
| `fforest woodflow quote` | `--quote-book <digest> --window <range>` (Shadow) | M2+, post-GATE-WOOD-05 |
| `fforest woodflow reserve` | `--offer <id> --qty <q> --key <id>` (Shadow) | M2+, post-GATE-WOOD-05 |

`--forms` takes comma-separated `lump,pac,delivered,auction,negotiated,long-term,cost-plus`
(`e2e/woodflow_contracts.sh`). Buck sources are `--stems <file>`, `--from-stdin`, or `--from-belief <digest>` (§14).

### 17.13 Gates and kills
- **GATE-WOOD-01 (M1).** 12 stems match exhaustive max (incl. $29 vs $23), 12 contracts match dated cash, 12 custody
  chains close; 12 basis (105), 12 incomplete-term (169), 12 residual (165) negatives refuse. CP(0/36)=8.0% nominal;
  deterministic.
- **GATE-WOOD-02 (M3 [mo 18]), fixed-price separability.** 24 exact instances (12 jointly optimal, 12 binding
  haul/mill row): 12/12 certified, 12/12 flagged, 0 false feasibility. Two 70 t plans sharing 100 t refuse 148; 40+60
  t stay feasible.
- **GATE-WOOD-05 (≥M2 [mo 12]), machinery admission (EC-19).** Evaluates retrospective `AdmissionWindowCorpus`
  completeness/schema on ≥24 dated windows (expiry, daily mill slots, crew capacity, passing 251 & 301–303; MVC-0/1
  recount = 0, App. E), strictly separated from the uninspected prospective holdout. Fail: fixed-price checks only.
- **GATE-WOOD-04 (after GATE-WOOD-05), atomicity.** 3 intents on 2 oversubscribed ledgers (2 opposite order); 6×4 = 24
  Shadow schedules enumerated: 0 double bookings, 0 deadlocks, 24/24 idempotent replays. GATE-EFFECT-01/AUTH-02 extend
  to Real effects and plan lines.
- **GATE-WOOD-03 (after GATE-WOOD-05; conditional on OPEN-WOOD-1, under BD-499, §40.5), dispatch = B4-DISPATCH.**
  Scores prospective `DispatchValidationRun` (24 uninspected dated `QuoteBook` windows: 12 ordinary, 12 stressed, ≥4
  compound) on pre-registered §17.7 `DispatchVolumeForecast` 95% `ForecastRecord`s (`CELL-FCST`). Pass: 24/24
  record-proved quotes, 0 unsupported dispatches, ≥21/24 window-total accepted volumes in their 95% intervals.
  Without GATE-WOOD-05, GATE-WOOD-04/03 close `Verdict::NotApplicable` citing `BD-216` `GateRecordId` (`§36`: `—`).
  *Predicates:*
  **ordinary** = no `MarketEvent`, `crew_avail ≥ 0.90`, `road_blocked_share = 0`; **stressed** = ≥1 shock
  (`MarketEvent`, `road_blocked_share > 0`, or `crew_avail < 0.80`); **compound** = ≥2 shock classes; a window in
  neither stratum (no shock, `crew_avail ∈ [0.80, 0.90)`) is ineligible for the 24;
  **record-proved** = every `OutletOffer` traces by `Digest32` to a GATE-WOOD-05 feed or signed contract with `valid`
  covering quote time (INV-WOOD-6, zero 162); **unsupported** = `DispatchReservation` lacking committed `CELL-EFFECT`
  CAS, exceeding a `CapacityLedgerId`, or citing an expired/unadmitted offer. OC (App. D.6): nominal IID 0.95→0.970,
  0.70→0.042, 0.80→0.264; CP 3/24 = 29.2% (non-IID screen due to serial correlation across windows, never alone a
  mandate ceiling).
- **KILL-WOOD-1 (M3 [month 18]).** Fires if DP bucking moves < $1/t gross value against a fixed sort table on
  held-out FS-1-like worlds. Scale: $1/t × 422,000 t (FS-1 year 1, B4:481–484) ÷ 100,000 ac = $4.22/ac/yr gross,
  against L5's central $3.1/ac/yr after capture (P01:109). Fallback: the sort table, with DP kept as oracle.
- **KILL-WOOD-2 (M2 [month 12]).** Fires when the BT23 prior misses §17.5's 10-K bridge by more than ±25%.
  Fallback: an elicited prior with a wider band, labelled ASSUMED.

### 17.14 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-WOOD-1 | Shadow tenant for MVC-2 quotes, slots, crews and outcomes (lead + §33; M2) | machinery gated |
| OPEN-WOOD-2 | Southern cut-and-haul prior digested (woodflow lead; M1) | ±25% band, never "calibrated"; $0/t breakeven haul margin |
| OPEN-WOOD-3 | evidence of cost-plus practice (woodflow lead; M2) | Sim-only; out of baselines |
| OPEN-WOOD-4 | per-bidder sale-format effect (woodflow lead; M3) | §17.3 counts and Sim bid rule |
| OPEN-WOOD-5 | species × damage × season decay evidence (woodflow + §21; M2) | §17.6 Sim defaults only |
| OPEN-WOOD-6 | road build, upgrade and upkeep cost by class pair (woodflow lead + §13; M2) | ±25%, uncalibrated |

### 17.15 What woodflow does not claim
No calibrated real logging cost, crew availability, solvency or format uplift; no quotes/reservations/dispatch
pre-GATE-WOOD-05; no claim loggers run DP; no dispatch/contract authority (§28) or access beyond §22.5 bundles.

## 18. Mills and conversion (sawmill, kiln worker, OSB, pulp, residues)

Mills are modelled as process and cost cards (`fforest-mill` unlocks M2; T-Outlet pre-M2; kiln physics in M2+
`fforest-fsim-worker` returning reduced surfaces only).

### 18.1 What it owns and decisions served
**Owns:** process cards, validity boxes, capacity triples, feed demand, fibre/moisture balances, residues, cost
curves, operating thresholds, run/idle/close/invest options and mill KPIs. **Decisions** (mill owner in FS-3;
outlets only in FS-1): feed/gate prices, mix/recovery, shifts/curtail/mothball/close, capex, residue contracts.

**Fidelity tiers (DESIGN; EC-05).** T-Outlet reads §33.8 `AnalogMillUniverse` (FMT-MILLU-1) as historical
`ReceiptObservation` demand/receipt envelopes (receiving tonnage, §17.7 pricing), **never** turning receipts into hard
nameplate/practical ceilings (`receipts ≠ capacity`, App. E.2). T-Card (M2) adds stages, `RatedCapacityEnvelope`s
(`CapacityTriple` alias), `CapacityBelief`/`OperatingUtilization` scenarios, economic capacity, costs and residues,
reserving hard engineering ceilings for admitted evidence. T-Physics admits a kiln surface after GATE-MILL-02.
Unverified REPORT bases for §18.5: sawmill 200 MMBF at $500/MBF, $10m residues, $98m cost, 180 BF/green t (E218,
E239); treating 100 MMBF at $58m revenue and $56m cost (E222–E223); OSB 650 MMSF × 0.90 × $280/MSF, 1.3 green
t/MSF, $19.9m EBITDA (E225–E226); pulp 600k ADMT at $750 less $560/ADMT, 4.5 green t/ADMT (E227–E228). Implied log
costs: ~$45/green t sawmill vs $40 OSB/pulp (MOR_CASE:470).

### 18.2 Verdicts on method
Choices and alternatives are in §18.8.

### 18.3 Process cards by mill type (T-Card)
A card is a stage graph: a DAG for mechanical/drying chains, or a process network permitting an encapsulated
fixed-point `RecycleLoop` or explicit time-expanded recycle edges for chemical recovery loops (kraft white-liquor and
lime cycles, EPA 2020/2016 recovery reviews). Internal recycles count as neither new feedstock nor external revenue.
Each stage carries a factor (yield on a declared basis), a `RatedCapacityEnvelope` (`CapacityTriple` alias; §19.9),
a residence time (log yard, kiln, chip pile), energy and labour draws and the residue lots it emits.

| Mill | Stage graph (owner §) | Binding candidates / exposures |
|---|---|---|
| Softwood sawmill | scale, sort, debark, scan, saw, edge/trim, kiln, plane, grade (§7) | saw line, kilns / lumber |
| Hardwood sawmill | grade sawing; pallet and tie cants (§7) | grader, kiln, green sort / grade mix, export |
| Treating | condition, treat to retention/penetration, QA, redry (§8) | cylinder, redry / inventory (E224) |
| Poles, ties, specialty | sort to spec, peel or saw, treat (§8) | spec-grade supply / customer concentration |
| OSB | debark, strand, dry, resin and wax, form, press, trim (§9) | dryers, press / panel price, resin, energy |
| Plywood, LVL | peel, dry veneer, glue, press (§9) | veneer-grade logs, press / grade logs |
| MDF, particleboard | refine or flake residues, resin, press (§9) | refiner, dryer / resin, residue price |
| Glulam, I-joist, CLT | grade lamstock, finger-joint, press, fabricate (§9) | lamstock, press / adoption |
| Kraft pulp | chip, digest, bleach, recovery boiler, causticize, dry (§10) | digester, boiler / pulp, chemicals |
| Mechanical, recycled | grind or refine; repulp, screen, de-ink (§10) | power, contamination / power, collection |

- **Furnish flexibility** (owner §9) is the card's substitution set: species and diameter bands (sawmill),
  roundwood only (OSB), chips vs roundwood and hardwood/softwood mix (pulp), residues and recycled wood (MDF, PB).
  Feed outside it refuses 210 (INV-MILL-2).
- **Paper, tissue, containerboard, converting** appear only as `FibreDemandCard`s: fibre by type per tonne,
  recovered-for-virgin substitution limits, operating-rate drivers. A grade or furnish conversion (owner §10) is a
  capital candidate with a stage-graph diff, cost and ramp, never a free parameter.
- **Substitutes** (composite decking, concrete, steel, plastics; owner §8, §9) are installed-cost and spec curves
  on the §19 demand driver; mass-timber demand risk is a B3 `Adoption` scenario.
- **Better operator, same asset** (owner §7) is the KPI difference between two cards on identical feed draws
  (recovery, OEE, kiln yield, downgrade, kWh/MBF; E240), credited only where the binding stage allows (INV-MILL-3).
- **Binding stage:** per draw, the stage with the highest need ÷ practical capacity binds; output is the least stage
  capacity in output units. KA (DESIGN, DERIVATION): sawmill recovery 180 → 190 BF/t on 1.111m green t gives 211.1
  MMBF, but kilns hold 205, so 5,000 MBF ($2.5m at $500/MBF) is credited, not E220's $5.56m; more refuses 174.

### 18.4 Whole-tree fibre balance and residues (owner §11)
- **Balance (INV-MILL-1).** Conservation follows `ControlVolumeKind` on the same boundary, species and lot, never on
  log scale, BF yield or assumed moisture (E217, E234; 106/109).
  - *Mechanical/drying* (`MechanicalDrying`: sawmill, kiln, chipping, OSB/panel): close wood dry solids and water
    separately with zero reaction sources, `m_d = m_g(1 − w_wet) = m_g/(1 + w_dry)` (B4:327–329); evaporated water,
    residues and nonwood additives (resin, wax, preservatives) stay in explicit ledgers.
  - *Reactive* (`ReactiveStoichiometric`: kraft recovery boiler, causticizing, combustion): burning organics converts
    C to CO₂ and forms water, so dry solids and water do not separately conserve (cellulose KA, `r6_P3B_checks.py`:
    C6H10O5 + 6 O2 → 6 CO2 + 5 H2O, 162+192 = 264+90 = 354 g; C/H/O conserved, dry −162 g, water +90 g). Close
    **total mass**, **conserved elements** (`C, H, O, Na, S, Ca`, ash/smelt) with `StoichSource` (air, water,
    chemicals, flue gases, smelt, emissions, recycles; EPA 2020/2016) and `EnergyBalance`. Optional `ChemKernelPort`
    hooks FrankenChemistry/FrankenSim without gating readiness.
- **Dispositions & impacts (EC-08; G-RESIDUE-1).** Separate unique `PhysicalDisposition` (`SoldExternal`,
  `InternalRecoveryBoiler`, `InternalFuelBurn`, `Disposal`, `Stored`) per lot from counterfactual
  `EconomicImpactVector` (receipts, avoided purchases/disposal, haul/processing, emissions, subsidies), each carrying
  a unique `service_id` and baseline. Internal transfers cancel on consolidation. `G-RESIDUE-1` forbids double
  physical fate or duplicate `service_id` ($10 avoided fuel + $10 internal energy → 172), while allowing distinct
  coexisting effects: sawdust $20 sale + $5 avoided disposal − $3 haul = $22; kraft black liquor chemistry ($6) +
  energy ($10 → $16; EPA 2020/2016; `r6_P3B_checks.py`).
- **Outlet stability:** each outlet carries a haul limit by residue type, a contract term and an `OutletRisk` world
  condition (closure, curtailment, new competitor; E229, E238). EIA-63C reports monthly only for pellet plants of
  ≥ 10,000 t/yr, and "No single free mill database exists" (E262).
- **Forest coupling:** a pulp, panel or pellet closure reroutes stems and residues and can remove the outlet that
  makes thinning pay, lowering later sawtimber quality (E229, E238, E202). In FS-1 it is a B3
  `MarketStructure(MarketEvent)` with plan trigger "pulp outlet lost within haul range → defer thinnings" (IW-05).
- **Emerging outlets** (pellets, biomass power, biochar) are cards with feedstock competition, delivered cost,
  contract and subsidy terms; no outlet is assumed to add value and no residues are interchangeable (owner §11).

### 18.5 Cost curves and operating leverage (owner §15)
A cost-curve card separates fixed cash cost, variable cost per unit, maintenance and growth capex, working capital,
taxes and financing, in $/MBF, $/MSF at stated thickness, $/ADMT or $/green t (E234); Doyle, Scribner and
International ¼" reconcile through §8 bases, and overrun is a scale artefact, not efficiency (E217, E191).
Thresholds (E235) are computed prices per unit: **cash contribution** (avoidable variable cost), **sustaining**
(adds maintenance and recurring fixed cost) and **replacement return** (adds replacement capital at a required
return). Leverage on one draw, EBITDA $m exact from §18.1's bases (E239, DERIVATION; GATE-MILL-01's home): price =
product revenue −20% (sawmill: −$100/MBF at $500); log = +$10/green t of feed (treating: per MBF untreated); residue
= loss of every external residue outlet plus disposal:

| Card | Base | Price | Log | Residue |
|---|---|---|---|---|
| Sawmill | 12 | −8 | 8/9 ≈ 0.888889 (1.111m t) | 0 (−$10m revenue, −$2m disposal) |
| Treating | 2 | −9.6 | 1 | 2 (no external residue) |
| OSB | 19.9 | −12.86 | 12.295 (760,500 t) | 19.9 (residues burned) |
| Pulp | 114 | 24 | 87 (2.7m t) | 114 (black liquor internal) |

A recovery gain counts only where kilns, planer and freight have headroom on that draw; otherwise it just moves the
bottleneck (owner §15, cost shifting vs improvement; INV-MILL-3). Internal logs in integrated worlds are valued at
reported transfer cost and at market or opportunity cost (`InternalTransferValuation`); the gap is §25.3's
class 3 (E237).

### 18.6 Investment, expansion, curtailment and closure (owner §16)
- **Option card (E236).** For each dated state (run/idle/closed, stock and restart lag), maximize the sum of
  transition cash and discounted next-state value over feasible actions,
  `V_t(s)=max_a[C_t(s,a)+d(t,t+Δa)E[V_{t+Δa}(s')]]` with positive action duration. A switch charges the dated
  mothball or restart cost and advances time. Closed is absorbing with one settlement net of exit and remediation.
  Idle accrues preservation, labour and deterioration. Restart observes ramp and requalification. Report price
  brackets where action ordering changes and the increment over the best lawful fixed action (§20.9; 189 for plugs).
  KA (DESIGN, DERIVATION): d = 1/1.1; contribution $12m or −$8m (0.5 each, iid); idle −$3m/yr, mothball −$1m,
  restart −$2m, close +$5m; at t=2 run $60m, idle $58m, closed $0. Running at t=0 in a low year: run $44.40m, idle
  $47.94m, close $5.00m, so idle; varying the low-state contribution at both `t=0,1` flips at `−859/176 ≈ −$4.88m`
  (`t=0`-only with `t=1` fixed at `−$8m` flips at `−49/11 ≈ −$4.45m`).
- **Investment & siting:** greenfield, brownfield, debottleneck, modernize and acquisition are staged §20
  `CapitalCandidate`s with ramp, permit lead [U], construction-risk draw and scale (OPEN-MILL-4). Score §19 basket
  fibre, rivals, outlets, labour, utilities, freight, permits and incentives. Stress uncalibrated capacity feedback.
- **Maintenance & PP&E.** Normalize sustaining capex to reliability/recovery and state the rebuild/outage rule.
  Deferred maintenance flags §25.3 QoE. Impairment or re-life stays in forestry until FA supersedes schedules.
  Rehearse impairments before posting above agent ceilings (§25).

### 18.7 The kiln stage
- **Empirical envelope (DESIGN).** Inside an admitted constant-setting card, use dry-basis MC percent and Eq. 4-5
  EMC (§32.5). `M(t)=Me+(M0−Me)e^(−t/τ)`; for M0>target>Me, `t=τ ln((M0−Me)/(target−Me))`.
  Return zero if already at target and Indeterminate if unreachable or inputs are missing. Apply the card's energy
  intercept and slope per dry-basis MC point and its downgrade band. No borrowed kinetics outside the box (210).
  **Synthetic KAT**: loblolly, 38 mm, 82.2 °C, RH 0.55, Me=7.1158%, M0=90%, target=15%,
  ASSUMED τ=18 h gives 42.35 h. Production card inputs remain OPEN-MILL-1.
- **Worker.** The §32.8 worker requires a single explicit §32.5 Eq. 4-5 adapter or GAB closure; propagate P5A's
  FFOREST-REF-535 for an undeclared closure. Admit its reduced surface only after GATE-MILL-02 and in domain.
  Rebind wear and fouling state with receipts; clear-wood strength is no grade allowable.

### 18.8 Decisions
- **ADR-MILL-01 — Use outlet cards until the M2 mill unlock.** *Why:* FS-1's owner sells standing timber and sees a
  mill only as an outlet with a price, a feed band and closure risk (B4). Outlet cards carry exactly that from §33.8,
  and process cards arrive at M2, when FS-3 needs mill internals.
  *Rejected:* Early full twins spend the wedge on no FS-1 decision. Saw-line twins need recovery data no public
  source has.
- **ADR-MILL-02 — Use four-layer cards, validity boxes and a `RatedCapacityEnvelope`.** *Why:* Test work, attested
  factors, caps and the modelling route carry different evidence classes (E221), so layers show where each number came
  from. The box refuses extrapolation; `RatedCapacityEnvelope` (`CapacityTriple` alias) binds one `CapacityBasis`
  (product/mix/time/availability) separating rated nameplate reference, practical throughput, economic margin step
  and verified `physical_max` without treating a nominal rating as an absolute ceiling across changed conditions.
  *Rejected:* Maximizing BF recovery ignores product value. Extrapolation drops the evidence boundary (210). Treating
  historical receipts as hard nameplate capacity erases real spare capacity (EC-05).
- **ADR-MILL-03 — Use margin for dispatch and full cash for asset choices.** *Why:* One more load pays if price
  covers avoidable variable cost, but keeping or building a mill must also cover fixed cost, sustaining capex and
  capital. One basis for both gets one decision wrong.
  *Rejected:* Average cost charges fixed cost to marginal loads and hides capex in dispatch (175).
- **ADR-MILL-04 — Control-volume conservation and non-duplicate residue economics.** *Why:* Mechanical/drying stages
  conserve wood dry solids and water separately, while reactive boilers/causticizers convert species while conserving
  total mass, elements (`C, H, O, Na, S, Ca`) and energy; zero-source dry/water closure fails physical combustion
  (`r6_P3B_checks.py`). Validated recycle loops prevent internal streams from fabricating feedstock or revenue.
  *Rejected:* Board-foot yields cannot close mass (173). Non-reactive dry/water closure on kraft boilers fails,
  because combustion converts species. Duplicate service credits count one residue's revenue twice (172).
- **ADR-MILL-05 — Gate kiln worker surfaces on GATE-MILL-02.** *Why:* The §18.7 envelope serves every pre-gate study
  inside its tested box. A reduced physics surface earns trust only after held-out charges confirm it on one domain.
  *Rejected:* Ungated surfaces have no held-out evidence (176). Reduced surfaces have no control validation.
- **ADR-MILL-06 — Project downstream mills as fibre-demand cards.** *Why:* To a supplier, paper, tissue and
  containerboard matter as fibre demand by type, substitution limits and operating rate. The card carries those;
  grade conversions stay capital candidates.
  *Rejected:* Full converting twins add stages no FrankenForestry decision reads.
- **ADR-MILL-07 — Carry reported and opportunity transfer values.** *Why:* An integrated firm can sell logs to its
  own mill below market, so the mill looks profitable while the forest underearns (E237). Both values show the gap,
  which §25.3 class 3 flags.
  *Rejected:* Reported-only books omit the foregone sale and hide an uneconomic mill.

### 18.9 Types and interfaces (DESIGN)
Persisted cards: `MillProcessCard`, `CostCurveCard`, `MillOptionCard`, `FibreBalance`, `EmpiricalKilnEnvelope`
and `KilnSurface` (FMT-MILLCARD-1):
```rust
// fforest-mill (M2). Pre-M2: MillOutlet in fforest-market::market (nodes from §33.8 FMT-MILLU-1).
pub enum MillKind { SoftwoodSawmill, HardwoodSawmill, Treating, Specialty, Osb, PlywoodLvl, MdfPb, Ewp,
    KraftPulp, MechRecycledPulp }
pub enum OutletRisk { Closure, Curtailment, NewCompetitor } // world condition on residue/feed outlets (§18.4)
pub struct SubstitutionSet { species: Vec<SpeciesId>, diameter_mm: Interval<ExactQty>, allow_chips: bool }
pub struct AttestedFactor { name: String, claim: ClaimRef, attested_by: EvidenceRef }
pub struct CapOrCorrection { name: String, value: ClaimRef, reason: String }
pub enum ResourceKind { PowerKwh, GasMmbtu, LabourHr, ChemKg }
pub enum ResidueKind { Chip, Sawdust, Shaving, Bark, BlackLiquor }
pub enum Driver { FeedQty, OutputQty, KilnMcPoint, ShiftHour, ResinKg }
pub struct Ledger<T> { inputs: Vec<(LotId, T)>, outputs: Vec<(LotId, T)>, delta_stock: T }
pub struct MillOutlet { node: MarketNodeId, feed: Vec<FeedDemand>, pricing: OutletPricing, state: MillState }
pub enum OutletPricing { Fixed(Vec<FixedOutletPrice>), Quotes(QuoteBookId) }
pub struct FeedDemand { product: ProductSpec, per: MeasurandId, band: QtyBand, window: Interval<ForestTime> }
pub enum MillState { Running { shifts: u8 }, Curtailed { shifts: u8, since: ForestTime },
    Idle { since: ForestTime }, Closed { at: ForestTime } }
pub struct MillProcessCard { id: CardId, kind: MillKind, stages: Vec<Stage>, edges: Vec<(StageId, StageId)>,
    recycles: Vec<RecycleLoop>, domain: ValidityBox, layers: CardLayers, furnish: SubstitutionSet,
    kpis: Vec<KpiDef>, freight: Vec<FreightCard> /* §17.9 */, requirements: Vec<RequirementRef>, digest: Digest32 }
pub struct RecycleLoop { id: String, stages: Vec<StageId>, fixed_point_tol: Option<ExactQty>, time_expanded: bool }
pub struct ChemKernelPort { version: String, solver: Option<String>, digest: Digest32 }
pub enum Element { C, H, O, Na, S, Ca, Ash }
pub struct StoichSource { species: String, delta_mass: ExactQty, per: MeasurandId }
pub enum ControlVolumeKind { MechanicalDrying,
    ReactiveStoichiometric { elements: Vec<Element>, stoich: Vec<StoichSource>, port: Option<ChemKernelPort> } }
pub struct EnergyBalance { inputs: Vec<(String, ExactQty)>, outputs: Vec<(String, ExactQty)>,
    loss: ExactQty, per: MeasurandId }
pub struct CardLayers { test_work: Vec<EvidenceRef>, factors: Vec<AttestedFactor>,
    caps: Vec<CapOrCorrection>, route: ModellingDecisionRef }
pub enum StageOp { Scale, Sort, Debark, Saw, EdgeTrim, Kiln, Plane, Treat, Strand, Press, Digest, Boiler, Dry,
    Scan, Grade, Condition, Qa, Blend, Form, Trim, Chip, Bleach, Causticize } // §18.3 graphs; Blend: resin, wax
pub struct StageFactor { out_per_in: ClaimRef, in_basis: MeasurandId, out_basis: MeasurandId }
pub struct ResourceDraw { kind: ResourceKind, per_unit: ClaimRef }
pub struct ResidueSpec { kind: ResidueKind, dry_share: Ratio }
pub struct Stage { id: StageId, op: StageOp, factor: StageFactor, capacity: RatedCapacityEnvelope,
    residence: Option<DurationDist>, draws: Vec<ResourceDraw>, residues: Vec<ResidueSpec> }
pub struct FibreDemandCard { output: ClaimRef, period: Interval<ForestTime>, feed: Vec<FeedDemand> }
pub struct FibreBalance { boundary: BoundaryId, control_volume: ControlVolumeKind, dry_solids: Ledger<ExactQty>,
    water: Ledger<ExactQty>, additives: Ledger<ExactQty>, total_mass: Ledger<ExactQty>,
    elements: Vec<(Element, Ledger<ExactQty>)>, energy: Option<EnergyBalance>,
    residues: Vec<EconomicImpactVector> }
pub enum PhysicalDisposition { SoldExternal(OutletRef), InternalRecoveryBoiler, InternalFuelBurn(EnergyRef),
    Disposal(ObligationRef), Stored(NodeRef) }
pub type ResidueDisposition = PhysicalDisposition; // compatibility alias (EC-08)
pub enum ImpactKind { ExternalReceipt, AvoidedPurchase, AvoidedDisposal, ProcessingOrHaulCost,
    EmissionsLiability, ConditionalSubsidy }
pub struct EconomicImpactLine { service_id: String, kind: ImpactKind, baseline: String, amount: Money,
    evidence: EvidenceRef }
pub struct EconomicImpactVector { lot: LotId, fate: PhysicalDisposition, lines: Vec<EconomicImpactLine> }
pub struct CostCurveCard { card: CardId, period: Interval<ForestTime>, fixed_cash: Money,
    variable: Vec<(Driver, Money)>, maintenance_capex: Money, growth_capex: Money, working_capital: WcModelRef,
    per: MeasurandId, money: MoneyBasis, internal_transfer: Option<InternalTransferValuation> }
pub struct InternalTransferValuation { reported_cost: ClaimRef, market: ClaimRef, opportunity: Option<ClaimRef> }
pub struct OperatingThresholds { per: MeasurandId, contribution: Money, sustaining: Money, replacement: Money }
pub struct IdleTerms { pres_yr: Money, labour_yr: Money, det_yr: Money, mothball: Money, max_mo: u16,
    evidence: IdleEvidence }
pub struct IdleEvidence { pres: Option<EvidenceClass>, labour: Option<EvidenceClass>, det: Option<EvidenceClass>,
    restart: Option<EvidenceClass> } // INV-MILL-4; zero pres_yr or a missing class refuses 177
pub struct RestartTerms { capex: Money, ramp_mo: u16, requal_mo: u16 }
pub struct CloseTerms { salvage: Money, land_net: Money, severance: Money, remediation: Money, exit_cost: Money }
pub struct MillOptionCard { card: CardId, run: CashPathRef, idle: IdleTerms, close: CloseTerms,
    restart: RestartTerms, process: PriceProcess }
pub enum SorptionClosure { HailwoodHorrobinEq4_5 /* P5A §32.5 */, Gab /* fs-thermochem */ }
pub struct EmpiricalKilnEnvelope { species: SpeciesId, thickness_mm: ExactQty, schedule: ScheduleId,
    tau_h: ClaimRef, energy_base: ClaimRef, energy_per_mc_pp: ClaimRef, downgrade_band: ClaimRef,
    final_temp_c: ExactQty, final_rh: Ratio, valid: ValidityBox, source: ClaimRef }
pub struct KilnSurface { domain: ValidityBox, closure: SorptionClosure, surface: SurfaceRef, gate: GateRecordId }
```
**Agent view.** `mill card check` returns binding stage, triple and out-of-box flags (nearest in-box card);
`mill option compare` returns values, cash lines and flip price. Sim only (§18.15).

### 18.10 Invariants and guards
- **INV-MILL-1** Conservation matches `ControlVolumeKind`: `MechanicalDrying` closes wood dry solids, water and
  nonwood additives within §17.7 enclosure bounds (0 on exact Sim fixtures); `ReactiveStoichiometric` closes total
  mass and conserved elements with an explicit `StoichSource` vector and `EnergyBalance` (internal recycles add zero
  net feedstock or revenue). Never close via a log scale or BF yield (106/109; open → 173).
- **INV-MILL-2** A card never extrapolates: outside its validity box or furnish set it refuses with P2's
  FFOREST-REF-210 (§7), naming the edge.
- **INV-MILL-3** A recovery or throughput gain is credited only up to the next binding stage's headroom on the
  same draw.
- **INV-MILL-4** `Value_idle` includes preservation, retained labour, restart and deterioration, each with an
  evidence class.
- **INV-MILL-5** Every `RatedCapacityEnvelope` (`CapacityTriple` alias) pins one product/mix/time/availability
  `CapacityBasis`. Under identical basis conditions, `rated_nameplate ≥ practical` and `practical ≥ economic` once a
  T-Card sets it; exceeding a nominal `rated_nameplate` under a declared alternate condition is lawful only inside a
  verified `physical_max` feasible envelope (`physical_max ≥ practical ≥ economic`). Mismatched basis or envelope
  violations refuse `FFOREST-REF-171`; dispatch and asset decisions keep separate cost bases (`175`).
- **G-RESIDUE-1** Each residue lot takes one `PhysicalDisposition`, and no economic `service_id` is credited twice in
  `EconomicImpactVector` (172; internal transfers cancel on consolidation; distinct coexisting impacts are permitted).

### 18.11 Refusals

| Code | Name | Exit | `fix_cmd` or `requires_input` |
|---|---|---|---|
| FFOREST-REF-171 | CapacityTripleInvalid | 3 | `fforest mill card check --card <c>` |
| FFOREST-REF-172 | ResidueDoubleCounted | 3 | `fforest mill balance --chain <c> --boundary <b>` |
| FFOREST-REF-173 | FibreBalanceOpen | 8 | `fforest mill balance --chain <c> --boundary <b>` |
| FFOREST-REF-174 | GainBeyondBindingStage | 3 | `fforest mill card check --card <c>` |
| FFOREST-REF-175 | WrongCostBasis | 3 | analyst: select margin or full cash |
| FFOREST-REF-176 | KilnSurfaceUngated | 3 | mill lead: gated surface or §18.7 |
| FFOREST-REF-177 | IdleValuedCostless | 3 | `fforest mill option compare --mill <m> --states run,idle,close` |

Retired: 170 → P2 210 (edge `domain.furnish`).

### 18.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest mill outlet show` | `--node --world` (T-Outlet: fixed price, feed band, shocks) | M1 |
| `fforest mill card check` | `--card <id>`; optional `--feed <lot-dist> --draw <id>` | M2 |
| `fforest mill card list` | `--kind <k>`: card, chain and boundary ids for the other mill verbs (Sim) | M2 |
| `fforest mill balance` | `--chain <id> --boundary <id>` | M2 |
| `fforest mill curve` | `--card <id> --sensitivity price,log,residue,recovery` | M2 |
| `fforest mill option compare` | `--mill <id> --states run,idle,close` | M2 |
| `fforest mill kiln run` | `--charge <id> --closure hh\|gab` plus §29 async job flags | M3 |

### 18.13 Gates and kills
- **GATE-MILL-01 (M2).** Reproduce §18.5's 16 EBITDA cells exactly, §18.3's binding-stage credit and §18.6's
  option KA. Check §18.7's 42.35 h and 535 for missing closure. Three plants each
  for duplicate residues (172), uncarded BF conversion (106), out-of-domain (210) and cost-basis mix (175) refuse.
- **GATE-MILL-02 (M3 [month 18], after OPEN-MILL-1), kiln = B4-KILN (B4:456).** One species × thickness × schedule
  domain, 20 held-out charges. Pass ≥ 17/20 final moisture within ±2 pp on the stated basis, mass closure 20/20,
  time to target reported against the empirical card. OC (DERIVATION, App. D.6): a surface within tolerance on 95%
  of charges passes 0.984, one at 0.65 passes 0.044; the CP bound at 3/20 is 34.4%. A pass admits one surface to
  one domain and certifies nothing about control.
- **GATE-MILL-03 (M2).** Sawmill-to-pulp drying and OSB resin addition close `MechanicalDrying` dry solids, water
  and additives; cellulose combustion (C6H10O5 + 6 O2 → 6 CO2 + 5 H2O, 354 g, C/H/O conserved) and black-liquor
  recovery + causticizing recycle (Na/S/Ca conserved, recycle zero feedstock/revenue) close `ReactiveStoichiometric`
  mass, elements and energy on §18.4 boundaries (non-reactive closure on reactive nodes refuses 173). All 12 planted
  duplicate `service_id` credits refuse 172 while multi-effect `EconomicImpactVector`s pass.
- **KILL-MILL-1 (M3 [month 18]).** GATE-MILL-02 fails or no held-out charges exist by M3. Fallback: the empirical
  envelope stays the only kiln model and the worker study is archived.
- **KILL-MILL-2 (M3 [month 18]).** No FS-3 card is bounded by public evidence (filings, FRS/ECHO, EIA, TPO
  aggregates; E262, E265, E277). Fallback: synthetic analog mills, and no statement about a named mill.

### 18.14 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-MILL-1 | held-out kiln charges for one domain (mill lead + §32; M3) | empirical envelope only |
| OPEN-MILL-2 | Eq. 4-5 or GAB worker adapter (mill + §32; M2) | undeclared: FFOREST-REF-535 |
| OPEN-MILL-3 | FS-3 capacity evidence (mill + §33; M3) | §33.8 FMT-MILLU-1 (OPEN-DATA-10) |
| OPEN-MILL-4 | minimum efficient scale, permitting time by type (mill lead; M4) | [U] parameter; no siting claim |

### 18.15 What mills do not claim
No real mill margin, recovery, capacity, slots or cost (E197); no kiln control/energy claims; no converting model
beyond fibre demand; no siting market-power claims (§19).

## 19. Wood-basket markets and price observation

A wood basket is a time-varying network of lawful product-specific routes (`fforest-market::market`, processes in
`market::process`, forecasts in §10 `fforest-ledger::forecast_registry`).

### 19.1 What it owns and decisions served
**Owns:** basket nodes/graph; Layer-1 prices/observations; Layer-2 uncalibrated response families (Layer 3 later);
vintaged price streams and basis bridges; demand/channel cards; trade measures; price processes; §10 forecast keys.
**Decisions:** timing, lotting/reserves, routing under shocks, siting feedback (§18), contracts, forecast tracking.

| Quantity | Value | Anchor |
|---|---|---|
| CVD, 2024 POR | West Fraser 15.31, Resolute 12.42, others 14.11% | E290–E291 |
| AD, 2024 POR | Canfor 17.00, West Fraser 4.71, Resolute 13.13, others 10.64% | E290–E291 |

### 19.2 Verdicts on method
Choices and alternatives are in §19.8.

### 19.3 The basket network and why it is not identified
- **Nodes (EC-05, EC-07).** Main reads promoted FMT-MILLU-1 digests of §33.8 S0 DTOs; `fforest-market::market`
  projects `From<&AnalogMillNode>` and events, keeping S0/V free of K types. It copies `haul_cell`, `opened_at`,
  `facility_group` and `residue_outlets` (`ResidueOutletRef`), binds `receipts`/`receipt_year`/`receipt_class` as
  historical `ReceiptObservation` (receiving tonnage, never rescaled) and verified `capacity`/`capacity_class` as
  `RatedCapacityEnvelope` (else `None`); each `AnalogFringe` becomes a `FringeResidual` (`remainder`, `facilities`,
  `cap`; lost mass 271). Since `throughput ≈ available_capacity × utilization`, receipts constrain a historical
  episode (vintage, inventory delta) and **never** set hard future `rated_nameplate = practical` ceilings erasing
  spare capacity; capacity enters as `CapacityBelief` (`OperatingUtilization` bands or admitted
  `RatedCapacityEnvelope`; identical 100k t receipts at 50% vs 95% utilization keep distinct closure headroom;
  scenarios span regional totals and shares). Events map Close/Open/Curtail onto `MarketEvent` (Resume ends the open
  `Curtailment` span) and `at`/`document`/`available`/`revision`+`supersedes`/`evidence` onto the §8 quad-temporal
  `EventClock`: `as_known_at` filters `available_at` first (Jan 1 eff / Feb 1 doc hidden on Jan 15 replay),
  `effective_at` applies change after eligibility, `notice_days` is display only, and same-date revisions stay
  distinct. Nodes carry no slot/price (§17.7).
- **Outlet concentration & fringe bounds (EC-23):** per product and unit, `HHI = 10,000·Σsᵢ²` over reachable capacity
  (`capacity_basis: practical` M0–M1, `economic` M2), or over receipts labelled `share_basis: receipts` (a
  throughput share, not a capacity claim) unless every reachable node has a verified envelope. On the promoted,
  perturbed `mill_universe_2county` digest pulp
  is 10k and sawlog `10⁴(a²+b²)/(a+b)²` for its aliases a, b: §33.11 factors in `[0.85, 1.15]` bound it to
  `[5,000, 5,112.5]` (5k only if a = b; `r6_P3B_checks.py`), 10k on closure. Never let §33.8's 5-outlet truncation
  define the market: record `FringeResidual` (retained vs remainder mass by product/cell), group shared facilities
  (`facility_group`) and emit `HhiBounds` (unperturbed K2 unit frame 5×100 + 3×50 fringe → true `1,360.95` in
  `[1,183.43, 1,479.29]` vs truncated `2,000`). Escalate only if fringe flips choice.
- **Clearing.** M1 `PartialEq` scans one supply and one demand curve (linear, strictly increasing quantity
  knots, no haul arcs). Return the first crossing, least q on overlap, or `NoTrade{[D(0),S(0)]}` if S(0)>D(0).
  If D>S at q_max = min(last supply q, last demand q), return `CapacityBound` and [S(q_max),D(q_max)].
  Use exact rationals until persistence, then HalfEven to quantity and price-unit scales (§8.4). With D=40−0.2q,
  S=10+0.1q vs 19+0.01q both clear at (100,20). Lower D by 4. Exact pairs are (260/3,56/3) and (1700/21,416/21),
  $8/7 per t apart. At quantity scale 3 and USD cents persist (86.667,18.67), (80.952,19.81).
- **Network clearing.** `MinCostWelfare` (M2, `fnx-algorithms =0.4.1`, shared with §17 dispatch under §30.6 FF-NX-00;
  scope check covers `fforest-market::market` and gated `woodflow`) slices curves into `qty_step` midpoint blocks
  (i64 minor units, HalfEven), adds a zero-cost bypass and solves min-cost flow on `ask+haul−bid`. Demand-side
  prices bracket first rejected to last accepted bid. KAT: `S=10+0.1Q`, `D₁=40−0.2q₁` (haul 0), `D₂=30−0.1q₂`
  (haul `5`) → `p=22, q₁=90, q₂=30`; 1-t blocks give `90/30`, node-1 band `[21.9,22.1]`; when every bid is below
  every ask, **traded flow is zero** (bypass carries untraded supply).

### 19.4 Price streams and their roles
Stream roles, observation definitions, licence ceilings and tiers are §10.4's and Appendix E.4/F.2's. With TTPT alone,
forecasts target the reported mean `Σ q_i p_i / Σ q_i` over the actual reporting support, including sale-mix changes
(B4:363–365); a tract price is not a TTPT forecast (INV-MKT-1), and the product list is OPEN-MKT-1. Outcomes resolve
from hashed first-publication snapshots; a TTPT or LDAF revision is its own restated event (P5B's 270), never an
overwrite or a re-score (P2 ADR-FCST-03; P5B ADR-DATA-04). Missing prices stay missing, and inactive and unknown
mill states stay distinct; no stream is an offer (G-OFFER-1). Validation-only LDAF refuses at §19.11's calibration
input check. Licensed series stay excluded (ADR-MKT-05); TPO distances are OPEN-MKT-3.

### 19.5 End markets, customers and channels
- **Demand & channels:** `DemandDriverCard` covers housing, R&R, nonres, furniture, packaging, infra, tissue and
  paper with explicit `Denominator` (missing → FFOREST-REF-107). Channels (direct, wholesale, dealer, big-box,
  component, broker) carry lead time, inventory, credit and rebates; bullwhip is an order-up-to world condition.
  Qualify on species, grade, appearance, structure, moisture, treatment, certification and reliability.
  Requalification delays switching from a mothballed mill (E236); end markets reach FS-1 via outlet prices.

### 19.6 Pricing, benchmarks and hedging
| Stage | Formation | Benchmark (§33.4 tiers) | Bridge adjustments |
|---|---|---|---|
| Stumpage | auction, negotiated | TTPT, LDAF weighted means | mix, access, form, date |
| Delivered logs | negotiated; post-GATE-WOOD-05 quotes | none free | haul, cut, rejection, quota |
| Lumber | spot, index | PPI WPU0811 (paid T4 banned) | species, grade, freight, rebates |
| Panels, EWP, pulp, paper | negotiated, index | paid T4 banned | thickness/grade, freight, rebates |

`BasisBridge` maps published prices to realized exposure via declared `AdjKind` adjustments (unbridged headline →
FFOREST-REF-182). Pass-through uses §17.9 `PriceFormula`. Test cost/price squeeze on one §18.5 draw. Until M4
use contract protection, inventory or integration. Earlier financial hedges refuse FFOREST-REF-184.

### 19.7 Cycles, international competition and structural change (owner §17)
- **Price processes (EC-21).** Set Δt in years, `κ = ln(2)/half_life` and ε standard Normal. `MeanReverting` types
  `OuAnchor`: `LongRunLogMedian(m)` pulls `log(p/p_ref)` to `log(m/p_ref)` (stationary arithmetic mean
  `m·exp(σ²/(4κ))`: at `$21.50`, `hl=2 yr`, `σ=0.20`, mean is `$22.12939546`, `r6_P3B_checks.py`), whereas
  `LongRunArithmeticMean(μ)` pulls to `log(μ/p_ref) − σ²/(4κ)` (log median `$20.88850556` for `$21.50` mean), with
  `ρ = 2^(−Δt/half_life)` and innovation `σ√((1−ρ²)/(2κ))·ε`, preventing hidden volatility level drift in
  reversion-vs-martingale comparisons. The exact price martingale multiplies `p` by `exp(−σ²Δt/2 + σ√Δt·ε)`
  (`E[P'|P] = P`; distinct from log-price martingale). Regimes transition by `p_stay` and sample mean-corrected
  lognormal levels; seasonal applies that corrected multiplier around quarter levels averaging `base`. Clip no draws.
  Mean-reversion identification from 25–40 annual points (C038) depends on finite sample, effect size and prior/model
  (strong vs near-unit-root reversion differ); keep `NearRandomWalk` as stress control. ASSUMED impact η ∈ {0, 0.1,
  0.25, 0.5, 1}; `p = max(0, p₀(1 − η·Δshare))`, Δshare = extra flow over baseline ÷ basket volume (C018).
- **Stage divergence and lags:** lumber and stumpage decouple through mill capacity and inventory (E231); Layer-2
  families diverge by construction and FS-1 tests whether a ranking survives. Investment lead times and delayed
  exits are `MarketEvent` latencies that lengthen cycles (owner §17).
- **Trade measures.** Use dates and statuses in Appendix E.4 and §33.9. Only an effective, Implemented measure
  enters Real-anchored paths (INV-MKT-3). Unverified stacking stays in sensitivity scenarios (OPEN-MKT-2).
- **Two years vs twenty:** the quote horizon (§26.4) uses measures in force and, before GATE-WOOD-05, fixed prices
  with shocks; the strategic tier uses price families and structural scenarios (regional shifts, substitution,
  construction methods, paper-grade demand).

### 19.8 Decisions
- **ADR-MKT-01 — Use three market layers.** *Why:* Closures and new mills move local prices although basket
  elasticity is not identified (§19.3). Layer 2 carries uncalibrated response families and Layer 3 strategic agents,
  and each number names the mechanism that priced it.
  *Rejected:* One fitted aggregate curve is unidentified (§19.3: one equilibrium, $1.14/t apart after a shift). A
  fixed market-power premise removes stress sensitivity.
- **ADR-MKT-02 — Use TTPT as Southern anchor and LDAF for validation.** *Why:* TTPT reports Southern stumpage by
  product on a regular cycle, while LDAF's suppression and revisions change its support (C100). Fitting on one and
  validating on the other keeps validation independent.
  *Rejected:* Pooling LDAF with TTPT counts one market twice, inflating power (181).
- **ADR-MKT-03 — Include a price-level martingale control.** *Why:* Under assumed reversion, waiting at a low price
  looks profitable by assumption (§20.3 at $18/t: wait $1,741.57 against $1,498.90 under the martingale). A
  NearRandomWalk world shows how much timing gain survives without reversion.
  *Rejected:* One reversion model cannot separate assumption from skill. PPI is mismatched to stumpage (182).
- **ADR-MKT-04 — Type trade measures with status and date.** *Why:* An announced duty may never take effect, and an
  implemented one changes cash only from its effective date (E192). Sim may stress announcements; Real-anchored
  worlds apply only implemented measures.
  *Rejected:* Applying unimplemented measures in Real fabricates cash (180).
- **ADR-MKT-05 — Exclude T4 series (§33.4 `LicenceTier`).** *Why:* A paid series' licence forbids redistribution.
  Its fitted parameters and replay bundles inherit that limit. The public-core market excludes the values and
  fitted parameters (INV-DATA-1); a tenant overlay may use a series that tenant licenses, for its entitled uses
  only, and never in a public build (§33.5, 274).
  *Rejected:* Caching paid feeds breaks the licence ceiling (251). Storing fitted parameters leaks the series.
- **ADR-MKT-06 — Defer financial hedges until M4.** *Why:* FS-1 owners manage price risk with contract form, timing
  and standing inventory, which the plan models. A hedge needs a basis-risk model and a liquidity specification
  (OPEN-MKT-4), and only the M4 company tier would use one.
  *Rejected:* Earlier hedges would rest on an assumed basis and liquidity (184).
- **ADR-MKT-07 — Require independent evidence of market power.** *Why:* A buyer's share does not show it can move
  price, which depends on supply response and rival capacity (C018). Without independent identification, power
  enters only as an `OwnImpact` stress family.
  *Rejected:* Power found inside one model belongs to that generator. Hedonics without lot-mix conditioning
  confound price with mix.

### 19.9 Types and interfaces (DESIGN)
Persisted: `MarketObservation`, `TradeMeasure`, `ResponseFamily`, `MarketEvent` (FMT-MKTOBS-1); forecasts are §10's.
```rust
// fforest-market::market, processes in market::process. MarketNode/MarketEvent: From §33.8 DTOs (§19.3).
pub struct ResidueOutletRef(pub String);     // wraps §33.8 AnalogMillNode.residue_outlets alias keys
pub struct ReceiptObservation { qty: ExactQty, per: MeasurandId, vintage: VintageRef,
    inventory_delta: Option<ExactQty>, evidence: EvidenceClass }
pub struct OperatingUtilization { band: Interval<Ratio>, basis: String, evidence: EvidenceClass }
pub struct CapacityBasis { product_mix: String, time_basis: String, availability: Ratio }
pub struct RatedCapacityEnvelope { rated_nameplate: ExactQty, practical: ExactQty, per: MeasurandId,
    economic: Option<EconomicCapRule>, basis_condition: CapacityBasis, physical_max: Option<ExactQty> }
pub type CapacityTriple = RatedCapacityEnvelope; // legacy alias; rated_nameplate is nominal, not absolute max
pub struct CapacityBelief { envelope: Option<RatedCapacityEnvelope>, utilization: OperatingUtilization,
    evidence: EvidenceClass }
pub struct MarketNode { id: MarketNodeId, kind: NodeKind, haul_cell: CellId, facility_group: Option<String>,
    receipts: Option<ReceiptObservation>, capacity_belief: CapacityBelief, capacity: Option<RatedCapacityEnvelope>,
    capacity_class: EvidenceClass, residue_outlets: Vec<ResidueOutletRef>, opened_at: Option<ForestTime> }
pub struct FringeResidual { product: ProductClass, cell: CellId, retained_qty: ExactQty, remainder_qty: ExactQty,
    facilities: u32, cap_per_fringe: ExactQty } // from §33.8 AnalogFringe
pub struct HhiBounds { truncated_retained: Ratio, fringe_lo: Ratio, fringe_hi: Ratio }
pub enum NodeKind { Mill(ProductClass), Yard, Export, Demand }
pub struct EconomicCapRule { curve: CardId, steps: Vec<(u8, ExactQty)> } // shifts, largest contribution>0 step
pub struct MaterialIdentity { class: ProductClass, species: Vec<SpeciesId>, min_sed_mm: Option<u16>,
    min_len_mm: Option<u32>, max_sweep_mm_m: Option<u16>, defect_limit: Option<Ratio>,
    mc_band: Option<Interval<Ratio>> }
pub struct IntendedUseSpec { edition: RuleEditionId, visual_grade: Option<GradeId>, structural_grade: Option<String>,
    treatment_use_cat: Option<String>, retention: Option<ExactQty> /* minimum, assay zone per edition */,
    penetration: Option<String>, acceptance: Option<String>, supersedes: Option<RuleEditionId> /* stales: 214 */,
    certification: Vec<RuleEditionId>, scale_rule: MeasurandId }
pub struct SalesSku { sku: String, use_spec: IntendedUseSpec, substitutions: Vec<String> }
pub struct ProductSpec { class: ProductClass, species: Vec<SpeciesId>, grade: Option<GradeId>,
    min_sed_mm: Option<u16>, min_len_mm: Option<u32>, basis: MeasurandId,
    material: Option<MaterialIdentity>, sku: Option<SalesSku> } // registries/products.toml (FMT-PRODUCT-1)
pub struct ObservationKey { stream: StreamId, region: RegionRef, product: ProductSpec,
    measurand: MeasurandId, support: ReportingSupport, vintage: OutcomeVintageRule }
pub enum EventRevisionKind { Announced, Revised { supersedes: Digest32 }, Canceled { supersedes: Digest32 },
    Restated { supersedes: Digest32 } }
pub struct EventClock { effective_at: ForestTime, document_date: Option<CivilDate>,
    available_at: ForestTime, source_snapshot: Digest32,
    revision: EventRevisionKind } // notice_days derived display only
pub enum MarketEvent { MillClosure { node: MarketNodeId, clock: EventClock },
    MillOpening { node: MarketNodeId, clock: EventClock, ramp: Option<RampRef> },
    ResidueOutletLoss { node: MarketNodeId, clock: EventClock },
    Curtailment { node: MarketNodeId, shifts: u8, span: Interval<ForestTime>, clock: EventClock } }
pub struct PiecewiseCurve { knots: Vec<(ExactQty, Money)>, qty_step: ExactQty }
pub enum AdjKind { Species, Grade, Dimension, Geography, Freight, Discount, Rebate, Mix, Lag }
pub enum Clearing { PartialEq, MinCostWelfare }
pub struct HaulArc { from: NodeRef, to: MarketNodeId, cost: Money, per: MeasurandId, cap: Option<ExactQty> }
pub enum ResponseModel {
    CurveClearing { supply: Vec<(NodeRef, PiecewiseCurve)>, demand: Vec<(MarketNodeId, PiecewiseCurve)>,
        haul: Vec<HaulArc>, clearing: Clearing },
    OwnImpact { eta: ImpactElasticityFamily, baseline_flow: ExactQty, basket_volume: ExactQty } }
pub struct ResponseFamily { id: WorldConditionId, product: ProductSpec, model: ResponseModel,
    calibration: NotCalibrated }
pub struct NotCalibrated;                    // enforces INV-MKT-2
pub struct WorldConditionId(pub Digest32);
pub enum ClearResult { Cleared { q: ExactQty, p: Money }, NoTrade { band: (Money, Money) },
    CapacityBound { q_max: ExactQty, band: (Money, Money) },
    Network { flows: Vec<(NodeRef, MarketNodeId, ExactQty)>, bands: Vec<(MarketNodeId, Money, Money)> } }
pub struct ReportingSupport { period: ReportingPeriod, weighting: Weighting, min_reports: Option<u16> }
pub enum ReportingPeriod { Month, Quarter, Release }
pub enum Weighting { Unweighted, VolumeWeighted, ReportCountWeighted }
pub enum Purpose { CalibrationAnchor, ValidationOnly, Monitor, Driver }
pub struct MarketObservation { stream: StreamId, region: RegionRef, product: ProductSpec,
    per: MeasurandId, money: MoneyBasis, support: ReportingSupport, vintage: VintageRef,
    snapshot: Digest32, access: LicenceTier, purpose: Purpose, value: ClaimRef } // revision = new observation
pub struct BasisBridge { from: StreamId, to: ExposureRef, adjustments: Vec<(AdjKind, ClaimRef)> }
pub enum Segment { SingleFamily, Multifamily, RepairRemodel, NonRes, Manufactured, Furniture, Packaging,
    Infra, Tissue, Paper }
pub enum Denominator { Volume, Revenue, FibreTonnes }
pub struct SubstitutionCurve { substitute: String, installed_cost: CurveRef, spec_limit: ClaimRef }
pub struct DemandDriverCard { segment: Segment, denominator: Denominator, path: ScenarioPathRef,
    substitution: Vec<SubstitutionCurve> }
pub enum ChannelKind { Direct, Wholesale, Dealer, BigBox, Component, Broker } // §19.5
pub struct ChannelCard { kind: ChannelKind, segment: Segment, lead_time: DurationDist,
    inventory_days: Option<u16>, credit_days: u16, rebate: Option<ClaimRef> } // bullwhip: a world condition
pub enum Instrument { Ad, Cvd, Section232, QuotaTariff }
pub struct HtsScope(pub Vec<String>);  pub struct Origin(pub String);
pub enum MeasureStatus { Announced, Implemented }
pub struct TradeMeasure { instrument: Instrument, scope: HtsScope, origin: Origin, rate: Ratio,
    effective: Option<ForestTime>, status: MeasureStatus, source: EvidenceRef }
pub enum OuAnchor { LongRunLogMedian(Money), LongRunArithmeticMean(Money) }
pub enum PriceProcess {
    MeanReverting { anchor: OuAnchor, half_life: YearFraction, sigma: Ratio, step: YearFraction },
    NearRandomWalk { sigma: Ratio, step: YearFraction },
    RegimeShift { levels: [Money; 2], p_stay: [Ratio; 2], sigma: Ratio, step: YearFraction },
    Seasonal { base: Money, quarterly_mult: [Ratio; 4], sigma: Ratio } }
pub struct ImpactElasticityFamily { members: Vec<Ratio> }
pub enum SignOutcome { MaterialAgree, MaterialContradict, Indeterminate }
pub enum MarketEvalTrack { CompleteObservableForecast, CausalEventResponse(CausalEventDesign) }
pub struct CausalEventDesign { controls: Vec<String>, anticipation_days: u16, comparison_baskets: Vec<RegionRef>,
    method: String /* matched | synthetic_control | event_study */, endogeneity_note: String }
pub struct AmbiguityUpdate { family: WorldConditionId, slots_observed: u32, causal_identified: bool,
    consistency: String }
```
**Agent view.** `market basket show` returns nodes, HHI, conditions and pricing layer; `forecast register` (§10)
returns receipt and release date; Layer 2 prints `world_condition_id` and `calibration: none` (INV-MKT-2).

### 19.10 Invariants and guards
- **INV-MKT-1** A forecast targets an observation key on its stream's reporting support, else FFOREST-REF-102.
- **INV-MKT-2** Every Layer-2/3 price carries its world-condition id and `NotCalibrated`, enforced by the type.
- **INV-MKT-3** Only `Implemented` measures with an effective date enter Real-anchored worlds.
- **INV-MKT-4** Elasticities exist only as families or bounds; a point fitted to aggregates is FFOREST-REF-104.
- **INV-MKT-5** Timing-sensitive confirmations include a `NearRandomWalk` world (FFOREST-REF-178); G-OFFER-1 applies.

### 19.11 Refusals
| Code | Name | Exit | `fix_cmd` or `requires_input` |
|---|---|---|---|
| FFOREST-REF-178 | NoRandomWalkControl | 3 | `requires_input` Role `qual:admin`: add the condition to the task |
| FFOREST-REF-179 | Layer2PriceUnlabelled | 3 | world author: label condition |
| FFOREST-REF-180 | AnnouncedAsImplemented | 3 | `fforest market trade show --product <p> --as-of <t>` |
| FFOREST-REF-181 | ValStreamCalibrated | 3 | `fforest market observe --stream ttpt` |
| FFOREST-REF-182 | ExposureWithoutBridge | 3 | analyst: attach matching basis bridge |
| FFOREST-REF-183 | MarketPowerUnsupported | 3 | researcher: supply independent identification |
| FFOREST-REF-184 | HedgeBeforeMilestone | 3 | hedge owner: M4 and OPEN-MKT-4 |

Journey D calls the market consumer's `fit_calibration("ldaf.quarterly")` against the promoted fixture. Resolve the
pinned §33.4 stream and refuse FFOREST-REF-181 (exit 3) on `ValidationOnly` before fitting or pruning. Fit state
stays unchanged. Exercise this via `ldaf_calibration_refused` in the market consumer tests.

### 19.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest market basket show` | `--world [--kpi concentration]` | M1 |
| `fforest market observe` | `--stream ttpt\|ldaf\|wadnr\|bcts` (§33.4 keys, aliases resolve on the pinned cut) | M1 |
| `fforest forecast register` (§10) | `--question ttpt:<product>:<release> --rule strict` | M0 |
| `fforest market stress` | `--event mill-closure:<node>\|residue-loss:<node> --layer 1\|2` | M1 |
| `fforest market trade show` | `--product --origin --as-of` | M1 |

### 19.13 Gates and kills
- **GATE-MKT-01 (M4, month 24).** TTPT monitor on pinned first releases: ≥ 10 releases and ≥ 90% of roster slots
  resolved (DESIGN); report cadence and eligibility even if a publisher issue is missed, scoring only eligible first
  releases. Publish carry-forward error and §10 monitor inputs; §10 owns inference and power.
- **GATE-MKT-02 (M4, month 24).** Re-read the GATE-FCST-03 M3 `study_id` ledger and report raw resolutions
  against §10.9's preregistered `n_req`, with KILL-FCST-1 status and no second α charge or test. In the two-sale
  Gaussian 5 SD example, refusal gives about 546 at ρ=0 and 570 at ρ=0.0068. The 540 clipped illustration uses
  different out-of-span handling and does not determine live admission.
- **GATE-MKT-03 (M1; EC-06, M06).** Separate `(a) CompleteObservableForecast` (complete TTPT movement incl. mix/macro)
  from `(b) CausalEventResponse` (structural opening/closure mechanism). Observable forecasts use proper predictive
  scores or an ADR-FCST-06 informative-slot/multinomial e-process (`E_0 ≤ 1`; skipping `≤1%` moves cannot inflate
  wealth: `0.6×1+0.4×1.9=1.36` rejected, `r6_P3B_checks.py`; valid conditional null
  `P(MaterialContradict|Informative) ≤ ½` keeps `K=1` bar 20, 4→13.03/5→24.76, `K=5` bar 100, 7→89.39/8→169.84). Raw
  before/after signs never refute a structural family (`−$2/t` closure + `+$5/t` macro = `+$3/t`; endogeneity,
  anticipation, mix and overlap confound). Structural exclusion requires a registered `CausalEventDesign` (controls,
  anticipation, comparison baskets, endogeneity diagnostics); else emit `AmbiguityUpdate` without pruning. Retain
  no-skill/missing; 0 informative = NotRun, insufficient = Pending.
- **KILL-MKT-1 (M1).** Fires only if every registered observable/identified family is excluded under ADR-FCST-06 and
  a supported `CausalEventDesign`; fallback uses exogenous shocks/bounds. Confounded signs or missing data keep
  structural families intact.

### 19.14 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-MKT-1 | TTPT products/counts (market + §33; M0) | OPEN-FCST-3's 5 products, unweighted |
| OPEN-MKT-2 | AR7 amendment and §232 HTS stacking (market + §33, M1) | AR7 baseline below; uncertain stack Sim |
| OPEN-MKT-3 | TPO procurement distances; mill-level confidential, E278 (lead + §33; M2) | falsifier "not run" |
| OPEN-MKT-4 | hedging instrument specifications and liquidity (market lead; M4) | no financial hedges |

OPEN-MKT-2 (formerly also OPEN-DATA-3) needs Federal Register API v1 receipts for the 2026-11-18 amendment,
affected HTS codes and stacking. Admit verified, effective 2026-10-19 AR7 rows (24.75% all-others, App. E.4).
Use a 10% §232 sensitivity and Announced [U] amendment/stack in Sim while their scope and dates are unverified.

### 19.15 What markets do not claim
No calibrated Southern stumpage forecast in 24 mo (PM-6); no real basket elasticity, market power, clearing price
or firm quote; no trade-policy forecast (typed status or [U] only).

## 20. Valuation and capital allocation (LEV, DCF, HBU, acquisitions, dispositions)

Value turns cash paths into opinions of worth and compares capital uses (`fforest-market::value` → `fforest-value`
M2; `fforest-capital` M4; depletion/tax in §25).

### 20.1 What it owns and decisions served
**Owns:** LEV/Faustmann, continuation, DCF, comps/NAV, mill value, `CapitalCandidate`/`CapitalProgram`, financing/
covenants/liquidity floor and return decomposition. **Decisions:** rotation/delay, acquire/retain/sell, HBU, roads,
carbon, mill capex, buybacks/dividends, bid limits.

| Quantity | Value and basis | Anchor |
|---|---|---|
| FS-1 PV ($m) | PAC 56.098 + 16.950 = 73.048; hybrid 60.385 + 16.950 = 77.335 | §20.3 (`r4_p3b_checks.py`) |
| Break-even | $730.48 and $773.35/ac; at $200m ask, NPV −$126.952m and −$122.665m | §20.3 |
| Report stumpage | $21.50 vs $18.37/t same mix, +17.0% (`3.13/18.37`) | P01:98–99 |

### 20.2 Verdicts on method
Choices and alternatives are in §20.7.

### 20.3 Value views, continuation and the terminal mark
- **LEV and timing.** Count dated cash and bare-land LEV once, with end-of-year carry (§15.1). Force cut at
  terminal age T. Backward solve `V(a,p)=max(R(a,p)+bare, β(−carry+E[V(a+1,P′)|p]))`. For §19.7 log-OU use
  64 log-price bins over ln(level) ± 4σ_stat, σ_stat = σ√(hl/(2 ln 2)); for the martingale use
  p₀·exp(±4σ√H), H = T − opening age in years. Use both endpoint tails and lognormal CDF transition masses.
  Monotonicity permits lower/upper recursions at bin edges and at 0 and p_min for the lower tail. At the upper
  tail use the value lower bound at p_max and integrate an affine upper envelope. Its terminal line is cut.
  At each earlier age, upper-bound E[P′|p] = A·p^ρ by its tangent at p_max for OU (exact line for martingale),
  where A = level^(1−ρ)·exp(innovation_variance/2), ρ from §19.7. Insert into the discounted next-age envelope
  including carry. Take the greater slope and greater intercept of this wait line and the current cut line.
  Integrate with lognormal tail mass and truncated first moment. Require a proved envelope before certifying
  other processes. Certify cut if cut_lo ≥ wait_hi, else hold if wait_lo ≥ cut_hi, otherwise `unresolved`.
  Compare with the best fixed age on identical support. §27 KA-12 measures the hypothesized timing gain.
- **One-step timing KAT (DERIVATION).** 100→104 t/ac, β=20/21, carry $35/ac, bare −$263.15/ac and
  E[P′|p]=21.50+0.30(p−21.50) on {$18,$25}/t. At $18 cut 30,737/20 ($1,536.85), wait 12,191/7 ($1,741.57),
  martingale wait 31,477/21 ($1,498.90), gain from waiting $204.72 with or without carry. At $25 cut
  44,737/20 ($2,236.85) and wait 13,647/7 ($1,949.57). Break 205,781/9,840 ($20.91/t). Display HalfEven cents.
  **64-bin KA:** §15.1 KA-1a G(T) × p/$21.50, ages 25–30, OU level $21.50, hl=2 yr, σ=0.20, annual step,
  r=5%, carry $35 and bare −$366.47. Enclosure at every bin, with 38 unresolved interior age/bin cells.
  Age 29 unresolved bins 29–37 (one-based) include its $21.86 root in bin 33 (`r4_p3b_checks.py`).
- **Terminal rule.** `ContinuationSpec` names the rule and horizon. §27.9 owns the harness mark.
- **FS-1 DCF (DERIVATION, `r4_p3b_checks.py`, INV-VAL-3).** Start 1,000 stands of 100 ac with age i mod 28.
  Advance ages annually. At age 15 sell 20 green t/ac pulp at $8/t. At 28 sell 20/25/55 t/ac at $8/$18/$28
  per t, pay $300/ac to replant and reset age to 0. Charge $35/ac annual carry at year-end. Discount years
  1–30 at 5% real. Hybrid pays $60k/yr and may divert up to 125k t/yr from pay-as-cut (PAC), at bids
  (28,41,49) and costs (18,20,20) in $/t. Fill positive uplift in descending order (chip-and-saw, pulp, saw)
  up to available product and the cap. Both revert to PAC after year 30. For each post-action stand age at
  30, discount the remaining thin, final stumpage, carry and bare LEV at next cut. Bare LEV includes next
  replant. At opening the same age-state sum equals PAC DCF plus discounted continuation in exact rationals.
  PAC operating PV $56,098,290.13, hybrid $60,385,232.57. Terminal mark $73,255,938.71, PV $16,949,772.20.
  Round independently from exact rationals: totals $73,048,062.32 and $77,335,004.77.
  **Basis match.** At 2% fixture inflation use (1.05)(1.02)−1 = 7.1% nominal and inflate every dated real line,
  including the terminal mark, by 1.02^t. The factor cancels exactly for both policies. Mixed cash and
  discount bases refuse 117 (§8.3–§8.4, INV-VAL-2). Deterministic flips live in §15.1.
- **Upstream pricing bridge (DESIGN).** `fforest-market::value` builds `ContrastEvaluator<Money>` (§14.3, pricing
  §15 `CashEvent`s from §19 prices) and populates §16.4 `ObjectiveSpec` per-draw `Money` coefficients.
- **Comps:** record date, exposure, tenure, mix, post-cut inventory, access, easements, bundled assets, WC and terms;
  matched = same region, §22.5 rights and ≤3 years. Adjust $/ac by −Σ(comp_k−subject_k)·unit_val_k for inventory
  at §19 prices, bundled assets, working capital and financing. Mark median of ≥5 adjusted matches, else income
  corridor (KILL-VAL-1). Use SEC deal filings, state trust sales, Forest Legacy appraisals and recorded sales.
- **Manufacturing & ValueBridge (A10, LD6-5).** Manufacturing reports normalized earnings, replacement return and
  sustaining-capex ROIC from §18 curves. Every lever, value gate (§27) and `DecisionCard` (§26) reports S0
  `ValueBridge` (`fforest-core::data_contract`, `BD-700`): `physical` → `total_surplus` → `owner_allocation` (via
  `CaptureMechanism`) → `owner_cash` → `net_after_costs_and_risk` (net of `CaptureCosts`: implementation, transaction,
  WC, financing, inventory and counterparty risk) plus `party_splits` (landowner/logger/hauler/mill/buyer). Transfers
  add zero total surplus; headroom excludes overlaps and separates `capture_evidence` from physical evidence. **KA
  (`r6_P3B_checks.py`):** $3/t haul cut × 100k t = $300k `total_surplus`; fixed stumpage (`θ=0`) gives $0
  `owner_cash`/`net_after_costs_and_risk`; 50/50 share or delivered less $75k costs gives $75k and $225k. Every
  receipt carries a common-draw `ScenarioIndex` tornado over rate, growth family, schedule, prices and capex.

### 20.4 Capital alternatives and the CapitalProgram
- **Alternatives (B4:387–393):** acquire, retain, sell, reserve or delay; HBU; roads and contracts; compatible
  carbon; mill capex; intensification; easements; buybacks and dividends at FS-3. Each is a `CapitalCandidate` whose
  stage gates reveal information and offer recourse (R2:869–893). Its parcels and income class pass §22.6's
  `CompatibilityRow` matrix before it joins a program; a conflict refuses with P3C's FFOREST-REF-124 (ADR-CARB-06).
- **CapitalProgram.** On §21 joint scenarios, maximize Σw_s U(x,s) over feasible binary bundles x, U the §26.6
  mandate objective. A `FinancingBase` fixes opening cash, debt tranches, base EBITDA path, shares, money basis and
  the ScenarioIndex `RatePathId`; `DebtDraw`, `Refinance` and `EquityIssue` are candidates, so leverage competes for
  the budget. KPIs enter only as `KpiConstraint`s, never as prices in U.
- **Constraints.** Budget per period; `liquidity_floor` (hard cash floor in every period of required paths);
  `CovenantTest` on lender dates (no tranche: 191); `MandateTerm` constraints from §26.6 (`payout_min`,
  `max_leverage`, `floor`, `aac`, `free_growing`); `KpiConstraint`; §22.6 rights compatibility (124).
- **Tail.** `L_s(x)=Ū₀−U(x,s)`, `Ū₀=Σw_s U(0,s)` (§26.4), typed as `ObjectiveValue` with matching `ObjectiveUnit`
  (mandate, horizon, currency basis, denominator/cohort; comparing `Money` with `Money/share` or a `ReturnRatio`
  refuses P2 `FFOREST-REF-105`/`117`). Require `min_ζ(ζ+Σw_s max(0,L_s−ζ)/(1−α))≤budget.max_loss` (unrestricted ζ,
  `Σw_s=1`; constant reference credits tail-removing hedges). Hard REIT risk checks evaluate either in identical
  initial-cohort share units or in aggregate cohort equity dollars at fixed `cohort_ref_shares` so stock splits leave
  the economic risk decision invariant (`r6_P3B_checks.py`).
- **Search.** Branch in canonical candidate order. Bound U(included) plus nonnegative undecided marginal bounds
  and interaction bounds with both endpoints live and at least one undecided. Prune below incumbent only with
  verified additive upper bounds in the objective's unit, covering ratio effects. Prune a period shortfall
  only when it exceeds all undecided inflow bounds, including asset sales and joint relief; skip if unbounded.
  Recheck floor, covenants, mandate terms, KPIs and CVaR on complete bundles. A leaf above an ancestor bound
  invalidates the certificate: discard that bound and return `BoundsOnly`. Re-simulate the winner jointly.
  Unavailable denominators cannot pass a hard constraint. KA: buy for $8m (U=10), sell for $4m (U=−2),
  budget $5m → both, U=8.
- **Infeasible.** If no complete bundle satisfies all constraints, `ProgramResult.status=Infeasible` with a `Blocked`
  card (§26.4) naming each breached `ConstraintRef`, first breach date and share for do-nothing and least-breach;
  report do-nothing breaches even when another bundle is feasible.
- **Shadow prices.** Relax budget or `KpiConstraint` by `step`; report `DiscreteIncremental`. KA (DERIVATION):
  `a` (`$4m, U 5.0`), `b` (`$3m, 3.9`), `c` (`$2m, 2.4`); `$5m` picks `{b,c}` (`6.3`), `$6m` `{a,c}` (`7.4`), giving
  `1.1 U per $1m` (LP dual `1.25 U per $1m` labelled). Output: strategic card with do-nothing, per-condition best,
  pooled best and binding constraints.
- After-tax cash comes from §25 rule editions and EntityGraph (510 otherwise); use eligible carbon cash (§22),
  harvest (B4:390–392); eligibility is §22's. **Winner's curse:** L12's sign is uncertain (P01:112), so a bid is
  judged against the reference class of realized deals, not the seller's appraisal (G-CAP-REF; §20.5 limits).

### 20.5 Acquisitions, dispositions and HBU
- **Acquisitions:** most purchases are asset acquisitions [verify per deal]; price is allocated by relative fair
  value to land, merchantable and pre-merchantable timber, roads and sometimes mineral, carbon or HBU value
  (R4:496–513). The `PriceAllocation` base is price plus capitalized acquisition costs (expensed costs stay out);
  exact parts round to minor units by largest remainder in canonical class order, summing to the base. Merchantable
  cost opens §25's depletion basis, pre-merchantable its `immature_basis`; land is never depleted. KA (DESIGN,
  DERIVATION): $9.0m + $0.15m over fair values land 3.0, merchantable 4.5, pre-merchantable 2.0, roads 0.5 ($m) →
  $2,745,000 / $4,117,500 / $1,830,000 / $457,500; §23 `LegacyLiability` carries indemnity duration, cap, collateral
  and survival. §25/FA post allocation and opening depletion at M4 (OPEN-VAL-2).
- **Deal limits & cohort calibration (EC-25).** Retain `r̃ = min(1, median realized ÷ underwritten)` (`n ≥ 5`, else
  187) as a named `ReferenceClassRule` heuristic (`bid_ceiling = r̃ × V_asset − deal costs`, KA:
  `0.92 × $10m − $0.15m = $9.05m`, lowered on `CapitalProgram` breach), NOT a universal winner's-curse correction. Add
  `DealCohortCalibration` (vintaged cohort calibration, intervals, market-state/selection conditioning, realized cash
  vs appraisal) and `ConditionalOnWinning` when bidder info is modeled. Calibrate once — never double-haircut — and
  report small/mismatched cohorts as wide intervals rather than `0.92`. Ask floor = lowest after-tax net proceeds
  equaling after-tax hold value (§25), by bisection.
- **Dispositions** are event sequences (bid→award→removal→acceptance→cash→closeout) with retained rights, cutting
  periods, §23 obligations (missing authority/instrument holds 412/413) and §17.3 `SaleRoute` dating disposal.
- **HBU and partial rights.** Fee conversion zeroes extinguished timber continuation (185). Include title,
  approval, §23 obligations and rollback-tax applicability/cash from §25; missing applicable costs give 191.
  Compatible partial sales keep the rights allowed by §22.6 and zero only the extinguished cash streams. Treat
  sale proceeds as finite monetization (§25) and route any dealer-sale classification through §25. Conversion and
  sale dates use the §20.3 kernel on the $/ac land bid (`ConvertHbu`, `SellFee`), with the `NearRandomWalk` control.

### 20.6 Return claims under scrutiny (EC-20)
Attribute dated wealth/NPV change first via exact `WealthAttribution` (`operating_cash`, `biological_growth`,
`price_land_reval`, `financing`, `fees`, `tax`, `external_capital`, summing exactly to `total_wealth_change`). Report
`year1_cash_yield` (e.g. report `1.33%`) as a standalone horizon-specific KPI — never compute appreciation by
subtracting it from multi-period IRR (`r6_P3B_checks.py`: uneven CF `[−100, 30, 5, 78]` has wealth `+35 − 22 = +13`,
exact IRR `5.21%`, year-1 yield `30.00%`; `5.21% − 30% ≠ −22%`). Splitting nonlinear IRR requires an explicit
`IrrConvention` (`ReinvestmentRate`, `CounterfactualShapley`, or `MultiRootUnattributable` for nonconventional signs).
Keep appraisal, transaction and listed-equity lanes separate until leverage, fees and liquidity match. Test inflation
hedging and diversification hypotheses on stated series, support and window. Owner structure uses §26.6 and §25.

### 20.7 Decisions
- **ADR-VAL-01 — Count each right and terminal cash stream once.** *Why:* The common valuation error counts a
  right twice, as continuation after an HBU sale or a terminal value on cash already in the horizon. Exact replay
  of value = DCF + continuation turns that error into a refusal.
  *Rejected:* Overlapping extinguished rights double count (185). Float marks cannot replay exactly (186).
- **ADR-VAL-02 — Declare carry in every known answer.** *Why:* Recurring cost c at rate r subtracts c/r from LEV.
  That can flip the decision (§15.1 KA-1a). Each answer declares inclusion or exclusion of dated carry (§20.8).
  *Rejected:* Implicit zero carry changes the estimand (147). A global default rate hides a deciding constant.
- **ADR-VAL-03 — Allow dated finite or stochastic continuations.** *Why:* Faustmann LEV assumes prices, costs and
  growth repeat forever, which drifting prices break. A named, dated `ContinuationSpec` says what priced the tail.
  *Rejected:* Universal static LEV assumes stationarity. Partial cash cannot stand as a total value (190).
- **ADR-VAL-04 — Use matched transactions or scenario comps.** *Why:* Prices vary with rights, inventory, access and
  location, so a sale marks only a comparable asset. Matching and evidenced adjustments (§20.3) make comps
  comparable; scenario comps cover thin regions.
  *Rejected:* Unmatched marks confound differing attributes (188). Appraisal indexes lag and observe no sales.
- **ADR-VAL-05 — Compare candidates on one joint ScenarioIndex.** *Why:* Candidates share price, disturbance and
  rate shocks, so the owner bears their joint tail. Common draws keep that dependence and pair contrasts exactly.
  *Rejected:* Marginal CVaRs drop dependence (123). Separate tapes break pairing.
- **ADR-VAL-06 — Unlock capital at M4.** *Why:* Ranking deals and financing needs company cash, after-tax lines and
  rights accounting, which arrive with §25 and FS-3 at M4. Earlier rankings would sort on pre-tax asset value.
  *Rejected:* Earlier M&A ranking omits tax, financing and rights inputs and can reverse the order.
- **ADR-VAL-07 — Attribute exact dated wealth first, then IRR under a declared convention (EC-20).** *Why:* An
  appraisal gain pays no distribution, and multi-period IRR is nonlinear so subtracting year-1 cash yield does not
  produce capital appreciation (`r6_P3B_checks.py`). Exact `WealthAttribution` plus a named `IrrConvention` and
  standalone `year1_cash_yield` show cash versus revaluation without arithmetic distortion.
  *Rejected:* Blended returns hide which gains came from cash and which from a mark. Subtracting year-1 cash
  yield from a multi-period IRR does not give appreciation, because IRR is nonlinear.

### 20.8 Types and interfaces (DESIGN)
Persisted: `ValueOpinion`, `ContinuationSpec`, `CashflowLine`, `CapitalCandidate`, `CapitalProgram`
(FMT-CAPPROG-1).
```rust
// fforest-market::value (→ fforest-value, M2); fforest-capital (M4). Id/Ref follow §12.4 Digest32/key rules.
pub struct CapitalCandidateId(pub Digest32); // wraps §17 RoadCandidateId at M4 (never §14 ModelCandidateId)
pub struct MandateCardId(pub Digest32);      // addresses §26.8 MandateCard
pub struct CashflowLine { amount: Money /* integer minor units */, payer: Party, payee: Party,
    entity: EntityId, contract: Option<ContractId>, at: ForestTime, basis: MoneyBasis, tag: CashTag }
pub enum CashTag { Realized(EvidenceRef), Scenario(DrawId) }
pub enum CarryTiming { EndOfYear }           // matches §15.1 −c/r and FS-1 DCF
pub enum CarryTerm { Included { annual: ClaimRef, timing: CarryTiming }, Excluded }
pub struct ContinuationSpec { rule: TerminalValueRule, carry: CarryTerm,
    rate: RateClaim /* §8 */, horizon_end: ForestTime }
pub enum TerminalValueRule { TabulatedContinuation { policy: BaselineId /* default BL-4 */, table: Digest32 },
    FiniteHorizonWithRollout { policy: PolicyRef, rollouts: u32 }, LevBareLand, AppraisalCrossCheck(EvidenceRef) }
pub struct IdentityReceipt { age_state: Money, dcf: Money, continuation: Money, exact_match: bool }
// exact_match compares source rationals before display rounding. Confirmation: §27.9.
pub struct ReservationSchedule { asset: AssetRef, process: PriceProcess, action: TimingAction,
    bands: Vec<(StateKey, Vec<PriceBand>)>, fixed_value: ClaimRef, timing_delta: ClaimRef,
    grid: GridSpec, unresolved: Vec<(StateKey, PriceBand)> }
pub enum TimingAction { Cut, SellFee, ConvertHbu }
pub enum StateKey { Age(u16), Date(ForestTime) }
pub struct GridSpec { bins: u16 /* 64 */, span_sd: Ratio /* 4 */ } // full tail integration, §20.3
pub struct PriceBand { low: Money, high: Money, per: MeasurandId }
pub struct TaxCashRef { entity: EntityGraphRef, rules: Vec<RuleEditionId>, cash: Digest32 } // §25 result
pub struct ValueOpinion { asset: AssetRef, as_known_at: ForestTime, income: CorridorRef, comps: Option<CompSet>,
    cost: Option<CorridorRef>, continuation: ContinuationSpec, reservation: Option<ReservationSchedule>,
    after_tax: Option<TaxCashRef>, identity: IdentityReceipt, tornado: TornadoRef,
    returns: ReturnDecomposition, deal: Option<DealLimits>, label: ValueLabel }
// S0 fforest-core::data_contract (BD-700, LD6-5); reported by every value gate (§27) and DecisionCard (§26).
pub enum CaptureParty { Landowner, Logger, Hauler, Mill, Buyer }
pub enum CaptureMechanism { FixedStumpage, DeliveredSale, CompetitiveBid, QualityRevelation,
    ContingentIndex, SharingContract, MillPartnership, Integration }
pub struct CaptureCosts { implementation: Money, transaction: Money, working_capital: Money,
    financing: Money, inventory_exposure: Money, counterparty_risk: Money }
pub struct ValueBridge { pub baseline: Digest32, pub mechanism: CaptureMechanism, pub physical: ClaimRef,
    pub total_surplus: Money, pub owner_allocation: Money, pub owner_cash: Money,
    pub costs_and_risk: CaptureCosts, pub net_after_costs_and_risk: Money,
    pub party_splits: Vec<(CaptureParty, Money)>, pub capture_evidence: EvidenceClass }
// End of S0: fforest-market::value (→ fforest-value, M2) for deal limits, allocation, returns and comps.
pub struct DealCohortCalibration { vintage_cohort: String, interval: Interval<Ratio>, market_state: String,
    realized_cash_vs_appraisal: bool, adjusted_layer: String, evidence: EvidenceClass }
pub enum DealCalibrationMode { ReferenceClassRule { r_tilde: Ratio, n_deals: u32 },
    CohortCalibrated(DealCohortCalibration), ConditionalOnWinning { bidder_model: Digest32 } }
pub struct DealLimits { bid_ceiling: Option<ClaimRef>, ask_floor: Option<ClaimRef>, shading: ClaimRef,
    mode: DealCalibrationMode, reference_class: RefClassRef }
pub struct PriceAllocation { deal: CapitalCandidateId, price: Money, capitalized: Money,
    parts: Vec<(AllocClass, ClaimRef, Money)> }  // Σ parts = price + capitalized, exactly
pub enum AllocClass { Land, Merchantable, PreMerchantable, Roads, Other(String) }
pub enum ValueLabel { Full, PartialValue(String) }
pub struct WealthAttribution { operating_cash: Money, biological_growth: Money, price_land_reval: Money,
    financing: Money, fees: Money, tax: Money, external_capital: Money, total_wealth_change: Money }
pub enum IrrConvention { ReinvestmentRate(RateClaim), CounterfactualShapley, MultiRootUnattributable }
pub struct ReturnDecomposition { wealth: WealthAttribution, irr: Option<Ratio>,
    irr_convention: Option<IrrConvention>, year1_cash_yield: Ratio, operating_yield: Ratio,
    appreciation: Ratio, source: MarkSource }
pub enum MarkSource { Transaction(EvidenceRef), Appraisal(EvidenceRef), Model(ClaimRef) }
pub struct Comp { evidence: EvidenceRef, date: ForestTime, region: RegionRef, rights: RightsBundleRef,
    per_ac: Money, adjustments: Vec<(CompAttr, ClaimRef)>, adjusted: Money }
pub enum CompAttr { MerchInventory, BundledAssets, WorkingCapital, Financing, Access, Easements }
pub struct CompSet { subject: AssetRef, matched: Vec<Comp>, unmatched: Vec<Comp>, mark: Option<ClaimRef> }
// fforest-capital (M4, BD-519): candidates, stage gates and covenants.
pub struct CapitalCandidate { id: CapitalCandidateId, kind: CandidateKind, stages: Vec<StageGate>,
    entity: EntityId, parcels: Vec<ParcelId>, income_class: IncomeClass /* §22.6 */, cashflows: Vec<CashflowLine>,
    rights_retained: Vec<RightsBundleRef>, obligations: Vec<ObligationRef>, kpis: Vec<KpiEffect>,
    reference_class: RefClassRef, after_tax: Option<TaxCashRef>,
    value_ub: Option<ClaimRef>, funds_ub: Option<Vec<Money>> } // objective unit, inflow bounds by budget period
pub enum CandidateKind { Acquire, Retain, Sell, Delay, HbuConvert, Road(RoadCandidateId), Carbon, MillCapex,
    Intensify, Easement, Buyback, Dividend, DebtDraw, Refinance, EquityIssue }
pub enum StageSignal { Market(ObservationKey), Measurement(MeasurementId) }
pub struct StageGate { cost: Money, reveals: Vec<StageSignal>, recourse: Vec<PolicyRef>, approvals: Vec<RoleId> }
pub enum Covenant { DebtToEbitdaMax(Ratio), InterestCoverageMin(Ratio), MinCash(Money) }
pub struct CovenantTest { covenant: Covenant, tranche: TrancheId, dates: Vec<ForestTime> }
// S0 fforest-core::data_contract (BD-700): objective and risk wire DTOs, to RiskPreference.
pub enum MandateKind { Reit, Timo, Family, Crown, Asset }
pub enum ObjectiveDenominator { AggregateEquity, InitialCohortShare { ref_shares: ExactQty,
    split_factor: Ratio }, PerAcre { acres: ExactQty }, ReturnRatio }
pub struct ObjectiveUnit { mandate: MandateKind, horizon: Interval<ForestTime>, basis: MoneyBasis,
    denominator: ObjectiveDenominator }
pub enum ObjectiveAmount { Currency(Money), RatioVal(Ratio) }
pub struct ObjectiveValue { amount: ObjectiveAmount, unit: ObjectiveUnit }
pub struct RiskBudget { alpha: Ratio, max_loss: ObjectiveValue, cohort_ref_shares: Option<ExactQty> }
pub type CvarLimit = RiskBudget; // compatibility alias; mismatched ObjectiveUnit refuses 105/117
// The owner's risk preference (§1.4, ADR-GYM-07; §27.9): TaskContract and DecisionCard embed it.
pub enum RiskPreference { MinimaxVsStatusQuo, WeightedFamily { weights: WeightsDigest, grant: Digest32 } }
// End of S0: fforest-capital (M4, BD-519/BD-522) for financing, constraints and the program.
pub struct DebtTranche { id: TrancheId, balance: Money, rate: RateClaim, amortization: Vec<(ForestTime, Money)>,
    maturity: ForestTime }
pub struct FinancingBase { opening_cash: Money, debt: Vec<DebtTranche>, base_ebitda: ScenarioPathRef,
    shares: ExactQty, basis: MoneyBasis, rates: RatePathId }
pub enum Bound { Min(ExactQty), Max(ExactQty) }
pub struct KpiConstraint { kpi: KpiId, bound: Bound, step: ExactQty }
pub struct Interaction { a: CapitalCandidateId, b: CapitalCandidateId, max_gain: ClaimRef } // objective unit
pub enum MandateTerm { PayoutMin, MaxLeverage, CashFloor, AacCap, FreeGrowing }
pub enum ConstraintRef { Budget(u16), LiquidityFloor, Covenant(u16), Cvar, Kpi(KpiId), Mandate(MandateTerm) }
pub struct DiscreteIncremental { step: ExactQty, delta_u: ClaimRef, per_step: ClaimRef }
pub struct CapitalProgram { entity_graph: EntityGraphRef, financing: FinancingBase,
    candidates: Vec<CapitalCandidateId>, budget: Vec<(Interval<ForestTime>, Money)>, liquidity_floor: Money,
    covenants: Vec<CovenantTest>, cvar: CvarLimit, kpi_constraints: Vec<KpiConstraint>,
    interactions: Vec<Interaction>, objective: MandateCardId, index: ScenarioIndexRef, stability: Stability }
pub enum ProgramStatus { Certified, BoundsOnly, Infeasible }
pub struct ProgramResult { status: ProgramStatus, chosen: Vec<CapitalCandidateId>, value: ClaimRef,
    binding: Vec<ConstraintRef>, shadow: Vec<(ConstraintRef, DiscreteIncremental)>,
    breaches: Vec<(Vec<CapitalCandidateId>, ConstraintRef, ForestTime, Ratio)>, card: CardId }
pub struct Stability { resamples: u32 /* 1,000 ScenarioIndex worlds */, key: PhiloxKey, threshold: Ratio }
```
**Agent view.** `value compare` returns corridors, decomposition, tornado, flips, `PartialValue` if continuation is
unknown, and `next_actions` (`value lev`, `decision card build`). Prints "model value under stated assumptions; not
an appraisal" (OPEN-ENV-1).

### 20.9 Invariants and guards
- **INV-VAL-1** Fee-extinguishing HBU/sale never overlaps timber continuation; partial-rights sales zero only rights
  extinguished under §22.6 `CompatibilityRow` (G-HBU-1; 185).
- **INV-VAL-2** Real cash is discounted at real rates and nominal at nominal; a mix is FFOREST-REF-115/117 (§8).
- **INV-VAL-3** Every value receipt carries an exact replay, age-state value = DCF + continuation (FFOREST-REF-186).
- **INV-VAL-4** CVaR and VaR use joint ScenarioIndex draws only; tails from marginals refuse with P3C's
  FFOREST-REF-123.
- **INV-VAL-5** A selection with frequency < 0.8 over 1,000 resampled ScenarioIndex worlds is labelled fragile, with
  its MC SE (G-CAP-C).
- **G-CAP-REF** An acquisition or disposition without a reference class refuses (FFOREST-REF-187; the G-CAP-A
  analogue). A missing carry term raises §15's FFOREST-REF-147.
- **G-CAP-OPT** Require a dated revealing stage and feasible recourse or the §18.6/§20.3 stopping model.
  Refuse unsupported additive option plugs (189).

### 20.10 Refusals
| Code | Name | Exit | `fix_cmd` or `requires_input` |
|---|---|---|---|
| FFOREST-REF-185 | TerminalValueDoubleCounted | 3 | analyst: deduplicate extinguished rights |
| FFOREST-REF-186 | IdentityReplayFailed | 8 | analyst: reconcile exact identity |
| FFOREST-REF-187 | NoReferenceClass | 3 | `fforest claim refclass list` |
| FFOREST-REF-188 | UnmatchedCompAsMark | 3 | appraisal-data role: supply matched comps |
| FFOREST-REF-189 | OptionValueLaundered | 3 | analyst: register stopping rule or recourse |
| FFOREST-REF-190 | PartialValueAsTotal | 3 | analyst: supply continuation |
| FFOREST-REF-191 | CandidateIncomplete | 3 | capital analyst: complete the candidate or covenant tranche |

### 20.11 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest value lev` | `--regime --rate --carry included\|excluded --basis real` | M1 |
| `fforest value dcf` | `--plan <digest> --continuation <rule> --tornado` | M1 |
| `fforest value compare` | `--alternatives --index` | M1 |
| `fforest value decompose` | `--irr --source transaction\|appraisal\|model` | M2 |
| `fforest value capital candidate add` | `--kind --stages --entity` | M4 |
| `fforest value capital program check` | `--program --bootstrap 1000` | M4 |

### 20.12 Gates and kills
- **GATE-VAL-01 (M1).** Exact rational KA-1a/1b, §15.1 flips, §20.3 timing fixture and FS-1 identity.
  Match §20.1 break-evens. Missing carry → 147, basis mix → 115/117, double continuation → 185 (4 fixtures each).
- **GATE-VAL-02 (M4).** Cache dated candidate × scenario inputs. Reweight whole worlds in 1,000 Philox multinomial
  replicates. Recompute package interactions in each solve. Match enumeration in 20 bounded cases, including ties.
  The timing target uses at most 50 candidates (DESIGN). Match §20.4's shadow KA; two infeasible programs return
  `Infeasible` with a `Blocked` card naming breach and date. Two plants each for incomplete package (191),
  duplicate right (185), absent reference class (187) and option plug (189) refuse. Flag selection
  <800/1,000; unresolved solves leave stability Pending. TARGET ≤10 ms/resample (10 core-s total), measured.
  Above the DESIGN cap of 4.0 core-s per resample, return bounds without a certified ranking.
- **KILL-VAL-1 (M4 [month 24]).** Fewer than 5 matched public transactions within 3 years in the FS-3 region (a
  DESIGN threshold, fixed now). Fallback: income corridors only, no NAV point.

### 20.13 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-VAL-1 | public comps corpus for the FS-3 region, E277 (value lead + §33; M3) | income corridors only |
| OPEN-VAL-2 | Unverified accounting and tax classifications (value lead + §25; M4) | no unsupported tax claims |
| OPEN-VAL-3 | reference class of realized timberland deal outcomes (value lead; M4) | acquisitions refused |

### 20.14 What value does not claim
No appraisal, fair value, tax position or advice; no inflation-hedge or diversification assertion; no calibrated HBU
or carbon proceeds; no NAV point from unmatched comps.

## 26. DecisionCards, the PlanOfRecord and the company tier

§26 owns the economic objects and digest graph. §28 owns ratification and release. `fforest-market::value`
hosts the cards until `fforest-value` at M2 (spine §S9).

### 26.1 What it owns and decisions served
**Owns:** `DecisionCard`s, two-tier split, `PlanOfRecord`/`OperatingPlan`, IPS `MandateCard`s, company KPIs/shadow
prices, G-QOE-1 lint and §25 after-tax scoring interface. **Decisions:** slow choices (rotation, sales, regimes,
roads, capital, HBU, carbon) and annual operating plans; harvest timing is never mandate-eligible. Base EV flip:
`reserve` beats `all_weather` iff `p(disruption) < 15/22` (X3 App. A P2).

### 26.2 Verdicts on method
Choices and alternatives are in §26.7.

### 26.3 The digest graph
Acyclic parent-only chain `PolicyArtifact` (§27 root, ADR-GYM-03) → `PlanCertificate` (§16.4; `quotes`/`reservations`
empty pre-GATE-WOOD-05) → `DecisionCard` (certs, pricing/QuoteBook, `ScenarioIndex`, slate) → `PlanOfRecord` (policy,
per-line cards/certs, tolerance streams, `supersedes`). Changed parents stale descendants (INV-DEC-1; 192, exit 6).
Receipts grant no release authority (INV-GYM-12; INV-P3).

### 26.4 DecisionCard and the two tiers
- **Card.** Compare paired condition outcomes on the frozen slate; loss L_s(a) = V̄₀ − V(a,s), V̄₀ the do-nothing
  weighted mean (§20.4), in a matched `ObjectiveUnit` (currency/per-share/ratio mismatch refuses 105/117).
  **Headline:** highest EV among alternatives with CVaR ≤ IPS `RiskBudget` (`CvarLimit` alias) at its α (§26.6);
  ties go to the dominating alternative, then lower CVaR, then canonical `AltId`; if none qualifies, `Blocked`
  names the least-tail alternative. **Dominance** on joint draws, b over a: `PathwiseDominated` if b ≥ a on every
  draw, strictly on one; `FsdDominated` if weighted quantile Q_b ≥ Q_a everywhere, strict somewhere. `SsdDominated`:
  `∫₀^p Q_b(u)du ≥ ∫₀^p Q_a(u)du` at the union of their cumulative weight breaks (strict at one; linear between).
  `ConditionFragile` (DESIGN) if `a` loses to
  do-nothing in at least half of eligible conditions. The headline is never strictly dominated. KA (DESIGN,
  DERIVATION; four equal draws, α = 0.5): do-nothing [5,5,5,5]; A [2,10,5,6] EV 5.75, CVaR 1.5; B [9,5,6,0] 5.0,
  2.5; C [3,6,6,6] 5.25, 0.5. A FSD- but not pathwise-dominates B; C SSD- but not FSD-dominates B; limit 1.0 picks
  C, 2.0 picks A, B never. Discrete choices show repriced incremental headroom or a labelled LP relaxation dual.
  Alternatives name obligations, kept rights and recourse (INV-DEC-2).
  **Charter & track fields (ADR-CHARTER-01 §1.4; ADR-TRACK-01 §40.1).** Every `DecisionCard` (`FMT-DECCARD-1`)
  carries S0 `track: Track` (`Qualified` | `UnqualifiedResearch`, required on research-track cards; reused by WP-18),
  `gross_opportunity` (reconciled with `ValueBridge.total_surplus`), `value_bridges` (capture by stage),
  `implementation_cost` (`ValueBridge.costs_and_risk.implementation`), registered `risk_preference: RiskPreference`
  (§27.9) bound on `TailField`, required `evidence_class: EvidenceClass` (§7.4 weakest input) and required
  `next_experiment: NextExperiment` (highest-value §14.7/§26.11 VOI action or `NoPositiveVoi` with reason, INV-DEC-2).
  Missing `evidence_class` or `next_experiment` fails construction/decode.
  Render per-option blockers and advisory §28 release paths. In the 4,096-byte summary, put blockers and
  required release path first; overflow returns their counts and an authorized detail reference.
  A 4% chance of $1m loss gives VaR95=$0 and CVaR95=$800k. An unknown tail remains Indeterminate (INV-DEC-3).
- **Tiers.** Quote horizon (OPEN-DEC-2) follows §17.7 admission; strategic compares `PolicyArtifact`s across
  `PriceProcess`, `MarketStructure` and `Adoption` conditions on joint draws under G-DEC-SLATE (§26.9).
- **VOI.** §26.11 builds the §14.7 problem. Only structural invariance proves zero unpriced information value.
  Retrospective comparisons use the committed input anchor and §8 as-of visibility (108 on lookahead).
- **Schedule handoff.** Map quote cards to §16.4 quote horizon (preserve until) and strategic cards to strategic.

| Action class | Estimator | Status |
|---|---|---|
| Dispatch | none yet | Indeterminate; no mandate before GATE-WOOD-03, then only per §28.16 |
| Sale acceptance within a ratified line | tolerance-bounded line exposure | DESIGN, M2 (OPEN-DEC-1) |
| Harvest timing, land sale, easement | none: never mandate-eligible (B7:31) | — |

### 26.5 The PlanOfRecord body: the Operating Plan
`OperatingPlan` (§26.8) is the `PlanOfRecord` body; §28 owns ratification, release, leases and earned autonomy.
- **Scope, prescriptions & programme:** `PlanScope` + `StandClassRule` (forest×site×age×condition + overrides, §15)
  + §17 sale programme (units, windows, form, merch and destinations). Pin line editions and tolerances:
  reserve ≥ index × k on the pinned stream/vintage, volume ± stated %, window ± stated days.
- **Triggers & envelopes:** compile predicates to `PlanTrigger` (pinned claim/vintage/threshold, bounded action;
  unpinned → 197); triggers prepare §28 checks, never releases. `Envelopes` cap clear-cut ac/yr, spend, CVaR,
  counterparties and reversibility (I↔`R3Permanent`, II↔`R2Rotation`, III↔`R0Free`/`R1Bounded`).
- **Economic conformance:** pinned tolerances (INV-DEC-5; 197), §16 row proof and §17.7 admission; §28 release runs
  separately (stale notice invalidates the line).

### 26.6 The company tier
- **Mandate objective (DESIGN; missing → 199).** `U(x,s)` per scenario carries a typed `ObjectiveUnit` (§20.8:
  `InitialCohortShare` or cohort `AggregateEquity` for REIT, `AggregateEquity` `Money` NPV for TIMO/Family/Crown) at
  pinned rate `d_t` and horizon `T`. Separate `DistributableCash` (§25 ADR-ACCT-08, payout constraint only) from
  actual `DeclaredDistribution`, `PaidDistribution`, `RetainedCash` (`= dist_cash − paid_distributions`, in NAV once)
  and equity flows (`ShareIssuance`, `ShareRepurchase`, `CapitalContribution`, `StockSplit`) via
  `ShareCohortRollForward`. `ReitDistNavPerShare` maximizes discounted actual cohort cash (dividends on pay dates +
  repurchases) plus terminal cohort equity: `Σ_t d_t·CohortCash_t + d_T·CohortEquity_T`, with payout ≥ `payout_min`
  on `DistributableCash`, leverage ≤ `max_leverage`, issues per `DilutionRule`; FFO/AFFO are `KpiDef`s on pinned
  `rules_version` [verify per filer], never in U. **KA (DERIVATION, `r6_P3B_checks.py`):** at 0% discount, 1 share,
  open NAV $100, op cash $10, paid $9, retained $1 → close NAV $101, wealth $110 (not $111; $0 payout also $110, not
  $120); 2:1 split, fair-NAV issue/buyback and borrow-and-distribute preserve $110. `TimoNpvAtHurdle`: net-of-fee
  equity cash + exit at hurdle, IRR only on single sign change. `FamilyMultiGen`: after-tax (§25) cash NPV to
  `horizon_end`, cash ≥ `floor` each period. `CrownWithinAac`: cash NPV, harvest ≤ dated AAC, free-growing met. Unset
  terms stay OPEN-DEC-3 (199).
- **Company book.** §25 owns entity eliminations (511), metric bases and the nine QoE thresholds and controls.
- **Company score (DESIGN).** Economic return per split-adjusted initial share = (paid distributions + ΔNAV −
  contributions) ÷ opening NAV, ΔNAV from §25.4 `ValueChange` on the §27.9 mark (each cash dollar counted once).
  Selling at the mark scores zero; cutting below the reservation
  price scores the loss (DERIVATION: −$204.72/ac at $18/t under §20.3's reversion KAT, 0 under its martingale).
  Drain/growth, outlet, recovery and cost `KpiDef`s sit beside the score with scarcity estimates and §20.4 shadow
  prices; none enters it, so pushing one just under a §25.3 threshold earns nothing.
- **Biological capital.** Reconcile inventory and retained rights each period. §27 owns the simulation mark and
  §25 owns tax and FA. The full FS-3 company tier unlocks at M4.

### 26.7 Decisions
- **ADR-DEC-01 — Use the acyclic graph in §26.3.** *Why:* Policies, certificates, cards and plans depend one way,
  so each stores only its parents' digests. A superseded parent then stales every descendant (192), which
  ratification audit needs.
  *Rejected:* Mutable plans can change under their signature. Cyclic digests cannot be computed.
- **ADR-DEC-02 — Use separate quote and strategic tiers.** *Why:* Inside offer expiry, choices commit to real prices
  and capacity; beyond it, the owner picks policies that react to prices not yet seen. The tiers need different
  pricing modes and evidence.
  *Rejected:* A single tier treats hypothetical future spot prices as current offers.
- **ADR-DEC-03 — Freeze the slate and lead with EV/CVaR and leave-one-out.** *Why:* Minimax regret changes its
  winner when an irrelevant option is added (§26.12 decoy), while EV under a CVaR limit does not. Freezing stops
  slate edits after results, and leave-one-out shows reliance on any one alternative.
  *Rejected:* Minimax regret depends on irrelevant options. Refreezing after results invites selection.
- **ADR-DEC-04 — Carry estimated tails or an Indeterminate path.** *Why:* VaR95 can be $0 while CVaR95 is $800k
  (§26.4). A card carries a tail with its estimator, or Indeterminate with the path to one, which never passes a
  ceiling.
  *Rejected:* VaR-only ceilings hide tail size. A silent fallback fabricates an estimator (193).
- **ADR-DEC-05 — Use OperatingPlan as the PlanOfRecord body.** *Why:* The body rehearsed in Sim is the body ratified
  and released (IW-05). Rehearsal therefore tests the tolerances, triggers and conformance that release enforces.
  *Rejected:* Separate Sim and deployment schemas let rehearsal pass fields release never checks.
- **ADR-DEC-06 — Type the mandate objectives.** *Why:* A REIT, a TIMO, a family and a Crown licensee maximize
  different quantities under different constraints (E194). Typing each with its rate, horizon and constraints
  (§26.6) makes the target explicit, and a missing term refuses (199).
  *Rejected:* One fixed objective hides whose economics the solver optimizes.
- **ADR-DEC-07 — Gate recurring scores with §25 QoE controls.** *Why:* An agent scored on recurring earnings can
  raise them by selling land, overcutting or deferring reforestation (E237). Running the nine checks first, with
  flagged items refused, removes that reward.
  *Rejected:* Advisory flags leave the reward in place for an optimizer to take (198).
- **ADR-DEC-08 — Score frozen policy and plan artifacts.** *Why:* A digested artifact replays exactly and is audited
  later (§27). It is scored across thousands of worlds at fixed cost, with the agent's reasoning done before freeze.
  *Rejected:* Per-step model calls multiply cost by worlds × steps and break deterministic replay.
- **ADR-DEC-09 — Apply §17.7 to quote recourse.** *Why:* Quote-horizon recourse uses real offers, slots and crews,
  whose expiry and capacity decide feasibility. Until GATE-WOOD-05, recourse is checked at fixed prices only and
  GATE-DEC-01 records quote recourse as untested.
  *Rejected:* Synthetic receipts cannot show headroom, so feasibility would be invented (162).

### 26.8 Types and interfaces (DESIGN)
Persisted: `DecisionCard`, `OperatingPlan`, `PlanOfRecord`, `PlanLine`, `MandateCard`, `CompanyPeriod`
(FMT-DECCARD-1).
```rust
// fforest-market::value (→ fforest-value, M2). PlanOfRecord ratification and line release: §28.
pub struct AltId(pub String);                // canonical alternative key within a DecisionCard slate
pub struct Signoff { role: RoleId, principal: Principal, act: Digest32, at: ForestTime }
pub struct DecisionCard { id: CardId, track: Track, question: String, owner: RoleId, as_known_at: ForestTime,
    tier: CardTier, parents: Vec<Digest32>, alternatives: Vec<Alternative>, headline: Headline,
    gross_opportunity: Vec<(AltId, ClaimRef)>, value_bridges: Vec<(AltId, ValueBridge)>,
    implementation_cost: Vec<(AltId, Money)>, condition_matrix: Vec<(WorldConditionId, AltId, ClaimRef)>,
    dominance_flags: Vec<(AltId, DominanceFlag)>, capital_shadow_price: Option<ClaimRef>, regret: RegretTable,
    flips: Vec<Flip>, voi: Vec<VoiEstimate>, next_experiment: NextExperiment,
    risk_preference: RiskPreference, tail: TailField, evidence_class: EvidenceClass, uu: Vec<UuTermRef>,
    monitors: Vec<MonitorRef>, kill_gates: Vec<GateRef>, forecasts: Vec<ForecastRef>,
    blocking_obligations: Vec<(AltId, ObligationRef)>, required_release_path: Vec<(AltId, ReleasePath)>,
    one_screen_summary: String, colour: Color, signoffs: Vec<Signoff>, refusals: Vec<RefusalRef>,
    digest: Digest32 }
pub enum NextExperiment { Selected(VoiEstimate),
    NoPositiveVoi { reason: String, best_checked: Option<VoiEstimate> } }
pub enum ReleasePath { Harness, RatifiedPlanLine, Mandate, Token, Dual, Blocked }
pub enum DominanceFlag { PathwiseDominated { by: AltId }, FsdDominated { by: AltId }, SsdDominated { by: AltId },
    ConditionFragile { loss_share: Ratio } }
pub struct RegretTable { rows: Vec<(AltId, ClaimRef)> }
pub struct Flip { variable: String, threshold: ClaimRef, from_alt: AltId, to_alt: AltId }
pub struct EstimatorPath { required_gate: GateId, missing_inputs: Vec<String> }
pub enum CardTier { QuoteHorizon { until: ForestTime, pricing: PricingMode },
    Strategic { conditions: Vec<WorldConditionId> } }
pub enum PricingMode { FixedPrice { prices: Vec<FixedOutletPrice>, shocks: Vec<MarketEventRef> },
    QuoteBook(QuoteBookId) }
pub struct Alternative { id: AltId, kind: AltKind,
    recourse: PolicyRef, obligations: Vec<ObligationRef>, rights_retained: Vec<RightsBundleRef> }
pub enum AltKind { DoNothing, BuyEvidence(MeasurementId), Plan, Policy }
pub struct Headline { choice: HeadlineChoice, ev: ClaimRef, cvar: ClaimRef, limit: CvarLimit,
    loo_stable: Vec<(AltId, bool)>, slate: Digest32 }
pub enum HeadlineChoice { Chosen(AltId), Blocked { least_tail: AltId } }
pub enum TailField { Estimated { risk_preference: RiskPreference, var95: ClaimRef, cvar95: ClaimRef,
    breach_prob: ClaimRef, bounds: ClaimRef, estimator: EstimatorId },
    Indeterminate { risk_preference: RiskPreference, path: EstimatorPath } }
pub struct PlanScope { entity: EntityId, tracts: Vec<TractId>, period: Interval<ForestTime>, next_epoch: ForestTime }
pub struct StandClassRule { class_key: String, regime: RegimeId, overrides: Vec<(StandId, RegimeId)> }
pub enum TriggerPredicate {
    PriceBelowBand { observation: ObservationKey, band: PriceBand, reservation: Option<Digest32> },
    DamageAboveBa { threshold: Ratio, window_days: u16 }, OutletLost { product: ProductSpec, max_haul_mi: u16 },
    ContractorStressed { id: ContractorId } }
pub enum TriggerAction { DeferHarvest { max_years: u8 }, DeferThinning, PrepareSalvage { deadline_days: u16 },
    RerouteContingency { swap_id: String } }
pub struct PlanTrigger { id: String, source: ClaimRef, line: PlanLineId, when: TriggerPredicate, then: TriggerAction }
pub enum ContingencyKind { WetWeather, Salvage, MillOutage }
pub struct Contingency { id: String, kind: ContingencyKind, units: Vec<UnitId> }
pub struct OperatingPlan { scope: PlanScope, prescriptions: Vec<StandClassRule>, programme: Vec<PlanLine>,
    triggers: Vec<PlanTrigger>, contingencies: Vec<Contingency>, envelopes: Envelopes, cards: Vec<Digest32>,
    policy: PolicyDigest, digest: Digest32 }
pub struct PlanOfRecord { digest: PlanDigest, version: u32, supersedes: Option<PlanDigest>, world: WorldKind,
    period: Interval<ForestTime>, body: OperatingPlan, recipients: Vec<RecipientRef>, salted_commitment: Digest32 }
pub struct PlanLine { id: PlanLineId, action: ActionClassId, qty: QtyBand, window: Interval<ForestTime>,
    tolerances: LineTolerances, editions: Vec<RuleEditionId>, certificate: Digest32,
    reservations: Vec<ReservationId> }
pub enum TolKind { Floor, Band }
pub struct LineTolerances { price: Option<Tolerance>, volume: Option<Ratio>, window_days: Option<u16> }
pub struct Tolerance { stream: StreamId, vintage: VintageRef, k: Ratio, kind: TolKind }
pub enum SpendCat { Silviculture, Roads, Logging, Acquisition, Capex, Other(String) }
pub struct Envelopes { clearcut_ac_per_yr: ExactQty, spend_caps: Vec<(SpendCat, Money)>, cvar: CvarLimit,
    counterparties: Vec<Party>, irreversibility: Vec<Reversibility> }
// The IPS (§28 Mandate is separate; Mandate.tail_ceiling compares on identical ObjectiveUnit, else 105/117).
pub struct MandateCard { entity: EntityId, objective: MandateObjective, cvar: RiskBudget,
    certification: Vec<SchemeRef>, carbon: CarbonStance, hbu: HbuPolicy, distribution: DistributionPolicy }
pub struct DistributableCash(pub Money); // payout-capacity KPI/constraint from §25 ADR-ACCT-08; not shareholder cash
pub enum EquityFlow { DeclaredDistribution { amount: Money, pay_date: ForestTime },
    PaidDistribution { amount: Money, pay_date: ForestTime }, RetainedCash(Money),
    ShareIssuance { shares: ExactQty, price: Money, at: ForestTime },
    ShareRepurchase { shares: ExactQty, price: Money, at: ForestTime },
    CapitalContribution { amount: Money, at: ForestTime }, StockSplit { ratio: Ratio, at: ForestTime } }
pub enum CohortPolicy { InitialShare { split_factor: Ratio },
    InitialCohort { ref_shares: ExactQty, participation: Ratio } }
pub struct ShareCohortRollForward { opening_shares: ExactQty, closing_shares: ExactQty, opening_nav: Money,
    closing_nav: Money, flows: Vec<EquityFlow>, cohort: CohortPolicy }
pub enum MandateObjective {
    ReitDistNavPerShare { rate: RateClaim, payout_min: Ratio, max_leverage: Ratio, dilution: DilutionRule,
        cohort: CohortPolicy, horizon_end: ForestTime },
    TimoNpvAtHurdle { exit: ForestTime, hurdle: RateClaim, fees: FeeSchedule },
    FamilyMultiGen { floor: Money, rate: RateClaim, horizon_end: ForestTime },
    CrownWithinAac { aac: ClaimRef, rate: RateClaim, free_growing: Vec<ObligationRef> } }
pub enum FeeBase { Committed, Nav }
pub struct FeeSchedule { mgmt: Ratio, base: FeeBase, carry: Ratio, carry_hurdle: RateClaim }
pub enum DilutionRule { NoIssue, AtNav, AtMarket { max_discount: Ratio } }
pub enum CertScheme { Fsc, Sfi, Pefc }
pub struct SchemeRef { scheme: CertScheme, standard: RuleEditionId }
pub enum CarbonStance { None, CompatibleOnly, Active { min_price: Money } }
pub enum HbuPolicy { Never, Screen { min_premium: Ratio }, Active }
pub struct DistributionPolicy { min_payout: Option<Ratio>, max_payout: Option<Ratio>, every_months: u8 }
pub struct CompanyPeriod { entity_graph: EntityGraphRef, period: PeriodId, basis: MoneyBasisId,
    roll_forward: ValueChangeRef,
    cash_bridge: Option<Digest32>, // FMT-CASHBRIDGE-1 (§25.4) on identical (period, basis); None until M4
    score: EconomicReturn, kpis: Vec<(KpiId, ClaimRef, Option<ClaimRef>)>,
    qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>, after_tax: Option<Digest32> }
pub struct EconomicReturn { distributions: Money, delta_nav: Money, contributions: Money, opening_nav: Money,
    per_share: ClaimRef, mark: MarkSource }
// KpiId, KpiDef, KpiFormula, KpiRuleEdition and KpiEffect live in fforest-market::market (K), rows in
// registries/kpis.toml (FMT-KPI-1, BD-583); §18.9 cards, §25.3 CashBridge/QoE and P4 use them.
pub struct KpiId(String);  // a KpiDef's registered key
pub enum KpiRuleKind { Kpi, CashBridge, QoePack }
pub struct KpiRuleEdition { pub id: RuleEditionId, pub kind: KpiRuleKind,
    pub effective_start: CivilDate, pub effective_end: CivilDate }  // inclusive civil window; else 512
pub struct KpiDef { id: KpiId, formula: KpiFormula, per: MeasurandId, basis: MoneyBasis,
    rules_version: Option<RuleEditionId> /* FFO, AFFO */, excludes: Vec<u8> /* §25.3 classes */,
    higher_is_better: bool }
pub enum KpiFormula { Ratio { num: MetricRef, den: MetricRef }, Sum(Vec<MetricRef>), Claim(ClaimRef) }
pub struct KpiEffect { kpi: KpiId, delta: ClaimRef, at: ForestTime }  // on a §20.8 CapitalCandidate
// S0 fforest-core::data_contract (BD-700): QoE wire DTOs. M4 fforest-acctpack (§25.3) emits the report; the E/U
// driver injects it into G-QOE-1 and fforest-capital, so neither imports fforest-acctpack (§31.5).
pub enum ValuationBasis { BookHistoricalCost, ManagementEconomicValue, TaxTimberBasis, ReplacementCost,
    NetRealizableValue }
pub enum QoeFindingKind { Diagnostic, Misclassification, PolicyBreach, ModelUnknown, EvidenceFailure }
pub struct QoeFlag { class: u8, kind: QoeFindingKind, basis: ValuationBasis, metric: ClaimRef, threshold: ClaimRef,
    rules_version: RuleEditionId } // §25.3; only Misclassification/PolicyBreach refuse 198 in recurring metrics
pub struct QoeCheckReport { entity: EntityId, period: PeriodId, rules_version: RuleEditionId, basis: MoneyBasisId,
    window: Interval<ForestTime>, classes: [Vec<QoeFlag>; 9] /* index = class − 1; empty = clear */, pack: Digest32 }
```
**`registries/kpis.toml` (`FMT-KPI-1`, `BD-583`).** §30.6 TOML `[[kpi]]` (`id`, `formula`, `per`, `basis`, optional
`rules_version`, `excludes`, `higher_is_better`) and `[[rule_edition]]` (`id`, `kind` in `Kpi|CashBridge|QoePack`,
`effective_start`, `effective_end` `YYYY-MM-DD`); P-8 JSON hashed under `derive_key("FMT-KPI-1")`. A `rules_version`
fits `period` iff its `[[rule_edition]]` matches `kind` and `effective_start <= civil_end(period) <= effective_end`;
missing version/basis or out-of-range refuses 512/3. `BD-222` builds `CompanyPeriod` in `FMT-DECCARD-1`
(`cash_bridge: None` at M2); M4 `BD-515`/`BD-524` resolve `FMT-CASHBRIDGE-1`.
**Agent view.** Inspect shows evidence gaps, blockers and advisory release path per option, and the bounded
summary. Rebuild stale parents and use `plan check` for line conformance.

### 26.9 Invariants and guards
- **INV-DEC-1** Every card, policy and plan names current parent digests; a stale parent refuses.
- **INV-DEC-2** Every card has do-nothing and `buy_evidence` alternatives, or states why no evidence can arrive in
  time.
- **INV-DEC-3** Every card carries an estimated `TailField` or `Indeterminate{path}`; Indeterminate ranks above
  every ceiling (INV-AUTH-5).
- **INV-DEC-4** No field on a card or plan grants authority; authority comes only from §28 ratification and release.
- **INV-DEC-5** Plan-line tolerances name a stream, vintage and coefficient; recurring metrics exclude QoE flags.
- **INV-DEC-6** A quote-tier card's `PricingMode` is `FixedPrice` unless a GATE-WOOD-05 admission record exists for
  the cited QuoteBook.
- **G-DEC-SLATE** The slate is frozen and digested before evidence, and any change re-freezes it (194); every
  headline carries leave-one-out stability (drop each alternative in turn and re-choose).
- **G-DEC-HINDSIGHT** Retrospective cards use only information at or before `as_known_at`.
- **G-QOE-1.** The plan's one QoE lint: before recurring KPIs and company scores, read the injected S0
  `QoeCheckReport` of the nine §25.3 pack checks (their only home) on the same entity, period, `rules_version`, basis
  and trailing window; a missing or mismatched report leaves recurring metrics `ModelUnknown`. Only
  `Misclassification` and `PolicyBreach` findings refuse recurring metrics (`198`); `Diagnostic` basis divergences
  (e.g. historical-cost book inventory vs current price, class 6) and `Indeterminate` (`ModelUnknown`/
  `EvidenceFailure`) checks are reported without false refusal, and full economic wealth continues scoring bad
  policies so refusals cannot mask poor outcomes.

### 26.10 Refusals
192 and 194 carry `stale_refs` and require rebuilding or re-freezing before retry. Remedy rules are §17.11's.
Retired: 196 → P2 108.

| Code | Name | Exit | `fix_cmd` or `requires_input` |
|---|---|---|---|
| FFOREST-REF-192 | ParentDigestSuperseded | 6 | `fforest plan status <p>` |
| FFOREST-REF-193 | NoTailEstimator | 3 | `fforest decision inspect <c>` |
| FFOREST-REF-194 | SlateChangedUnfrozen | 6 | card author: re-freeze stale_refs |
| FFOREST-REF-195 | RequiredAlternativeMissing | 3 | card author: add baseline or evidence path |
| FFOREST-REF-197 | ToleranceUnpinned | 3 | `fforest plan check --plan <p>` |
| FFOREST-REF-198 | QoeFlagInRecurring | 3 | `fforest decision kpi --entity <e> --period <p> --lint` |
| FFOREST-REF-199 | NoMandateObjective | 3 | mandate owner: attach objective |

### 26.11 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest decision card build` | `--tier quote\|strategic --pricing fixed\|quote-book` (§17.7) | M2 |
| `fforest decision card list` | authorized cards at the selected anchor | M2 |
| `fforest decision inspect` | `<id> --stability --regret --one-screen` | M2 |
| `fforest decision voi` | Select cards below, `--measurement <id>`, optional `--stands <ids>` and sizes | M2 |
| `fforest plan list\|show\|status` | scoped list; show/status take `<id>`; status includes leases | M2 |
| `fforest plan draft\|check\|diff` | `--from-policy <id>` / `--plan <id>` / `--from <id> --to <id>` | M2 |
| `fforest plan packet` | `<plan-digest> [--max-bytes <n>]` capped at 4,096 B | M2 |
| `fforest decision kpi` | `--entity <id> --period <period> --lint` | M4 |

For `fforest decision voi`, select one: `--card <id>`, `--cards <ids>` (comma-separated), or `--ownership` (all
authorized cards at the bound ownership and anchor). Both VOI verbs use the same selectors and `--sizes <n>,…`.
Freeze canonical card ids, rules, actions, stands and measurement key. In §14.7's `VoiProblem`, `value(a,p,late)`
prices each particle under §20 at decision time. `choose(w, late)` runs the frozen rule on now values for `false`
and lead-time values for `true`. `reads_weights` records whether the rule uses w. Hash inputs and cost/lead-time
edition into the problem id. Pass the §29 async flags and return one estimate per size. Missing error model: 714.

### 26.12 Gates and kills
- **GATE-DEC-01 (M2, mo 9–12), recourse.** `144` held-out Sim cases = `36` configs × `4` disruptions (≥1 compound).
  Unit = config: fails if any instance misses (`gap > 5%·max($1, exact−checked_hold)` or false infeasible). Pass
  ≤4/36 failing configs and 0 false feasible. OC (App. D.6): success rates 0.95→0.968, 0.80→0.127, 0.75→0.034.
  At four failures the one-sided 95% Clopper–Pearson failure bound is 23.6%.
  Pre-GATE-WOOD-05 covers strategic and fixed-price quote tiers only; quote recourse re-runs on an admitted
  `QuoteBook`.
- **GATE-DEC-02 (M2).** In the two-state decoy fixture, idle=(0,0), reserve=(70,45), all-weather=(55,52);
  adding (20,100) changes the minimax-regret winner from reserve (7) to all-weather (48), while incumbent
  EV and CVaR comparisons remain unchanged. Check 12 leave-one-out views. §14.7 matches KA-6 (Appendix D.9),
  six structural no-flip cases and six Indeterminate sign cases. Six unadmitted quote books refuse 162.
  The summary replays byte-identically and fits 4,096 B. Authorized list/show/status return the same plan anchor.
- **GATE-DEC-03 (M2).** Supersede five anchored fields on each of the four digest-graph artifacts; 20/20 stale
  requests refuse 192, and an unmutated graph replays identically (deterministic).
- **GATE-DEC-04 (M4).** Alias of §25.7 GATE-ACCT-02, which owns the pass rule and fixture counts. P3B supplies the
  FS-3 company-period fixtures, and G-QOE-1 feeds it the same record and the 198 refusal evidence.
- **KILL-DEC-1.** GATE-DEC-01 fails. Fallback: slow decisions are compared only as certified plans with explicit
  hold or defer policies, envelope ranking becomes advisory, and the tier split stays.
- **BET-DEC-1.** Two-tier contingent policies beat the best certified fixed plan on stressed FS-1 worlds by more
  than the GATE-DEC-01 margin. Falsified if GATE-DEC-01 passes but the gain CI covers zero on the pre-registered
  stress conditions; the quote-tier half of the bet is unscored until GATE-WOOD-05.

### 26.13 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-DEC-1 | exposure estimator for in-plan sale acceptance (decision lead + §28; M2) | Indeterminate; ineligible |
| OPEN-DEC-2 | quote horizon (2 yr vs offer expiry; §17.9 `ValidityWindows`; non-binding; M2) | 2 yr fixed price |
| OPEN-DEC-3 | FS-3 entity templates and mandate objectives (decision lead + §25; M3) | pre-tax, "entity-unaware" |

### 26.14 What it does not claim
Cards and plans carry no release authority (§28). Real stays closed in-program. Contingent claims require their
quote and recourse gates. Company scores use §25's QoE and tax controls.

```PART-REGISTERS
# P3B allocates FFOREST-REF-160…199 inside the spine §S10 100–199 block. D-12 gating: ADR-WOOD-09, GATE-WOOD-05.
# Basis, conversion, domain, identifiability and money-basis misuse raise P2's 102/104/105/106/107/109/115/117/210;
# missing carry raises P3A's 147; QoE detection and intercompany elimination are P3C's (GATE-ACCT-02, 511).
# Tombstones preserve owner codes; 165 and 173 specialise P2's 101. 160–199 is full: an infeasible CapitalProgram
# is a ProgramResult status with a Blocked card (§20.4), not a refusal.
ADR-WOOD-01 | Contracts are state machines with explicit risk assignment | 17.8
ADR-WOOD-02 | Bucking is a downstream DAG DP; FrankenSim supplies evidence only | 17.8
ADR-WOOD-03 | One reservation ledger per physical capacity, atomic and idempotent | 17.8
ADR-WOOD-04 | No emergency sink; stranded wood is degrading inventory | 17.8
ADR-WOOD-05 | Southern cost priors regional, ModelledUncalibrated ±25%; BC equations shape-only | 17.8
ADR-WOOD-06 | MarketObservation never converts to an OutletOffer (type level) | 17.8
ADR-WOOD-07 | Shared-row checker plus separability certificate is the joint default (M2; M1 not_certified) | 17.8
ADR-WOOD-08 | Network simplex inside linear domain; scheduling, ChokepointDes and replay when coupled | 17.8
ADR-WOOD-09 | Offer/QuoteBook/reservation types DESIGN-only; machinery gated on Shadow/MVC-2 data (D-12) | 17.8
INV-WOOD-1 | Lot conservation through custody | 17.10
INV-WOOD-2 | One ledger per physical capacity; no double reservation | 17.10
INV-WOOD-3 | Price × quantity requires identical product basis | 17.10
INV-WOOD-4 | Volume leaves by delivery/Dispose/degrade; DisputeLedger splits custody/title/claim/rec/loss | 17.10
INV-WOOD-5 | Lump-sum exposes no per-load lever; one stem per pattern per draw | 17.10
INV-WOOD-6 | Every offer and reservation traces to an admitted QuoteBook or a signed contract | 17.10
G-OFFER-1 | No observation or world-spec draw fills an OutletOffer slot | 17.10
G-SEP-1 | Every-draw row receipt (M2), fixed prices; expectation or dominance + benchmark; M1 not_certified | 17.10
FFOREST-REF-160 | Per-load action under lump-sum, or one stem in two patterns per draw (exit 3) | 17.11
FFOREST-REF-161 | Offer prerequisite unmet or spec mismatch; expiry is P4 324 / P2 214 (exit 3) | 17.11
FFOREST-REF-162 | Observation, world draw or unadmitted feed used as an offer (exit 3) | 17.11
FFOREST-REF-163 | Booking an unbookable route: closed node, or road class before `ready_at` (exit 3) | 17.11
FFOREST-REF-164 | Retired: see P4 §28.14 FFOREST-REF-313 and 327, P2 §12.5 FFOREST-REF-214 StaleBasis (exit 6) | 17.11
FFOREST-REF-165 | Lot conservation broken; specialises P2 101 (exit 8) | 17.11
FFOREST-REF-166 | Gap beyond the hop bound; names the highest-VOI separating measurement (exit 4) | 17.11
FFOREST-REF-167 | Merchantable volume vanishes (exit 3) | 17.11
FFOREST-REF-168 | Retired: see P2 §7.5 FFOREST-REF-210 NoClaimInDomain, edge domain.region (exit 3) | 17.11
FFOREST-REF-169 | Contract terms incomplete (exit 3) | 17.11
GATE-WOOD-01 | KnownAnswer: M1 woodflow known answers: 36/36 exact, 36/36 planted refusals | 17.13
GATE-WOOD-02 | KnownAnswer: M3 separability at fixed prices: 24 instances, 0 false feasibility | 17.13
GATE-WOOD-03 | Reconciliation: Dispatch (= B4-DISPATCH; conditional on OPEN-WOOD-1, NotApplicable if unadmitted): ≥ 21/24 in 95% intervals | 17.13
GATE-WOOD-04 | Discipline: Reservation atomicity (conditional on OPEN-WOOD-1, NotApplicable if unadmitted): 24 schedules, 0 double/deadlock | 17.13
GATE-WOOD-05 | Discipline: Executable-machinery admission (conditional on OPEN-WOOD-1): Shadow/MVC-2 feed on ≥ 24 windows | 17.13
KILL-WOOD-1 | Bucking moves < $1/t → fixed sort table, DP as oracle | 17.13
KILL-WOOD-2 | Southern cost prior misses delivered-only top-down check → elicited ASSUMED prior | 17.13
OPEN-WOOD-1 | Shadow feed (lead + §33, M2). Default: fixed prices and shocks | 17.14
OPEN-WOOD-2 | Southern cut and haul (woodflow, M1). Default: uncalibrated ±25% band, $0/t breakeven margin | 17.14
OPEN-WOOD-3 | Cost-plus evidence (woodflow, M2). Default: Sim only, outside baselines | 17.14
OPEN-WOOD-4 | Bidder effect (woodflow, M3). Default: stress counts 1/2/4/8 with §17.3 Sim auctions | 17.14
OPEN-WOOD-5 | Decay evidence (woodflow + §21, M2). Default: §17.6 Sim curves only | 17.14
OPEN-WOOD-6 | Road cost by class pair (woodflow + §13, M2). Default: uncalibrated ±25% band | 17.14
FMT-OFFER-1 | Persisted SaleContract, FixedOutletPrice, OutletOffer, QuoteBook, FreightCard | 17.9
FMT-LOT-1 | Persisted Lot, CustodyEvent, DispatchReservation, Reconciliation/Recognition/Invoice/Tax/Settlement | 17.9
FMT-PRODUCT-1 | `registries/products.toml` ProductSpec/MaterialIdentity/SalesSku (P-8 `derive_key`) | 17.4
ADR-MILL-01 | Mills deferred to M2; fixed-price outlets before then | 18.8
ADR-MILL-02 | Four-layer process cards with validity box and RatedCapacityEnvelope (CapacityTriple alias) | 18.8
ADR-MILL-03 | Gross margin for dispatch; full cash cost and capex for run/idle/close | 18.8
ADR-MILL-04 | Control-volume conservation (mechanical dry/water; reactive mass/elem/energy); residue impacts | 18.8
ADR-MILL-05 | Kiln physics is a Worker study; surface only after gate | 18.8
ADR-MILL-06 | Paper and converting as fibre demand cards only | 18.8
ADR-MILL-07 | Internal transfers valued at market and at reported cost | 18.8
INV-MILL-1 | Control-volume balance: MechanicalDrying (dry/water/add), ReactiveStoichiometric (mass/elem/E) | 18.10
INV-MILL-2 | No extrapolation outside validity box or furnish set (P2 REF-210) | 18.10
INV-MILL-3 | Gains credited only up to the next binding stage's headroom | 18.10
INV-MILL-4 | Idle carries preservation, labour, restart and deterioration | 18.10
INV-MILL-5 | RatedCapacityEnvelope pinned to CapacityBasis (nominal rated_nameplate, physical_max); cost bases | 18.10
G-RESIDUE-1 | Unique PhysicalDisposition per lot and no duplicate service_id in EconomicImpactVector (172) | 18.10
FFOREST-REF-170 | Retired: see P2 §7.5 FFOREST-REF-210 NoClaimInDomain, edge domain.furnish (exit 3) | 18.11
FFOREST-REF-171 | Capacity triple missing or out of order (exit 3) | 18.11
FFOREST-REF-172 | Residue double-counted (exit 3) | 18.11
FFOREST-REF-173 | Fibre balance fails to close; specialises P2 101 (exit 8) | 18.11
FFOREST-REF-174 | Gain credited beyond the binding stage (exit 3) | 18.11
FFOREST-REF-175 | Wrong cost basis for the decision (exit 3) | 18.11
FFOREST-REF-176 | Kiln surface without a GATE-MILL-02 record, or cited for control/energy claims (exit 3) | 18.11
FFOREST-REF-177 | Idle valued as costless (exit 3) | 18.11
GATE-MILL-01 | KnownAnswer: M2 mill known answers: §18.5's 16 cells, binding stage, option KA; 12/12 refusals | 18.13
GATE-MILL-02 | Reconciliation: M3 kiln (= B4-KILN) after OPEN-MILL-1: ≥ 17/20 within ±2 pp, mass closure 20/20 | 18.13
GATE-MILL-03 | KnownAnswer: M2 balance: MechanicalDrying & ReactiveStoichiometric closures, recycle loop, 12/12 refusals | 18.13
KILL-MILL-1 | Kiln gate fails or no data → empirical envelope only | 18.13
KILL-MILL-2 | No publicly bounded FS-3 mill card → synthetic analogs | 18.13
OPEN-MILL-1 | Held-out charges (mill + §32, M3). Default: empirical envelope | 18.14
OPEN-MILL-2 | Sorption closure (mill + §32, M2). Default: 535 if undeclared | 18.14
OPEN-MILL-3 | FS-3 mill capacity (mill + §33, M3). Default: FMT-MILLU-1 analogs | 18.14
OPEN-MILL-4 | Efficient scale and permits (mill, M4). Default: no siting claim | 18.14
FMT-MILLCARD-1 | Persisted mill cards, kiln envelope/surface and fibre balance | 18.9
ADR-MKT-01 | Three market layers; Layer 1 fixed price + shocks pre-QuoteBook; Layer 2 world conditions from M1 | 19.8
ADR-MKT-02 | TTPT sole Southern anchor, monitor-only inside 24 months; LDAF VAL | 19.8
ADR-MKT-03 | Price process is a world family with a random-walk control | 19.8
ADR-MKT-04 | Trade measures typed with status and effective date | 19.8
ADR-MKT-05 | Licensed series never stored | 19.8
ADR-MKT-06 | No financial hedging before M4 | 19.8
ADR-MKT-07 | Market-power claims need independent evidence | 19.8
INV-MKT-1 | Forecast target on the stream's reporting support | 19.10
INV-MKT-2 | Layer-2/3 prices carry condition id and NotCalibrated | 19.10
INV-MKT-3 | Only implemented measures in Real-anchored worlds | 19.10
INV-MKT-4 | No point elasticity from aggregates | 19.10
INV-MKT-5 | Random-walk control in timing-sensitive confirmations | 19.10
FFOREST-REF-178 | Timing-sensitive task without a NearRandomWalk condition, refused at freeze (exit 3) | 19.11
FFOREST-REF-179 | Layer-2/3 price unlabelled or called calibrated (exit 3) | 19.11
FFOREST-REF-180 | Announced measure applied as implemented (exit 3) | 19.11
FFOREST-REF-181 | VAL stream (LDAF) used to fit or calibrate (exit 3) | 19.11
FFOREST-REF-182 | Benchmark as exposure without basis bridge (exit 3) | 19.11
FFOREST-REF-183 | Unsupported market-power claim (exit 3) | 19.11
FFOREST-REF-184 | Financial hedge before milestone or without spec (exit 3) | 19.11
GATE-MKT-01 | Reconciliation: M4 TTPT monitor: ≥10 eligible releases, ≥90% roster resolved; report missed cadence | 19.13
GATE-MKT-02 | Reconciliation: M4 market recheck of GATE-FCST-03's registered auction-lane status | 19.13
GATE-MKT-03 | KnownAnswer: M1 observable forecast vs CausalEventDesign test (ADR-FCST-06 informative/multinomial null) | 19.13
KILL-MKT-1 | All identified families excluded → exogenous shocks with bounds; confounded signs keep families | 19.13
OPEN-MKT-1 | TTPT product/counts (market + §33, M0). Default: OPEN-FCST-3's 5 products, unweighted | 19.14
OPEN-MKT-2 | AR7 amendment and §232 HTS stack (market + §33, M1). Default: verified AR7, uncertain stack Sim | 19.14
OPEN-MKT-3 | TPO distance (lead + §33, M2). Default: falsifier NotRun | 19.14
OPEN-MKT-4 | Hedge specs/liquidity (market, M4). Default: no financial hedge | 19.14
FMT-MKTOBS-1 | Persisted MarketObservation, TradeMeasure, ResponseFamily (ResponseModel), MarketEvent | 19.9
ADR-VAL-01 | LEV and continuation counted once, in rationals | 20.7
ADR-VAL-02 | Carry is a declared term of every known answer | 20.7
ADR-VAL-03 | Real-anchored worlds use finite or stochastic continuation | 20.7
ADR-VAL-04 | Comps support scenarios, not point marks, unless matched | 20.7
ADR-VAL-05 | One CapitalCandidate type on one ScenarioIndex | 20.7
ADR-VAL-06 | fforest-capital unlocks at M4 | 20.7
ADR-VAL-07 | Every return claim decomposed (yield, appreciation, mark source) | 20.7
INV-VAL-1 | Continuation excludes extinguished rights; compatible retained rights remain | 20.9
INV-VAL-2 | Real/nominal basis consistency (P2 REF-115/117) | 20.9
INV-VAL-3 | Value receipts carry exact identity replay | 20.9
INV-VAL-4 | CVaR/VaR on joint draws only | 20.9
INV-VAL-5 | Selection frequency < 0.8 over 1,000 world resamples labelled fragile | 20.9
G-CAP-REF | Acquisition or disposition requires a reference class | 20.9
G-CAP-OPT | Option requires a revealing stage and recourse or a registered stopping model | 20.9
G-HBU-1 | No continuation on acres an HBU sale extinguishes | 20.5
FFOREST-REF-185 | Terminal value double-counted (exit 3) | 20.10
FFOREST-REF-186 | Identity replay missing or failing (exit 8) | 20.10
FFOREST-REF-187 | Acquisition or disposition without a reference class (exit 3) | 20.10
FFOREST-REF-188 | Unmatched comp as point mark (exit 3) | 20.10
FFOREST-REF-189 | Option value laundered (exit 3) | 20.10
FFOREST-REF-190 | Finite cash shown as total value (exit 3) | 20.10
FFOREST-REF-191 | Capital candidate incomplete, or a covenant without a tranche (exit 3) | 20.10
GATE-VAL-01 | KnownAnswer: M1 value known answers in exact rationals; 12/12 refusals | 20.12
GATE-VAL-02 | KnownAnswer: M4 capital program: 1,000 resamples, shadow KA, Infeasible/Blocked, 8/8 refusals | 20.12
KILL-VAL-1 | < 5 matched comps in 3 yr → income corridors only | 20.12
OPEN-VAL-1 | Public comps (value + §33, M3). Default: income corridors | 20.13
OPEN-VAL-2 | Accounting/tax classes (value + §25, M4). Default: no unsupported claims | 20.13
OPEN-VAL-3 | Realized deal class (value, M4). Default: acquisitions refused | 20.13
FMT-CAPPROG-1 | ValueOpinion, ContinuationSpec, CashflowLine, CapitalCandidate, CapitalProgram, ProgramResult | 20.8
ADR-DEC-01 | One acyclic digest graph PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord | 26.7
ADR-DEC-02 | Two tiers: quote horizon and strategic | 26.7
ADR-DEC-03 | EV/CVaR headline, frozen slate, leave-one-out stability | 26.7
ADR-DEC-04 | Tail field (VaR95, CVaR95) or explicit Indeterminate with estimator path | 26.7
ADR-DEC-05 | Operating Plan is the PlanOfRecord body | 26.7
ADR-DEC-06 | Mandate cards carry owner-type objectives | 26.7
ADR-DEC-07 | §25 QoE checks gate recurring metrics | 26.7
ADR-DEC-08 | Agents author plans and policies, not micro-actions | 26.7
ADR-DEC-09 | Quote tier = fixed-price checks under outlet shocks until GATE-WOOD-05 (D-12) | 26.7
INV-DEC-1 | Current parent digests along the chain | 26.9
INV-DEC-2 | Do-nothing and buy-evidence alternatives required | 26.9
INV-DEC-3 | Tail field or Indeterminate; Indeterminate above every ceiling | 26.9
INV-DEC-4 | No authority field on cards or plan bodies | 26.9
INV-DEC-5 | Pinned plan-line tolerances; recurring metrics exclude QoE flags | 26.9
INV-DEC-6 | Quote-tier PricingMode is FixedPrice unless the QuoteBook is GATE-WOOD-05-admitted | 26.9
G-DEC-SLATE | Slate frozen before evidence; leave-one-out stability | 26.9
G-DEC-HINDSIGHT | Retrospective cards use no post-as_known_at information | 26.9
G-QOE-1 | The one QoE lint: §25.3's nine checks run before KPIs and company scores | 26.9
FFOREST-REF-192 | Superseded parent digest (exit 6) | 26.10
FFOREST-REF-193 | Mandate-eligible card without estimator (exit 3) | 26.10
FFOREST-REF-194 | Slate changed without re-freeze (exit 6) | 26.10
FFOREST-REF-195 | Required alternative or recourse missing (exit 3) | 26.10
FFOREST-REF-196 | Retired: see P2 §8.6 FFOREST-REF-108 AvailabilityLookahead (exit 3) | 26.10
FFOREST-REF-197 | Unpinned plan-line tolerance (exit 3) | 26.10
FFOREST-REF-198 | QoE-flagged item in recurring metric (exit 3) | 26.10
FFOREST-REF-199 | Task without mandate objective (exit 3) | 26.10
GATE-DEC-01 | KnownAnswer: ≤4/36 failing configs and 0 false feasible; admitted price modes only | 26.12
GATE-DEC-02 | KnownAnswer: M2 DecisionCard known answers (decoy, LOO, VOI = 0, Indeterminate, unadmitted quote) | 26.12
GATE-DEC-03 | Discipline: M2 digest graph: 20/20 mutations refused | 26.12
GATE-DEC-04 | Alias of GATE-ACCT-02 at M4, which owns pass rule and counts; §26 supplies fixtures | 26.12
KILL-DEC-1 | GATE-DEC-01 fails → certified plans with hold/defer only | 26.12
BET-DEC-1 | Two-tier contingent policies beat certified fixed plans on stress worlds | 26.12
OPEN-DEC-1 | Sale exposure (decision + §28, M2). Default: Indeterminate, ineligible | 26.13
OPEN-DEC-2 | Quote horizon (decision, M2). Default: 2 years, fixed price | 26.13
OPEN-DEC-3 | Entity and mandate templates (decision + §25, M3). Default: pre-tax, entity-unaware | 26.13
FMT-DECCARD-1 | Persisted DecisionCard, OperatingPlan, PlanOfRecord, PlanLine, MandateCard, CompanyPeriod | 26.8
FMT-KPI-1 | `registries/kpis.toml` (`KpiDef`, `KpiRuleEdition` with effective dates; P-8 `derive_key`) | 26.8
```
