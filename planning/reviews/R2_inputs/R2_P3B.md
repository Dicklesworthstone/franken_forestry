<!-- Extract for review round 2: §17–§20 and §26 (P3B). Assembled 2026-11-27 23:46; P3B round-1 body edits complete. -->

## 17. Woodflow: procurement, sale forms, merchandising, logging, haul, dispatch

Woodflow turns a lawful harvest right into accepted, paid and conserved lots at named destinations. It covers owner
scope §5 (procurement, harvesting rights, merchandising), §6 (logging contractors, equipment, roads) and §14
(transport, distribution, inventory). Home: `fforest-market::woodflow` and `::contracts` at M0–M1, split into the
crate `fforest-woodflow` at M2 (spine §S9). Offer, quote and reservation types are specified here as DESIGN; their
executable machinery waits for Shadow/MVC-2 data, and M0–M1 runs on fixed-price checks and outlet shocks (§17.7;
ADR-WOOD-09; D-12).

### 17.1 What it owns and decisions served
**Owns:** contract and sale-form state machines with risk assignment; outlet prices, offers and capacity
reservations; bucking and destination; logging-system and contractor capacity; roads as route capacity; haul, yards
and inventory; custody lots from stump to gate; measurement reconciliation. **Decisions served:** sale form per
tract; who cruises, appraises, prescribes, buys, hires the logger and routes logs; merchandising and destination per
stem; crew windows; road build or upgrade; haul and dispatch; hold, sell or reroute inventory before it degrades.

| Quantity | Value and basis | Anchor |
|---|---|---|
| Contract risk | lump-sum: volume, quality, price mostly buyer; pay-as-cut shared; delivered: supplier | E213 |
| Merchandising | max Σ(mill price − haul − bucking penalty) under quotas; "not maximum sawlog volume" | E214 |
| Crew [REPORT] | 150–200k green t/yr; high-single to low-teens $/t; 10–20% downtime severe | E215; MOR_CASE:469 |
| Haul rule | max haul ≈ (mill value − stumpage, logging, handling − margin) ÷ freight $/mile | E230 |
| Cut-and-haul [S] | South $19–24/t; AR Q3-2023 cut-skid-load $13.50/t, haul $0.12/t·loaded mi | P01:35, :113 |
| Owner capture | FS-1 sells stumpage: cut, haul and bucking value is mostly the buyer's | P01:368–373 |
| Levers $/ac/yr | L5 0.4/3.1/17.6; L6 0.6/2.6/8.0 (per-bidder effect missing); L7 0/2.1/9.2 | P01:109–113 |
| Executable inputs | MVC-0/1 public sources with offer expiry, mill daily slots or crew capacity: 0 | App. E; D-12 |

### 17.2 Verdicts on method
| Candidate | Verdict | Role |
|---|---|---|
| Independent ranking + shared-row checker | RESURRECTED, certified default (H-B4-A; ADJ X3 r1) | M0–M2 joint |
| Joint MILP, 1,000 blocks × 30 yr at month 6 | KILLED; re-gate months 9–12 on ≤ 250 blocks (H-B4-B; X3 r1) | §16 |
| Bucking DAG dynamic programme | ADOPTED; toy DP 29 vs greedy 23 (B4:127–128) | merchandising |
| Executable offers and reservations at M0–M1 | REJECTED: no public source populates them (D-12) | DESIGN types only |
| Contingent policy envelope | DOWNGRADED to unfired; H-B4-D merged in (ADJ X3 r4) | §26 tiers |
| `fnx-algorithms =0.4.1` `network_simplex_int` | ADOPTED, Consume posture (ADJ X3 r8) | dispatch graphs |
| Discrete-event dispatch simulation | CONDITIONAL: only where bucketed flow cannot check (B4:299–302) | queues |
| LLM in the dispatch loop | REJECTED: token cost (P01:441); no LLM closes a control loop (E246) | — |
| BC appraisal equations for Southern $ | REJECTED; functional-form oracle only (B5:146) | haul shape |

### 17.3 Contract and sale forms (owner §5)
A contract is a typed state machine naming the right transferred, title-transfer and measurement points, payor,
work scope, approved scale and risk settlement; each party's cash follows from each valid state (B4:275–277).

| Form | Price set by | Risk borne | Owner levers |
|---|---|---|---|
| Lump-sum standing | cruise and bid | buyer after cruise; extension or default can return it | reserve, term, bond |
| Pay-as-cut | scale × grade schedule | shared by measured outcome | schedule, audit, floor |
| Delivered | mill-gate receipt | supplier: arrival, rejection, downtime, working capital | crews, routing |
| Auction | bids; bidder count a world parameter | as the underlying form | format, reserve, lots |
| Negotiated, long-term | terms; index formula, quotas | per contract (E213); shortfall by remedy | quota, index |
| Cost-plus (proposed) | cost plus fee | owner bears cost; fee incentive tracked apart | caps, allowed costs |

- **Terms:** pricing formula (fixed, index-linked with lag, reopener), benchmark adjustment, volume commitment and
  quotas, quality deductions, exclusivity, renewal, remedies, deposits and bonds held as liabilities (R4:645),
  cutting period and weather extensions. A long-term agreement is a committed shared row for the scheduler and a
  covenant input to §20, so the flexibility it removes appears as a constraint dual.
- **Roles:** institutional and small private owners differ in who cruises, appraises, prescribes, buys and routes,
  so the role map is contract data. Asymmetry and tract size enter as bidder count and type and cruise quality; no
  format premium is claimed because the per-bidder effect is missing (P01:111; OPEN-WOOD-4).
- **Cost-plus** is absent from both owner documents (MOR_CASE:467) and stays a labelled Sim-only proposal
  (OPEN-WOOD-3). On FS-1 a 10% fee on $2.425m year-1 reimbursable cost is $242,500, cutting year-1 hybrid uplift
  from $277,500 to $35,000 (DERIVATION, B4:534–536).
- **Recognition** is §25's (pay-as-cut as scaled; lump-sum commonly at closing [verify per filer]; R4:639–657);
  woodflow only emits the events.

### 17.4 Merchandising and bucking: the stem-to-board chain (IW-14)
Products are veneer, poles, sawtimber, chip-and-saw, pulpwood and fuel (owner §5); the wedge uses pulpwood,
chip-and-saw and sawtimber (B5:178). The DAG DP's vertices are feasible cuts (trim, kerf, swept diameter, defect
boundaries); an arc is a qualified log to a destination, or cut-to-waste. The recursion is
`V[i] = max_{j,d}(netback(i,j,d) − λ_d·q(i,j,d) + V[j])`: netback = price-matrix entry − incremental haul −
processing penalty (E214), q the log's volume on d's quota basis, λ_d ≥ 0 that quota's dual (0 if slack); ties
break on canonical lot keys (B4:286–289). Vertices are discrete cut heights, so non-linear log rules (§8) score
each log exactly. Uncertain taper or defect yields routed product distributions, never a verified grade. A bounded
slate of buck patterns per stand enters the master with exclusive stem use and mill and period quotas shared
across stems and forms; LP duals generate patterns, each with scope and expiry (B4:290–293), and each master solve
files a duality-gap receipt: above tolerance the fixture falls back to exact DP or reports a bound.
**Wrong-destination cost** (owner §5) is the regret of the chosen routing against the DP optimum at the same prices
and quota duals, per lot and product, so a binding quota never reads as mis-routing. The chain runs tree list
(§14) → taper → DP against each mill's price matrix → sort and destination (E214) → mill recovery card (§18;
E217, E220) → grade and price. FrankenSim supplies geometry and quality evidence only (`fs-query`, `fs-geocon`);
bucking is ours (R3:1388–1395) and log rules stay downstream as business rules (R3:1384).

### 17.5 Logging systems, contractors and roads (owner §6)
- **Logging-system card:** feller-buncher/skidder, harvester/forwarder, cable, in-woods chipping; t per productive
  machine-hour by slope class, tree size, skid distance, layout, trafficability and restriction windows. Southern
  $ levels (DOE BT23, USFS SRS/Treesearch, BLS QCEW/OEWS wages, EIA Gulf Coast diesel) are `ModelledUncalibrated`
  with a ±25% `UuTerm::RefClass` band, checked top-down against delivered-only, product-mix-bridged 10-K Southern
  realizations minus TTPT stumpage (P5B REIT-MACRO-CHECK, M2+; B5:146; OPEN-WOOD-2).
- **Contractor card:** P&L (revenue, labour, fuel, maintenance, financing, insurance, replacement, utilization,
  cash), solvency `Active | Stressed | Exited`, and commitments across ownerships, so a crew booked elsewhere is
  unavailable, not cheaper; E215 seeds scenarios only. B3 conditions cover contractor exit, equipment lead times,
  labour shortage, seasonal downtime and payment-term stress; scarcity can starve a mill with a full forest (E215).
- **Roads:** a segment is a Landbase edge (§13) with class, season, axle limit and an access or easement reference
  (§23). A build or upgrade is a staged §20 candidate that changes route capacity only once the job and approvals
  complete (B4:416–418); opening inaccessible timber is valued as that capacity change on the shared scenario
  index, net of road cost and obligations.

### 17.6 Haul, yards and inventory (owner §14)
- **Routes:** `RouteClaim` is §13's Landbase output, needing `MarketNode`, terrain class and `opened_at` (X3 §4;
  ADJ X2). The economic radius is computed per product and season from E230 on that product's netback; a pulpwood
  radius never transfers to lumber, panels, hardwoods or market pulp. Outbound freight (truck, rail, barge, ocean)
  is a per-product card on the mill (§18) and node (§19).
- **Truck Fermi (DERIVATION, B4:307–311):** 5 trucks × 3 trips (9 h/day, 150-min cycles) × 25 t = 375 t/day, or
  15,000 t in 40 trafficable days. Loaded, empty-return, backhaul, loading delay, queue and unload are separate
  legs, so empty miles and rail service are priced, not averaged.
- **Nodes and inventory:** yards, reloads, treating sites and depots carry handling cost, capacity and a degrade
  rule, and are used only when Δnetback exceeds double handling on the same draw. Inventory at every stage
  (standing, landing, log yard, kiln WIP, panels, finished goods, distributor) carries a versioned `DegradeRule`
  (stain, insects, checking, warp, obsolescence); hold-or-sell under seasonal access and price volatility is a §26
  card.
- **No emergency sink (B4:303–306):** deferred wood stays in forest state; stranded cut wood stays on the landing,
  degrades, and needs dated disposal or destination evidence.

### 17.7 Data gate, dispatch, reservations and reconciliation
- **Data gate (D-12).** No MVC-0/1 public source populates offer expiry, mill daily slots or crew capacity
  (count = 0, Appendix E). `OutletOffer`, `QuoteBook` and `DispatchReservation` are therefore specified as DESIGN
  types only. Quoting, reserving and dispatch execution are built and run only after GATE-WOOD-05 admits a
  Shadow/MVC-2 feed. Until then, and for all of M0–M1, woodflow uses **fixed-price checks** (the shared-row checker
  at fixed outlet prices, `FixedOutletPrice`) and **outlet shocks** (§19 `MarketEvent`: closure, curtailment,
  residue-outlet loss). An offer-shaped object built from synthetic inputs is refused, not simulated
  (FFOREST-REF-162; in a real gate, P5B's 259).
- **Ledgers (M2+, after GATE-WOOD-05):** one capacity ledger per crew, truck, landing slot, gate window, quota and
  shift (INV-WOOD-2). Each commit is one §28 `Reservation` (a witnessed compare-and-swap in `fforest-effects`, one
  winner per unit of capacity); a multi-ledger commit lists every ledger in its `shared` set in canonical
  `CapacityLedgerId` order, so it never half-books or deadlocks; leases and release are §28.7's. Time buckets carry
  crew-hours, equipment, productivity by slope and distance, truck duty, cycle and axle limits, landing slots,
  bridge and wet-road rights and mill receiving windows (B4:294–298).
- **Effects and mandates:** each dispatch or contractor work order carries an occurrence identity in the
  uncertain-send ledger and counts as a potential real effect (ADJ X5 r3). Lump-sum leaves no per-load lever
  (B7:202, :290); elsewhere ≈ 4,464 loads resolve per 90 days (B7:214). Dispatch has no tail estimator and
  Indeterminate sits above every ceiling (INV-AUTH-5), so dispatch mandates stay unavailable until GATE-WOOD-03
  (ADJ X3 r6). D-13 then binds (§28.16): a mandate needs δ ≥ $1.50/t or multi-owner pooling, else loads move
  under a ratified PlanOfRecord line with per-effect L1/L2 tokens.
- **Reconciliation (IW-07):** cruise → harvester → deck → scale → mill, each hop with measurand and basis. An
  identified gap beyond bound returns FFOREST-REF-166 naming the measurement that would separate the explanations,
  which becomes a buy-evidence alternative (§26); a gap no available measurement separates is P2's 104. Tickets and
  cycle times reconcile with discrepancy escrow (B4:299–302).

### 17.8 Decisions
- **ADR-WOOD-01 — Contracts are state machines with explicit risk assignment.** The owner asks who bears each risk
  under each form (E188); a typed assignment per state answers it for every party's cash and stops a fixed
  lump-sum price from hiding real removals.
- **ADR-WOOD-02 — Bucking is a downstream DAG DP.** FrankenSim has no DP owner and may not add one (R3:1395); exact
  DP is cheap and beats greedy on the toy.
- **ADR-WOOD-03 — One reservation ledger per physical capacity.** Double booking across owners and forms is the
  commonest false-feasibility path; commits through §28's atomic `Reservation` make it testable (GATE-WOOD-04).
- **ADR-WOOD-04 — No emergency sink.** Without it every infeasible plan looks solvent.
- **ADR-WOOD-05 — Southern cost priors are regional and uncalibrated.** BC equations encode mountainous Crown
  logging in m³ and CAD (B5:146).
- **ADR-WOOD-06 — Observations never become offers, at the type level.** TTPT and LDAF publish weighted aggregates,
  not bids (B4:361–366); §19 relies on the same rule.
- **ADR-WOOD-07 — Shared-row checker plus separability certificate is the M0–M2 joint default.** Pinned fsci-opt
  0.5.1 has no MILP dual bound and a dense m×m basis (0.07–2.05 GiB on 25×40; X3 §2 A5; ADJ X3 r1–r2). A ranked
  plan that passes at fixed prices is jointly optimal for that slice; otherwise exact small instances or a
  certified heuristic.
- **ADR-WOOD-08 — Dispatch graphs use `fnx-algorithms =0.4.1` `network_simplex_int`.** Its i64 costs match integer
  minor units (ADJ X3 r8).
- **ADR-WOOD-09 — Offer, quote and reservation machinery waits for Shadow/MVC-2 data.** The decisive count is zero:
  no MVC-0/1 source carries offer expiry, mill daily slots or crew capacity (Appendix E; D-12). Building the
  machinery earlier is breadth on synthetic inputs, so the types are fixed now and the code is gated by GATE-WOOD-05.

### 17.9 Types and interfaces (DESIGN)
Persisted: `SaleContract`, `FixedOutletPrice`, `OutletOffer`, `QuoteBook` (FMT-OFFER-1); `Lot`, `CustodyEvent`,
`DispatchReservation`, `ReconciliationRecord` (FMT-LOT-1). Offer, quote and reservation records are written only
from an admitted Shadow/MVC-2 feed.
```rust
// fforest-market::{contracts, woodflow} (→ fforest-woodflow, M2). Persisted amounts are §8 ExactQty and Money;
// prices name a MeasurandId and MoneyBasis. ContractorId, ReservationId, ScaleTicketRef: fforest-core::ids.
pub enum ContractForm { LumpSumStanding, PayAsCut, Delivered, Auction(AuctionKind), Negotiated,
    LongTermSupply { term: Interval<ForestTime> }, CostPlusProposed /* Sim-only, OPEN-WOOD-3 */ }
pub struct RiskAssignment { volume: Bearer, quality: Bearer, price: Bearer, weather: Bearer, access: Bearer,
    execution: Bearer }                       // Bearer: Owner | Buyer | Contractor | Shared(FormulaRef)
pub struct SaleContract { id: ContractId, form: ContractForm, right: RightsBundleRef /* §22.5 */,
    title_transfer: TransferPoint, measurement: MeasurementPoint, payor: Party, roles: RoleMap,
    risk: RiskAssignment, price: PriceFormula, commitment: Option<QtyBand>, quotas: Vec<Quota>,
    remedies: Vec<Remedy>, obligations: Vec<ObligationRef> /* §23 */, bond: Option<Money>,
    period: Interval<ForestTime>, world: WorldKind, state: ContractState, digest: Blake3 }
pub enum ContractState { Draft, Offered, Executed, Cutting { extensions_used: u8 }, Suspended(SuspendReason),
    Measuring, Settled, Defaulted, Closed }   // SuspendReason: Weather | ReliefPending (§23) | ForceMajeure
pub struct PriceFormula { per: MeasurandId, money: MoneyBasis, index: Option<StreamRef>, lag_days: u32,
    reopener: Option<TriggerRef>, surcharges: Vec<Surcharge>, deductions: Vec<QualityDeduction> }
// M0–M1 executable surface: fixed outlet prices under outlet shocks (D-12).
pub struct FixedOutletPrice { outlet: MarketNodeId, product: ProductSpec, price: Money, per: MeasurandId,
    money: MoneyBasis, feed_band: QtyBand, shocks: Vec<MarketEventRef> /* §19 */, source: ClaimRef }
// DESIGN only until GATE-WOOD-05 admits a Shadow/MVC-2 feed.
pub struct OutletOffer { id: OfferId, buyer: MarketNodeId, product: ProductSpec, per: MeasurandId,
    curve: QtyPriceCurve, slots: Vec<Slot>, valid: Interval<ForestTime> /* expiry */, prerequisites: Vec<Prereq>,
    substitution: Vec<ProductSpec>, payment: PaymentTerms, rejection: RejectionRule, source: OfferSource }
pub enum OfferSource { Quote(QuoteBookId), Contract(ContractId) }     // no synthetic or observation source
pub struct QuoteBook { id: QuoteBookId, tenant: TenantId /* Shadow/MVC-2 */, as_of: ForestTime,
    offers: Vec<OutletOffer>, mill_slots: Vec<(MarketNodeId, DailySlots)>,
    crews: Vec<(ContractorId, CrewCapacity)>, admission: GateRecordRef /* GATE-WOOD-05 */, digest: Blake3 }
pub struct DispatchReservation { reservation: ReservationId /* §28 Reservation, FMT-RESERVE-1 */,
    ledgers: Vec<CapacityLedgerId> /* §28 shared, canonical order */, quotes: QuoteBookId,
    window: Interval<ForestTime> }   // occurrence, amounts, lease, line: §28
pub struct Lot { id: LotId, lineage: LotLineage /* stem → pattern → scale → destination */,
    product: ProductSpec, qty: ExactQty, per: MeasurandId, at: NodeRef, degrade: Option<DegradeRuleRef> }
pub enum CustodyEvent { Move(LotId, NodeRef), Split(LotId, Vec<(LotId, ExactQty)>), Merge(Vec<LotId>, LotId),
    Scale(LotId, ScaleTicketRef), Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, ExactQty) }
pub struct DegradeRule { id: DegradeRuleRef, edition: RuleEditionId, product: ProductSpec, stage: InventoryStage,
    season: SeasonMask, loss: DecayCurve /* value lost by days held; downgrade deadline */, evidence: EvidenceClass }
pub struct LoggingSystemCard { kind: SystemKind, productivity: CurveRef, cost: CostPriorRef, domain: ValidityBox }
pub struct ContractorCard { id: ContractorId, systems: Vec<LoggingSystemCard>,
    pnl: CashModelRef, solvency: Solvency, commitments: Vec<ReservationId> }
pub struct GapReport { lot: LotId, bound: ExactQty, observed: ExactQty, separating: MeasurementKind }
```
**Agent view.** Agent-view fields in §17–§26 are Claims in the FMT-ENV-1 `data` object, never bare numbers
(INV-ENV-2). Woodflow's are `pricing_mode` (`fixed_price` or `quote_book:<digest>`), `routes[]` (bookable,
conditional, or unbookable with reason), `shocks_applied[]`, `unmatched_volume` and `stranded_lots[]`;
`next_actions` holds registered commands such as `fforest market stress --event mill-closure:<node> --layer 1` or
`fforest decision voi --card <id> --test <obs-key> --mc-se`. At M0–M1 an agent may buck, check at fixed prices,
compare contracts, stress outlets and reconcile; `woodflow quote` and `reserve` are absent from that build
(FFOREST-REF-322). From M2, after GATE-WOOD-05, it may quote or reserve against an admitted QuoteBook in Shadow; in
Real it may not reserve or issue a work order, which are `fforest effect prepare` effects under §28.

### 17.10 Invariants and guards
- **INV-WOOD-1** Custody moves the same lot or emits a conserving split/merge; mass on the declared basis is
  conserved within measurement bounds.
- **INV-WOOD-2** One ledger per physical capacity; nothing is reserved twice across owners, plans or forms.
- **INV-WOOD-3** Price × quantity needs one basis (unit, moisture, log rule, thickness), else FFOREST-REF-105/107.
- **INV-WOOD-4** Merchantable volume leaves only by accepted delivery, documented disposal or a degrade rule.
- **INV-WOOD-5** Lump-sum exposes no per-load owner action (B7:202); one stem feeds one pattern per draw.
- **INV-WOOD-6** Every `OutletOffer` and `DispatchReservation` traces to a QuoteBook admitted by GATE-WOOD-05 or to
  a signed contract; no executable offer exists before admission (D-12).
- **G-OFFER-1** No code path lets a `MarketObservation` or a world-spec draw fill an `OutletOffer` slot.
- **G-SEP-1** "Jointly optimal" requires a passing shared-row checker receipt at stated fixed prices.

### 17.11 Refusals
| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-160 | INV-WOOD-5 | PerLoadActionUnderLumpSum | 3 | `fforest contract compare --tract <t>` |
| FFOREST-REF-161 | INV-WOOD-6 | OfferPrerequisiteUnmet | 3 | expiry is P4's 324 at release, P2's 214 at quote |
| FFOREST-REF-162 | G-OFFER-1 | ObservationAsOffer | 3 | `fforest woodflow check --prices fixed` / admit a feed |
| FFOREST-REF-163 | — | RouteUnbookable | 3 | rate, capacity or season unknown: buy cycle or gate evidence |
| FFOREST-REF-165 | INV-WOOD-1 | CustodyNotConserved | 8 | emit a conserving split/merge (specialises P2's 101) |
| FFOREST-REF-166 | INV-WOOD-1 | ReconciliationGap | 4 | `fforest woodflow reconcile --lot <id>` / buy the measurement |
| FFOREST-REF-167 | INV-WOOD-4 | MerchantableVolumeVanishes | 3 | add a destination, disposal or `DegradeRule` |
| FFOREST-REF-169 | ADR-WOOD-01 | ContractTermsIncomplete | 3 | add risk, measurement point, payor or cost-plus caps |

### 17.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest contract compare` | `--tract --forms lump,pac,delivered[,auction] --world` | M0 |
| `fforest woodflow buck` | `--stems --matrix <digest> [--compare greedy\|table]` | M0 |
| `fforest woodflow check` | `--plan <digest> --prices fixed --shocks <world>` → receipt and certificate | M1 |
| `fforest woodflow reconcile` | `--lot\|--tract` → gap report | M2 |
| `fforest road appraise` | `--segment --upgrade-class` | M2 |
| `fforest woodflow quote` | `--quote-book <digest> --window` (Shadow) | M2+, after GATE-WOOD-05 |
| `fforest woodflow reserve` | `--offer --qty --key` (Shadow) | M2+, after GATE-WOOD-05 |

### 17.13 Gates and kills
- **GATE-WOOD-01 (M1 [month 6]), known answers.** 36 instances: 12 stems vs exhaustive enumeration, 12 contract
  cash states vs an exact oracle, 12 custody chains with split/merge. Pass 36/36 exact and 36/36 planted violations
  refused. The checks are deterministic, so a correct build passes with P = 1; the CP 95% upper bound at 0/36,
  1 − 0.05^(1/36) = 8.0%, makes it a correctness screen, not a reliability certificate. Fixtures are shared with
  B4-CHECK families 3–5 in §16 (B4:451).
- **GATE-WOOD-02 (M3 [month 18]), separability at fixed prices.** 24 exact-enumerated instances (12 jointly
  optimal, 12 with a binding shared haul or mill row). Pass 12/12 certified, 12/12 flagged, 0 false feasibility
  (deterministic).
- **GATE-WOOD-05 (no earlier than M2 [month 12]), executable-machinery admission (D-12).** Precondition for any
  quote, reservation or dispatch code path. A named Shadow/MVC-2 tenant feed is digested, passes the licence guard
  (P5B's 251) and the tenant and fund walls (P4's 301/302/303), and carries non-null offer expiry, mill daily slots
  and crew capacity on ≥ 24 dated windows, the GATE-WOOD-03 design. The recount of MVC-0/1 sources with those
  fields is recorded (currently 0, Appendix E). Fail: machinery stays unbuilt; fixed-price checks and outlet shocks
  remain the only woodflow surface.
- **GATE-WOOD-04 (after GATE-WOOD-05), atomicity.** 3 intents on 2 ledgers whose sum exceeds one ledger, two of
  them naming the ledgers in opposite orders; 6 arrival orders × 4 crash points = 24 Shadow schedules, enumerated
  exhaustively. Pass 0 double bookings, 0 deadlocks, 24/24 idempotent replays (deterministic). GATE-EFFECT-01 and
  GATE-AUTH-02 (§28) extend it to Real effects and plan lines.
- **GATE-WOOD-03 (after GATE-WOOD-05), dispatch = B4-DISPATCH (B4:455).** 24 dated windows (12 ordinary, 12
  stressed, ≥ 4 compound). Pass 24/24 quotes record-proved, 0 unsupported dispatches, and ≥ 21/24 accepted volumes
  inside their pre-registered 95% intervals. OC (DERIVATION, App. D.6): intervals that hold at 0.95 pass 0.970, at
  0.70 pass 0.042; 24 windows cannot also reject 0.80 (0.264). The CP bound at 3/24 is 29.2%, so a pass is a
  screen, never alone a mandate ceiling.
- **KILL-WOOD-1 (M3 [month 18]).** Fires if DP bucking moves < $1/t gross value against a fixed sort table on
  held-out FS-1-like worlds. Scale: $1/t × 422,000 t (FS-1 year 1, B4:481–484) ÷ 100,000 ac = $4.22/ac/yr gross,
  against L5's central $3.1/ac/yr after capture (P01:109). Fallback: the sort table, with DP kept as oracle.
- **KILL-WOOD-2 (M2 [month 12]).** Fires if the BT23 prior misses the delivered-only, product-mix-bridged 10-K
  top-down check (§17.5; P5B REIT-MACRO-CHECK) by more than ±25%. Fallback: an elicited prior with a wider band,
  labelled ASSUMED.

### 17.14 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-WOOD-1 | Shadow tenant for MVC-2 quotes, slots, crews and outcomes (D-12; lead + §33; M2) | machinery gated |
| OPEN-WOOD-2 | Southern cut-and-haul prior digested (woodflow lead; M1) | ±25% band, never "calibrated" |
| OPEN-WOOD-3 | evidence of cost-plus practice (woodflow lead; M2) | Sim-only; out of baselines |
| OPEN-WOOD-4 | per-bidder sale-format effect (woodflow lead; M3) | bidder count stressed |

### 17.15 What woodflow does not claim
No calibrated logging cost, crew availability or contractor solvency for any real party; no executable quote,
reservation or dispatch before GATE-WOOD-05; no sale-format uplift for a real tract; no claim that DP bucking is what
loggers do; no authority to dispatch, award or contract (§28); no access right beyond a §22.5 rights bundle.

## 18. Mills and conversion (sawmill, kiln worker, OSB, pulp, residues)

Mills are the local conversion assets that timberland value depends on (E199). This section covers owner scope §7
(sawmills), §8 (treating, specialty), §9 (panels, engineered wood), §10 (pulp, paper, tissue, packaging), §11
(residues, whole-tree economics), §15 (cost curves, operating leverage) and §16 (investment, curtailment, closure)
as process cards and cost-curve objects at the fidelity the gym needs. `fforest-mill` unlocks at M2 (ADJ X3 r8;
B5:179). Before then a mill is a fixed-price outlet with bounded feed demand and outlet shocks in
`fforest-market::market` (D-12). Kiln physics runs in `fforest-fsim-worker` (M2+) and returns only reduced surfaces.

### 18.1 What it owns and decisions served
**Owns:** process cards and validity boxes; the capacity triple; feed demand by product and basis; fibre and
moisture balances; residue dispositions; cost curves and operating thresholds; run, curtail, idle, close and invest
options; mill KPIs. **Decisions served** (the mill owner's in FS-3; in FS-1 they reach the landowner only through
outlets): feed acceptance and gate prices; product mix and recovery targets; shifts, curtailment, mothball, restart
and closure; debottleneck, modernize, expand, build or acquire; residue contracts.

**Fidelity tiers (DESIGN).** **T-Outlet**: fixed outlet price, bounded feed demand and shock events (FS-1, all
M0–M1 worlds); QuoteBook offers join only after GATE-WOOD-05. **T-Card**: stage graph with factors, capacities,
residence times, cost curve and residues (FS-3 from M2). **T-Physics**: a worker surface, kilns only, after
GATE-MILL-02. No mill gets a scanner or saw-line twin (B5:179). REPORT figures are unverified (E197; MOR_CASE:469).

| Quantity | Value | Anchor |
|---|---|---|
| Sawmill 200 MMBF | $100m lumber + $10m residues − $98m = $12m EBITDA; 180 BF/green t → 1.111m t | E218, E239 |
| Recovery lever | +10 BF/green t ≈ +$5.6m gross, before drying, planing and freight | E220 |
| Capacity | nameplate; practical (normal maintenance and mix); economic (contribution > 0) | E221 |
| Treating 100 MMBF | $58.0m − $56.0m = $2.0m EBITDA (3.4% of sales) | E222, E223 |
| OSB 650 MMSF | 650 × 0.90 × $280 = $163.8m; 585,000 MSF × 1.3 = 760,500 green t; EBITDA $19.9m | E225, E226 |
| Pulp 600k ADMT | ($750 − $560) × 600,000 = $114m; 4.5 green t/ADMT → 2.7m green t | E227, E228 |
| Thresholds | cash contribution; sustaining operating; replacement return | E235 |
| Run/idle/close | three values; "a mothballed mill is not costless" | E236 |
| Log cost | the sawmill implies ≈ $45/green t, while OSB and pulp use $40 | MOR_CASE:470 |
| FS-3 lever | 1–3% value recovery ≈ $3–9 per supplying ac/yr [REPORT] | P01:120 |

### 18.2 Verdicts on method
| Candidate | Verdict | Role |
|---|---|---|
| Four-layer card: test work, attested factors, caps, route (Crucible) | ADOPTED (R2:487–545) | every T-Card |
| Profit objective naming the binding constraint | ADOPTED (E221; B4:330–332) | dispatch, mix |
| Throughput maximization | REJECTED: "value per log, not maximum BF" (E220) | — |
| Gross margin for dispatch; cash fixed cost and capex for run/idle/close | ADOPTED (B4:330–332) | two cost bases |
| Empirical batch envelope for kilns | ADOPTED as default (B4:319–321) | kiln stage |
| `fs-porous` kiln study | CONDITIONAL, Worker, after GATE-MILL-02 (R3:1358–1367) | reduced surface |
| `fs-tropical` max-plus line throughput | UNFIRED candidate (R3:1388–1394) | FS-3 bottleneck |
| Scanner or saw-line twin; paper and converting process models | REJECTED (B5:179; owner §10) | fibre demand only |

### 18.3 Process cards by mill type (T-Card)
A card is a stage DAG. Each stage carries a factor (yield on a declared basis), a capacity triple with nameplate ≥
practical ≥ economic (R2:536; E221), a residence time (log yard, kiln, chip pile), energy and labour draws and the
residue lots it emits.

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
  Feed outside it is outside the card's domain: P2's 210 names the `domain.furnish` edge (INV-MILL-2).
- **Paper, tissue, containerboard, converting** appear only as `FibreDemandCard`s: fibre by type per tonne,
  recovered-for-virgin substitution limits, operating-rate drivers. A grade or furnish conversion (owner §10) is a
  capital candidate with a stage-graph diff, cost and ramp, never a free parameter.
- **Substitutes** (composite decking, concrete, steel, plastics; owner §8, §9) are installed-cost and spec curves
  on the §19 demand driver; mass-timber demand risk is a B3 `Adoption` scenario.
- **Better operator, same asset** (owner §7) is the KPI difference between two cards on identical feed draws
  (recovery, OEE, kiln yield, downgrade, kWh/MBF; E240), credited only where the binding stage allows (INV-MILL-3).

### 18.4 Whole-tree fibre balance and residues (owner §11)
- **Balance:** every chain closes dry solids and water separately on the same boundary, species and lot,
  `m_d = m_g(1 − w_wet) = m_g/(1 + w_dry)` (B4:327–329); evaporated water and residue mass stay in the ledger; a
  balance never closes on a log scale, BF yield or assumed moisture (E217, E234).
- **Dispositions:** chips, sawdust, shavings, bark, rejects and black liquor each take exactly one: external
  revenue, internal fuel, avoided purchase, avoided disposal or waste liability (B4:333–335; G-RESIDUE-1). Black
  liquor is a chemical and energy stream through the recovery boiler, never a fuel credit on top of recovery.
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
return). Sawmill leverage on one ScenarioIndex draw (E239, DERIVATION):

| Shock | Arithmetic | EBITDA effect |
|---|---|---|
| Lumber −$100/MBF | −$100 × 200,000 MBF = −$20m | $12m → −$8m |
| Delivered log +$10/green t | $10 × 1.111m t | −$11.1m |
| Residue outlet lost | −$10m revenue − $2m disposal | −$12m, equal to base EBITDA |
| Recovery +10 BF/green t | E220 | +$5.6m gross, if kiln, planer and freight allow |

A recovery gain counts only where kilns, planer and freight have headroom on that draw; otherwise it just moves the
bottleneck (owner §15, cost shifting vs improvement; INV-MILL-3). Internal logs in integrated worlds are valued at
reported transfer cost and at market or opportunity cost (`InternalTransferValuation`); the gap is §25.3's
class 3 (E237).

### 18.6 Investment, expansion, curtailment and closure (owner §16)
- **Option card (E236):** `Value_run = contribution − cash fixed − near-term capex`;
  `Value_idle = −preservation − retained labour − restart + option value`;
  `Value_close = salvage/land − severance − remediation − contract exit − lost option`. Idling carries
  deterioration, permit lapse, crew loss and customer requalification as dated cash draws.
- **Investment kinds:** greenfield, brownfield expansion, debottleneck, modernization, acquisition; each a staged
  `CapitalCandidate` (§20) with ramp curve, permitting-time distribution [U] and construction-risk draw; minimum
  efficient scale is [U] (OPEN-MILL-4). Site attractiveness is computed on the §19 basket: fibre by product within
  radius, competing mills, residue outlets, labour, utilities, transport, permits, incentives.
- **New capacity raises the stumpage it pays.** That feedback is a Layer-2 world condition, so siting runs under
  price-taker, stress and league conditions with no calibrated elasticity (ADJ X1 r4, X3 r3).
- **Maintenance capex and accounting:** sustaining capex is normalized to the card's reliability and recovery path,
  rebuilds and outages are spread on a stated rule, and deferred maintenance is a QoE flag (E237). PP&E that may be
  impaired or re-lived stays in the forestry register until FA can supersede schedules; impairments are rehearsed,
  then posted above agent ceilings (R4:686–703; §25).

### 18.7 The kiln worker
`fs-porous` carries conduction, capillary flow, Darcy/Fick vapour transport, sorption, ALE shrinkage and a Luikov
benchmark, but lacks a wood board description, wood cards and an oracle against a published kiln run
(R3:1360–1363). The air side is `fs-convection` (h, h_m), `fs-airflow` (fans) and `fs-thermal` (chamber), with
schedules as `fs-scenario` signals (R3:1364–1366); matdb holds no kiln schedules (R3:45). Each run declares one
sorption closure, Hailwood–Horrobin (`fs-material`) or GAB (`fs-thermochem`), with no silent refit (R3:1367). Saw
wear and coil fouling are state with rebinding receipts (R3:1433); clear-wood MOR is never a grade allowable
(R3:1038). Output is a reduced surface over species × thickness × schedule (final moisture, time to target,
energy, downgrade probability) that enters a T-Card kiln stage only inside that box.

### 18.8 Decisions
- **ADR-MILL-01 — Mills deferred to M2; fixed-price outlets before then.** FS-1 sells stumpage, so mill margin
  reaches the owner only through gate prices (B4:503–505); the wedge excludes mill twins (B5:179), and no public
  source carries mill daily slots (D-12).
- **ADR-MILL-02 — Four-layer cards with validity box and capacity triple.** The Crucible pattern transfers
  (R2:536), and the owner asks that nameplate, practical and economic capacity stay apart (E190).
- **ADR-MILL-03 — Two cost bases.** Gross conversion margin prices dispatch and incremental output; cash fixed cost,
  maintenance, replacement capex and working capital price run, idle, close and acquire (B4:330–332). Mixing them
  is the commonest mill-valuation error.
- **ADR-MILL-04 — Fibre balance on dry solids and water, residues once.** The owner forbids misleading yield
  comparisons (owner §11; E191).
- **ADR-MILL-05 — Kiln physics is a Worker study.** It ships a reduced surface only after GATE-MILL-02 and never
  authorizes control or energy-saving claims (B4:456).
- **ADR-MILL-06 — Paper and converting are fibre demand only.** Owner §10 asks to go downstream only far enough to
  explain fibre demand.
- **ADR-MILL-07 — Internal transfers at market and at reported cost.** Only that reveals cross-segment subsidy
  (owner §15; E237).

### 18.9 Types and interfaces (DESIGN)
Persisted: `MillProcessCard`, `CostCurveCard`, `MillOptionCard`, `FibreBalance`, `KilnSurface` (FMT-MILLCARD-1).
```rust
// fforest-mill (M2). Before M2 only MillOutlet exists, in fforest-market::market.
pub struct MillOutlet { node: MarketNodeId, feed: Vec<FeedDemand>, pricing: OutletPricing, state: MillState }
pub enum OutletPricing { Fixed(Vec<FixedOutletPrice>) /* M0–M1 */, Quotes(QuoteBookId) /* GATE-WOOD-05 */ }
pub struct FeedDemand { product: ProductSpec, per: MeasurandId, band: QtyBand, window: Interval<ForestTime> }
pub enum MillState { Running { shifts: u8 }, Curtailed { shifts: u8, since: ForestTime },
    Idle { since: ForestTime }, Closed { at: ForestTime } }
pub struct MillProcessCard { id: CardId, kind: MillKind, stages: Vec<Stage>, edges: Vec<(StageId, StageId)>,
    domain: ValidityBox /* species, furnish, moisture, geometry, grade, throughput */, layers: CardLayers,
    furnish: SubstitutionSet, kpis: Vec<KpiDef>, freight: Vec<FreightCard>,
    requirements: Vec<RequirementRef> /* §23 MillEnvironmental, ProductStandard */, digest: Blake3 }
pub struct CardLayers { test_work: Vec<EvidenceRef>, factors: Vec<AttestedFactor>,
    caps: Vec<CapOrCorrection>, route: ModellingDecisionRef }
pub struct Stage { id: StageId, op: StageOp, factor: StageFactor, capacity: CapacityTriple,
    residence: Option<DurationDist>, draws: Vec<ResourceDraw>, residues: Vec<ResidueSpec> }
pub struct CapacityTriple { nameplate: Rate, practical: Rate, economic: EconomicCapRule }
pub struct EconomicCapRule { curve: CardId, steps: Vec<(u8 /* shifts */, Rate)> }  // largest step, contribution > 0
pub struct FibreBalance { boundary: BoundaryId, dry_solids: Ledger<ExactQty>, water: Ledger<ExactQty>,
    residues: Vec<(LotId, ResidueDisposition)> }
pub enum ResidueDisposition { ExternalRevenue(OutletRef), InternalFuel(EnergyRef),
    AvoidedPurchase(EvidenceRef), AvoidedDisposal(EvidenceRef), WasteLiability(ObligationRef) }
pub struct CostCurveCard { card: CardId, period: Interval<ForestTime>, fixed_cash: Money,
    variable: Vec<(Driver, Money)>, maintenance_capex: Money, growth_capex: Money, working_capital: WcModelRef,
    per: MeasurandId, money: MoneyBasis, internal_transfer: Option<InternalTransferValuation> /* ADR-MILL-07 */ }
pub struct InternalTransferValuation { reported_cost: ClaimRef, market: ClaimRef, opportunity: Option<ClaimRef> }
pub struct OperatingThresholds { per: MeasurandId, contribution: Money, sustaining: Money, replacement: Money }
pub struct MillOptionCard { card: CardId, run: CashPathRef, idle: IdleTerms, close: CloseTerms,
    restart: RestartTerms }
pub struct KilnSurface { domain: ValidityBox, closure: SorptionClosure, surface: SurfaceRef,
    gate: GateRecordRef }
```
**Agent view.** `mill card check` returns the binding stage per draw, the capacity triple, and out-of-box flags
with the nearest in-box card; `mill option compare` returns the three values with dated cash lines and the product
price at which the choice flips. An agent may build and compare cards in Sim; it may not attach a card to a real
mill or state a real mill's margin (E197).

### 18.10 Invariants and guards
- **INV-MILL-1** Dry solids and water close within bounds, never via a log scale or BF yield (FFOREST-REF-106/109).
- **INV-MILL-2** A card never extrapolates: outside its validity box or furnish set it refuses with P2's
  FFOREST-REF-210 (§7), naming the edge.
- **INV-MILL-3** A recovery or throughput gain is credited only up to the next binding stage's headroom on the
  same draw.
- **INV-MILL-4** `Value_idle` includes preservation, retained labour, restart and deterioration, each with an
  evidence class.
- **INV-MILL-5** nameplate ≥ practical ≥ economic at every evaluated mix; dispatch and asset decisions keep their
  own cost bases (FFOREST-REF-171, 175).
- **G-RESIDUE-1** Each residue lot takes exactly one disposition.

### 18.11 Refusals
| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-171 | INV-MILL-5 | CapacityTripleInvalid | 3 | supply nameplate ≥ practical ≥ economic |
| FFOREST-REF-172 | G-RESIDUE-1 | ResidueDoubleCounted | 3 | choose one disposition per residue lot |
| FFOREST-REF-173 | INV-MILL-1 | FibreBalanceOpen | 8 | `fforest mill balance --chain <c> --boundary <b>` (P2's 101) |
| FFOREST-REF-174 | INV-MILL-3 | GainBeyondBindingStage | 3 | `fforest mill card check --card <id>` |
| FFOREST-REF-175 | INV-MILL-5 | WrongCostBasis | 3 | gross margin for dispatch; full cash cost for run/idle/close |
| FFOREST-REF-176 | ADR-MILL-05 | KilnSurfaceUngated | 3 | empirical envelope; no control or energy-saving claim |
| FFOREST-REF-177 | INV-MILL-4 | IdleValuedCostless | 3 | `fforest mill option compare --states run,idle,close` |

### 18.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest mill outlet show` | `--node --world` (T-Outlet: fixed price, feed band, shocks) | M0 |
| `fforest mill card check` / `balance` | `--card --feed <lot-dist> --draw` / `--chain --boundary` | M2 |
| `fforest mill curve` | `--sensitivity price,log,residue,recovery` | M2 |
| `fforest mill option compare` | `--states run,idle,close` | M2 |
| `fforest kiln run` | `--charge --closure hh\|gab` (worker subprocess) | M3 |

### 18.13 Gates and kills
- **GATE-MILL-01 (M2 [month 12]), known answers.** 4 fixtures (sawmill, treating, OSB, pulp) × 4 states (base,
  price, log cost, residue loss) = 16 cases reproducing E218–E228 and E239 to the cent in rationals, plus 12 planted
  errors (double count, scale-as-identity, out-of-box, wrong basis; 3 each). Pass 16/16 and 12/12 (deterministic).
- **GATE-MILL-02 (M3 [month 18], after OPEN-MILL-1), kiln = B4-KILN (B4:456).** One species × thickness × schedule
  domain, 20 held-out charges. Pass ≥ 17/20 final moisture within ±2 pp on the stated basis, mass closure 20/20,
  time to target reported against the empirical card. OC (DERIVATION, App. D.6): a surface within tolerance on 95%
  of charges passes 0.984, one at 0.65 passes 0.044; the CP bound at 3/20 is 34.4%. A pass admits one surface to
  one domain and certifies nothing about control.
- **GATE-MILL-03 (M2 [month 12]), whole-tree balance.** Sawmill residues to pulp, OSB, and kraft with black liquor:
  3/3 close dry solids and water within bounds; 12/12 planted double counts refused (deterministic).
- **KILL-MILL-1 (M3 [month 18]).** GATE-MILL-02 fails or no held-out charges exist by M3. Fallback: the empirical
  envelope stays the only kiln model and the worker study is archived.
- **KILL-MILL-2 (M3 [month 18]).** No FS-3 card is bounded by public evidence (filings, FRS/ECHO, EIA, TPO
  aggregates; E262, E265, E277). Fallback: synthetic analog mills, and no statement about a named mill.

### 18.14 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-MILL-1 | held-out kiln charges for one domain (mill lead + §32; M3) | empirical envelope only |
| OPEN-MILL-2 | wood sorption closure, HH vs GAB adapter (mill lead + FrankenSim; M2) | run refused if undeclared |
| OPEN-MILL-3 | FS-3 mill universe and capacity evidence (mill lead + §33; M3) | labelled synthetic analogs |
| OPEN-MILL-4 | minimum efficient scale, permitting time by type (mill lead; M4) | [U] parameter; no siting claim |

### 18.15 What mills do not claim
No real mill's margin, recovery, capacity, slots or cost position (E197); no kiln-control advice or energy saving;
no model of paper or packaging beyond fibre demand; no market-power conclusion from siting runs (§19).

## 19. Wood-basket markets and price observation

A wood basket is a time-varying network of lawful, product-specific routes from land and residues to mills
(B4:342–346). This section covers owner scope §12 (customers and end markets), §13 (pricing, contracts,
benchmarks, hedging) and §17 (cycles, international competition, structural change). Home:
`fforest-market::market`, with price-process conditions in `market::process` and forecasts in
`fforest-ledger::forecast_registry` (§10).

### 19.1 What it owns and decisions served
**Owns:** market nodes and the basket graph; Layer-1 prices and observations; Layer-2 response families as world
conditions (Layer-3 agents later); price streams with vintages, licences and basis bridges; demand drivers and
channels; trade measures; price-process families; §10 forecast keys. **Decisions served:** sale timing
against price bands; lotting and reserves; destination under outlet events; siting and closure feedback (§18);
contract protection; forecast registration.

| Quantity | Value | Anchor |
|---|---|---|
| Locality | a national quote "can therefore be almost irrelevant" to a tract or mill | E199 |
| Decoupling | lumber can spike while stumpage stays flat; added mills can raise stumpage | E231 |
| Anchor | TTPT is the sole Southern stumpage anchor; LDAF is VAL with `Redacted` cells | ADJ X4 r1 |
| TTPT power | 10–11 issues by month 24 × 5 products, n_eff ≈ 12–55; δ = 0.2 needs 155 fixed-n, 325 anytime | §33.9 |
| Auction lane | ≈ 290 sales/yr (BCTS ≈ 190 incl. no-bids, WA DNR ≈ 100); BCTS FY2024–25 sold 4.62m m³ | §33.9; C062 |
| Mean reversion | DF power 8/12/26% at half-life 10/4/2 yr on 25 yr; AR(1) on a random walk → 3.7 yr | P01:254–256 |
| Timing alpha | L2 0/1.0/5.6 $/ac/yr, ≤ 0 under a random walk | P01:117 |
| Paid series | TMS, Forest2Market, Random Lengths, RISI, NCREIF, Forisk; no free delivered-log series | E276, E277 |
| CVD, 2024 POR | West Fraser 15.31, Resolute 12.42, others 14.11% | E290–E291 |
| AD, 2024 POR | Canfor 17.00, West Fraser 4.71, Resolute 13.13, others 10.64% | E290–E291 |
| Structure | Rayonier–PotlatchDeltic closed 2026-01-30; Canadian mill closures 2025–26 | E274 |

### 19.2 Verdicts on method
| Candidate | Verdict | Role |
|---|---|---|
| Layer 1: fixed prices and shocks (M0–M1); dated quotes after GATE-WOOD-05 | ADOPTED (B4:347–351; D-12) | default |
| Layer 2: partial-equilibrium supply/demand families | WORLD CONDITIONS from M1, uncalibrated (X3 r3) | structure |
| Layer 3: strategic mills and landowners | LATER (M3+), against Layers 1–2 | league worlds |
| Fixed market-power premise | REJECTED (ADJ X1 r4) | price-taker, stress, league |
| Basket elasticities from public aggregates | REJECTED; H-B4-C killed (B4:95–96) | — |
| Hedonic price model | CONDITIONAL on covariates and sample rights (B4:361–363) | auction lanes |
| Mean reversion as a system assumption | REJECTED; world family with random-walk control (P01:254) | §27 conditions |
| National lumber PPI as tract exposure | REJECTED; external driver only (E199; B4:365–367) | demand driver |

### 19.3 The basket network and why it is not identified
- **Nodes (IW-09):** mills seeded as analogs from TPO, EPA FRS/ECHO, EIA-63C and BC lists with 2025–26 closures
  applied (E262, E274; B5:177). Each carries a capacity triple (E221), residue outlets (E229), the E230 maximum
  haul and dated entry and closure `MarketEvent`s; logging and trucking capacity bind (E215); a closure lowers local
  stumpage (E238). Mill agents follow fixed price rules per world spec; strategy exists only in Layer 3.
- **Outlet concentration:** a Herfindahl index of reachable economic capacity by product within each unit's radius,
  evaluated at the base fixed prices and again at each stress world's prices (economic capacity and radius move with
  price), reported on every FS-1 world so a one-buyer basket is visible before a policy leans on it.
- **Non-identification (FACT, analytical; B4:95–96):** demand D = 40 − 0.2q with supplies S₁ = 10 + 0.1q and
  S₂ = 19 + 0.01q; both clear at (100, 20). After a −4 demand shift they clear at (86.667, 18.667) and
  (80.952, 19.810). One observation fits responses $1.14/t apart, so Layer 2 is a family of conditions, never a
  fitted point.

### 19.4 Price streams and their roles
| Stream | Measures | Role | Licence and caveats |
|---|---|---|---|
| TTPT | East Texas weighted stumpage, 5 products; 6 issues a year | CAL anchor; forecast target | T3 facts-only |
| LA LDAF | Louisiana first-sale stumpage, quarterly | VAL; `outcome_vintage_rule` | T3; suppression [U] |
| WA DNR, BCTS, BLM, IDL | winning bid per sale and P(no sale) | powered resolution lane | BCTS T2; BLM T1; others T3 |
| BC appraisal manuals | logging and haul cost equations | shape oracle (B5:146) | T2, OGL-BC (E264, E279) |
| PPI WPU0811, filings | lumber index; realized prices and volumes | drivers; top-down | T1; filings T3 (E265, E276) |
| TMS, RL, F2M, RISI | stumpage, lumber, delivered prices | human plausibility only | `T4Banned` (E281; §33) |
| FIA/TPO | removals; aggregate procurement distance | volume and radius checks | T1; TPO mills confidential (E278) |

Tiers are App. E's. With TTPT alone, forecasts target the reported mean `Σ q_i p_i / Σ q_i` over the actual
reporting support, including sale-mix changes (B4:363–365); a tract price is not a TTPT forecast (INV-MKT-1), and
the product list is OPEN-MKT-1. Outcomes resolve from hashed first-publication snapshots (P2 ADR-FCST-03; P5B
ADR-DATA-04). TTPT revises prior periods and re-posts, and LDAF's Q1-2026 pine sawtimber moved from $62.48 to
$44.96/MBF (−28%) on revision, so a revision is logged as its own event (P5B's 270), never an overwrite or a
re-score. Missing prices stay missing, and inactive and unknown mill states stay distinct (B4:367–369). None of
these streams is a dated offer, so none can populate a QuoteBook (D-12). Licensed series are `T4Banned` from every
corpus and fixture (FFOREST-REF-251, §33); TPO distances are OPEN-MKT-3.

### 19.5 End markets, customers and channels (owner §12)
- **Demand-driver cards:** new single-family, multifamily, repair and remodel, nonresidential, manufactured housing,
  furniture and cabinets, packaging and pallets, infrastructure, tissue, paper and packaging. Each states its
  denominator (volume, revenue or fibre tonnes); a share without one refuses (FFOREST-REF-107, §8).
- **Channel cards:** direct sales, wholesalers, lumberyards and dealers, big-box, component makers, brokers, each
  with lead time, inventory policy, credit terms and rebates. Channel bullwhip is a world condition (an order-up-to
  policy per tier), never a calibrated claim.
- **Customer choice:** species, grade, appearance, structural performance, moisture, treatment quality,
  certification and reliability enter as qualification prerequisites and spec revisions on outlet terms. Switching
  costs requalification time, which is why a mothballed mill's customers leave (E236). FS-1 buyers are mills: end
  markets reach FS-1 only through outlet prices under a B3 condition such as E238's "housing starts −20%".

### 19.6 Pricing, contracts, benchmarks and hedging (owner §13)
| Stage | Formation in worlds | Benchmark (what it measures) | Bridge to realized price |
|---|---|---|---|
| Stumpage | auction, negotiated | TTPT, LDAF reported weighted means | mix, access, form, date |
| Delivered logs | negotiated; quotes after GATE-WOOD-05 | none free (MOR_CASE:471) | haul, cut, rejection, quota |
| Lumber | spot, index-linked | PPI WPU0811; Random Lengths (licensed) | species, grade, freight, rebates |
| Panels, EWP, pulp, paper | negotiated, index | licensed only | thickness or grade, freight, rebates |

A **basis bridge** maps a published price to a realized one through declared adjustments (species, grade,
dimension, geography, freight, discounts, rebates, mix, lag); a headline price used as exposure without a bridge
refuses (FFOREST-REF-182). Pass-through (surcharges, index lags, reopeners) lives in `PriceFormula` (§17.9).
Exposure when log cost and product price move in opposite directions is computed on the §18.5 cost curve, on one
draw. **Hedging is deferred:** M0–M3 worlds offer only contract protection, inventory policy and integration;
financial hedges enter no earlier than M4, with contract spec, basis risk and liquidity as inputs (OPEN-MKT-4);
an earlier one refuses with FFOREST-REF-184.

### 19.7 Cycles, international competition and structural change (owner §17)
- **Price-process family (B3:353):** `MeanReverting{rho}`, `NearRandomWalk`, `RegimeShift{mu}` (housing bust,
  pandemic), `Seasonal`. Every campaign plants a random-walk control, without which spurious timing alpha of up to
  ≈ $5.6/ac/yr appears (P01:72–75). Historical 15–20-year windows calibrate and discover only (ADJ X6).
- **Stage divergence and lags:** lumber and stumpage decouple through mill capacity and inventory (E231); Layer-2
  families diverge by construction and FS-1 tests whether a ranking survives. Investment lead times and delayed
  exits are `MarketEvent` latencies that lengthen cycles (owner §17).
- **Trade measures:** `TradeMeasure{instrument, HTS scope, origin, rate, effective_date, status, source}`. The
  2024-POR AD/CVD rates are FACT (E290–E291); their simple sums are DERIVATION (E292): non-selected 24.75%, West
  Fraser 20.02%, Resolute 25.55%. Section 232 and the 2026-11-18 CVD amendment rest on R6 alone (E268,
  MOR_CASE:468) and stay `Announced` [U] (OPEN-MKT-2). Currency and Canadian supply drive the US demand node and
  carry no forecast claim.
- **Two years vs twenty:** the quote horizon (§26.4) uses measures in force and, before GATE-WOOD-05, fixed prices
  with shocks; the strategic tier uses price families and structural scenarios (regional shifts, substitution,
  construction methods, paper-grade demand).

### 19.8 Decisions
- **ADR-MKT-01 — Three layers.** Layer 1 is the default, as fixed prices with shocks until QuoteBooks exist
  (D-12); Layer 2 runs as world conditions from M1 [month 6] and Layer 3 from M3 [month 18]. B3
  MarketStructure/Adoption and B6's salvage glut need an endogenous response (B3:22, :589, :640; E216), but public
  series cannot calibrate one (§19.3).
- **ADR-MKT-02 — TTPT is the sole Southern anchor and, inside 24 months, monitor-only; LDAF is VAL.** This follows
  ADJ X4 and keeps suppressed and revised cells out of calibration (FFOREST-REF-181). At n_eff ≈ 12–55 no skill
  test is powered for δ < ≈ 0.35 (§33.9), so TTPT yields descriptive, coverage and e-process outputs only
  (ADR-FCST-04).
- **ADR-MKT-03 — The price process is a world family with a planted random-walk control.** Mean reversion is
  unidentifiable at 25 years (P01:254–256); assuming it would hand agents fake alpha.
- **ADR-MKT-04 — Trade measures are typed with status and effective date.** The owner requires announced and
  implemented measures to be kept apart (E192).
- **ADR-MKT-05 — Licensed series are never stored.** Storing them would reproduce a licensed product (E281).
- **ADR-MKT-06 — No financial hedging before M4.** Contract protection and inventory policy cover FS-1; hedges
  would add basis-risk claims the data cannot yet support.
- **ADR-MKT-07 — Market-power claims need independent evidence** and sensitivity to competitors that fit equally
  well (B4:356–360).

### 19.9 Types and interfaces (DESIGN)
Persisted: `MarketObservation`, `TradeMeasure`, `ResponseFamily`, `MarketEvent` (FMT-MKTOBS-1); forecasts are §10's.
```rust
// fforest-market::market, price processes in market::process.
pub struct MarketNode { id: MarketNodeId, kind: NodeKind /* mill, yard, export, demand */,
    capacity: Option<CapacityTriple>, outlets: Vec<ResidueOutletRef>, opened_at: ForestTime }
pub enum MarketEvent { MillClosure { node: MarketNodeId, at: ForestTime, notice_days: u32 },
    MillOpening { node: MarketNodeId, at: ForestTime, ramp: RampRef },
    ResidueOutletLoss { node: MarketNodeId, at: ForestTime },
    Curtailment { node: MarketNodeId, shifts: u8, span: Interval<ForestTime> } }
pub struct ResponseFamily { id: WorldConditionId, product: ProductSpec, supply: PiecewiseCurve,
    demand: PiecewiseCurve, clearing: Clearing /* PartialEq | MinCostWelfare */,
    calibration: NotCalibrated /* unit type: no calibrated variant can be constructed */ }
pub struct MarketObservation { stream: StreamId, region: RegionRef, product: ProductSpec,
    per: MeasurandId, money: MoneyBasis, weighting: Weighting, support: ReportingSupport, vintage: Vintage,
    snapshot: Blake3 /* first publication; a revision is a new observation */, access: LicenceTier,
    purpose: Purpose, value: ClaimRef }   // no conversion into OutletOffer (G-OFFER-1)
pub struct BasisBridge { from: StreamId, to: ExposureRef, adjustments: Vec<(AdjKind, ClaimRef)> }
pub struct DemandDriverCard { segment: Segment, denominator: Denominator, path: ScenarioPathRef,
    substitution: Vec<SubstitutionCurve> }
pub struct TradeMeasure { instrument: Instrument, scope: HtsScope, origin: Origin, rate: Ratio,
    effective: Option<ForestTime>, status: MeasureStatus /* Announced | Implemented */, source: EvidenceRef }
pub enum PriceProcess { MeanReverting { rho: Ratio }, NearRandomWalk, RegimeShift { mu: Ratio }, Seasonal }
// Forecasts are §10 `ForecastRecord`s whose estimand is a market `ObservationKey`.
```
**Agent view.** `market basket show` returns nodes, the concentration KPI, active conditions and the layer that
priced each number; `forecast register` (§10) on a TTPT observation key returns a registry receipt and release
date; Layer-2 numbers carry `world_condition_id` and `calibration: none`. An agent may register forecasts, stress
events and compare policies across conditions; it may not call a Layer-2 price calibrated, treat an aggregate as a
bid, or store a licensed value.

### 19.10 Invariants and guards
- **INV-MKT-1** A forecast targets an observation key on its stream's reporting support, else FFOREST-REF-102.
- **INV-MKT-2** Every Layer-2/3 price carries its world-condition id and `NotCalibrated`, enforced by the type.
- **INV-MKT-3** Only `Implemented` measures with an effective date enter Real-anchored worlds.
- **INV-MKT-4** Elasticities exist only as families or bounds; a point fitted to aggregates is FFOREST-REF-104.
- **INV-MKT-5** Timing-sensitive confirmations include a `NearRandomWalk` world (FFOREST-REF-178); G-OFFER-1 applies.

### 19.11 Refusals
| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-178 | INV-MKT-5 | NoRandomWalkControl | 3 | add a `NearRandomWalk` control world |
| FFOREST-REF-179 | INV-MKT-2 | Layer2PriceUnlabelled | 3 | attach the world-condition id; never "calibrated" |
| FFOREST-REF-180 | INV-MKT-3 | AnnouncedAsImplemented | 3 | `fforest market trade show --product <p> --as-of <t>` |
| FFOREST-REF-181 | ADR-MKT-02 | ValStreamCalibrated | 3 | calibrate on TTPT; hold LDAF out |
| FFOREST-REF-182 | — | ExposureWithoutBridge | 3 | build a `BasisBridge` (§19.6) |
| FFOREST-REF-183 | ADR-MKT-07 | MarketPowerUnsupported | 3 | run price-taker, stress and league worlds |
| FFOREST-REF-184 | ADR-MKT-06 | HedgeBeforeMilestone | 3 | contract protection; hedges from M4 with a contract spec |

### 19.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest market basket show` | `--world [--kpi concentration]` | M0 |
| `fforest market observe` | `--stream ttpt\|ldaf\|wadnr\|bcts` | M0 |
| `fforest forecast register` (§10) | `--question ttpt:<product>:<release> --rule strict` | M0 |
| `fforest market stress` | `--event mill-closure:<node>\|residue-loss:<node> --layer 1\|2` | M1 |
| `fforest market trade show` | `--product --origin --as-of` | M1 |

### 19.13 Gates and kills
- **GATE-MKT-01 (M4 [month 24]), TTPT resolution monitor; amends B4-MARKET (B4:454; ADJ X3 r5).** A registered
  monitor, never a skill gate (ADR-FCST-04). Six issues a year give 10–11 releases × 5 products = 50–55 slots by
  month 24, each registered before release as a §10 `ForecastRecord` and resolved from its hashed first-publication
  snapshot (revisions: P5B's 270). It publishes descriptive error against last-release carry-forward,
  `BernoulliMixtureCs` coverage and a `PairwiseRace` e-process against carry. Pass (DESIGN): ≥ 10 releases and
  ≥ 90% of registered slots resolve, which a correct pipeline meets whenever TTPT publishes. Skill is reported only
  if n_eff ≥ n_req (ADR-FCST-05); at n_eff ≈ 12–55 against n_req ≈ 155 fixed-n or ≈ 325 anytime-valid for δ = 0.2
  at α = 0.05 (≈ 370 at α_1 = 0.025; P02:78–80, C099) it reports "not powered" (ADJ X4 r2; PM-6). There is no MAE
  pass rule: B4's "MAE below carry-forward" passes a no-skill carry-plus-noise forecaster 45% of the time
  (DERIVATION, X3 Appendix A P3).
- **GATE-MKT-02 (M4 [month 24]), re-check of the auction-lane count.** GATE-FCST-03 (§10) owns the threshold and
  runs at M3: one e-process per author over BCTS + WA DNR bids, n_req ≈ 370 at i = 1 (α_1 = 0.025), against ≈ 435
  sales by month 18 at ≈ 290 a year (§33.9). At month 24 (≈ 580 sales) this gate re-counts the independent
  resolutions in that record against the same n_req. The pass is mechanical (P = 1 for a correct registry): every
  counted bid registered before its auction with a cluster id, and the count reported against n_req.
- **GATE-MKT-03 (M1 [month 6]), Layer-2 falsifier (ADJ X3 r3; IW-09).** For each closure or opening in TTPT's
  region (E274) registered after the family, its predicted sign for the affected product's stumpage is scored in
  one pre-registered window, the first release after the effective date. A family contradicted on any such
  prospective event is not admitted; archived events only lower its discovery weight (ADR-FCST-06). OC: a family
  with no information survives k events with 0.5^k (0.031 at k = 5; a ±2-release window passes one event 96.9% of
  the time), so below k = 5 a pass reads "unfalsified". At k = 0 the record is NotRun and families run as labelled
  `NotCalibrated` conditions.
- **KILL-MKT-1 (M1 [month 6]).** Every family fails GATE-MKT-03. Fallback: MarketStructure conditions run as
  exogenous price shocks with stress bounds, the same outlet shocks M0–M1 uses.
- **KILL-DATA-01** (§33.10; ADJ X4 r9) keys on TTPT continuity with an East-TX-only fallback; markets and woodflow
  inherit it.

### 19.14 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-MKT-1 | TTPT product list and per-average counts, P02:215 (market lead + §33; M0) | 5 rows (§33.9); unweighted |
| OPEN-MKT-2 | Section 232 layer and CVD amendment, E268 (market lead; M1) | `Announced` [U]; not in Real |
| OPEN-MKT-3 | TPO procurement distances; mill-level confidential, E278 (lead + §33; M2) | falsifier "not run" |
| OPEN-MKT-4 | hedging instrument specifications and liquidity (market lead; M4) | no financial hedges |

### 19.15 What markets do not claim
No calibrated Southern stumpage forecast within 24 months (ADJ X4 r2; PM-6); no elasticity, market power or
clearing price for any real basket; no firm price or quote for any real tract, mill or product; no trade-policy
forecast, since each measure is a typed fact with a status, or [U].

## 20. Valuation and capital allocation (LEV, DCF, HBU, acquisitions, dispositions)

Value turns cash paths into opinions of worth and compares uses of capital. It covers the capital and valuation
parts of owner §21: asset DCF, comparable transactions and NAV for timberland; normalized earnings, replacement
economics and ROIC for manufacturing; sensitivities with real and nominal kept consistent; and scrutiny of
inflation-hedge and diversification claims. Depletion, recognition and tax belong to §25. Home:
`fforest-market::value` (→ `fforest-value` at M2); acquisitions, dispositions and HBU in `fforest-capital` from M4.

### 20.1 What it owns and decisions served
**Owns:** LEV and Faustmann; existing-stand value and continuation; DCF with explicit terminal rules; comps, cost
views and NAV; mill valuation; capital candidates and the `CapitalProgram`; entity graph, covenants and liquidity
floor; return-claim decomposition. **Decisions served:** rotation and the option to delay (E186); acquire, retain,
sell or delay; HBU, roads, carbon participation and mill capex; buybacks and dividends at FS-3; bid prices.

| Quantity | Value and basis | Anchor |
|---|---|---|
| FS-1 LEV | KA-1b (thinned, with carry): −$263.15 per planted acre at 5% real (synthetic fixture) | B4:517–518 |
| FS-1 PV | operating PV $73.048m pay-as-cut, $77.335m hybrid; continuation PV $16.950m | B4:518–529 |
| Break-even | $730.48 and $773.35/ac; at the illustrative $200m, NPV −$126.952m and −$122.665m | B4:532–534 |
| Report IRR | 3.8% reproduces in 9 cells within 0.05 pp; appreciation-driven; year-1 yield ≈ 1.33% | P01:136–150 |
| Report stumpage | 15% above Q3-2026 South-wide on its own mix ($21.50 → $18.37/t) | P01:98–99 |
| Bare-land LEV | −$182 to +$580/ac at 2026 prices, 4–6% real | P01:100–102 |
| Carry | KA-1a: $333.53 − 35/0.05 = −$366.47; the "Faustmann refuter" was a carry artefact | ADJ X4 |
| Levers $/ac/yr | L1 rotation 0.7/1.2/5.6; L12 capital 0/2.5/15 (can be < 0); L9 HBU 0.02/0.2/1.5 | P01:112–118 |
| Baselines | baseline choice changes measured uplift 2–4×; the report gives no LEV | P01:348; MOR_CASE:466 |

### 20.2 Verdicts on method
| Candidate | Verdict | Role |
|---|---|---|
| LEV `(−C0 + Σ F_t/(1+r)^t)/(1 − (1+r)^(−T))`, stationary cycle | ADOPTED (B4:371–373) | bare land, regeneration |
| Finite or stochastic continuation under drift | ADOPTED (B4:375–377) | Real-anchored default |
| Income/DCF, screened comps, cost view | ADOPTED (B4:381–386) | value opinion |
| Unmatched comp as a point mark | REJECTED; broad scenario only (B4:385–386) | — |
| Appraisal-index returns as transaction evidence | REJECTED (owner §21) | separate lane |
| One `CapitalCandidate` type on one `ScenarioIndex` (Helm II) | ADOPTED (R2:869–926) | FS-3 capital |
| G-CAP-A reference class, -B joint CVaR, -C stability, -D no laundering | ADOPTED (R2:914–917) | capital guards |
| Minimax regret as the headline | REJECTED: depends on the slate (X3:59) | shown, never decides |

### 20.3 Value views, continuation and the terminal mark
- **LEV:** an existing stand is worth its remaining cash plus discounted LEV at the regeneration boundary;
  final-harvest cash and bare-land continuation count once. Time is physical `ForestTime` (§8); real cash is
  discounted at real rates and nominal at nominal (INV-VAL-2). Carry is always stated: unthinned KA-1a gives
  $333.53 without carry and −$366.47 with $35/ac/yr at 5% (ADJ X4); the age-15 thin adds $103.32, so thinned KA-1b
  gives $436.85 and −$263.15 (§15). Records hold the exact rationals; text quotes cents.
- **Terminal rule:** `ContinuationSpec.rule` is a `TerminalValueRule`. Confirmation uses `TabulatedContinuation`:
  one policy (default BL-4), registered before any draw and tabulated once per truth member as V_cont(site, age,
  stock, price state), never picked on the realized path or stepped inside a request (§27.9). Discovery and
  standalone DCF may use `FiniteHorizonWithRollout`, `LevBareLand` or `AppraisalCrossCheck`; GATE-GYM-TV-01
  measures the table-vs-rollout gap (IW-03). Value supplies the roll-forward identity closing = opening + growth −
  mortality − harvest ± remeasurement (E211) and score = PV(cash) + PV(mark) − PV(liabilities).
- **Identity replay:** for normal FS-1 pay-as-cut, age-state value at t = 0 equals the 30-year DCF plus continuation
  exactly in rationals (B4:521–522); every value receipt replays it.
- **Flip thresholds** (B4:476–480) are screens, not yield predictions: to beat cutting now, age-29 gross must exceed
  `1.05 × 2150 + 35 + 0.05 × (−263.15) ≈ $2,279.34/ac`; to match the age-15 thin, no-thin needs age-28 gross above
  `2150 + 160 × 1.05^13 ≈ $2,451.70/ac`.
- **Comps** record date, exposure, tenure, age and product mix, post-cut inventory, access, easements, bundled
  assets, working capital and terms, with evidenced adjustments (B4:381–386). NCREIF is paid; public substitutes are
  SEC deal disclosures, state trust sales, Forest Legacy appraisals and recorded sales (E277).
- **Manufacturing:** normalized earnings from the §18 cost curve, replacement economics from its replacement-return
  threshold, ROIC with sustaining capex at its normalized level (owner §21). Every receipt carries a tornado over
  discount rate, growth family, harvest schedule, prices and capex on one ScenarioIndex.

### 20.4 Capital alternatives and the CapitalProgram
- **Alternatives (B4:387–393):** acquire, retain, sell, reserve or delay; HBU; roads and contracts; compatible
  carbon; mill capex; intensification; easements; buybacks and dividends at FS-3. Each is a `CapitalCandidate` whose
  stage gates reveal information and offer recourse (R2:869–893). Its parcels and income class pass §22.6's
  `CompatibilityRow` matrix before it joins a program; a conflict refuses with P3C's FFOREST-REF-124 (ADR-CARB-06).
- **One ScenarioIndex**, extended with wood-basket price, disturbance, regulatory, insurance and growth paths
  (B6:407–412; R2:931); common random numbers make candidate differences meaningful.
- **Program:** `CapitalProgram` optimizes a mandate objective (§26.6) under budget, liquidity floor, covenants and a
  CVaR limit on joint draws. KPIs carry published shadow prices, and a Goodhart alarm fires when one leaves its band,
  catching over-harvest to hit short-term EBITDA (R2:908, :934).
- **Carbon cash** comes only from eligible, contracted or issued states, net of permanence, fees and displaced
  harvest (B4:390–392); eligibility is §22's. **Winner's curse:** L12's sign is uncertain (P01:112), so a bid is
  judged against the reference class of realized deals, not the seller's appraisal (G-CAP-REF).

### 20.5 Acquisitions, dispositions and HBU
- **Acquisitions:** most purchases are asset acquisitions [verify per deal]; price is allocated by relative fair
  value to land, merchantable and pre-merchantable timber, roads and sometimes mineral, carbon or HBU value
  (R4:496–513). FrankenForestry computes the allocation and opening depletion rate; §25 and the FA bridge post them
  at M4 (OPEN-VAL-2).
- **Dispositions** are event sequences (bid, award, removal, acceptance, cash, closeout; B4:417–419) with retained
  rights, cutting periods and obligations transferred explicitly.
- **HBU** extinguishes timber continuation on its acres, so value never counts both (G-HBU-1; B4:392–393). Each HBU
  alternative carries title, development and approval assumptions, cash timing, retained rights, §23 obligations and
  rollback taxes [U]; gains are reported apart from recurring cash (E237); REIT dealer-sale exposure routes
  development to a TRS [verify] (R4:582–600).

### 20.6 Return claims under scrutiny (owner §21)
Every IRR splits into operating yield and appreciation: the report's 3.8% is appreciation-driven, with a year-1
cash yield of 1.33% (P01:145–150). Appraisal-index returns, transaction evidence and listed-stock performance stay
in separate lanes, compared only after leverage, fees and liquidity are on one basis. Inflation hedging and
diversification are HYPOTHESES, tested on stated series with their support and window, never asserted. REITs, TIMO
funds, family owners and integrated firms differ in taxes, fees, leverage, distribution rules and horizon; those
enter through the mandate card (§26.6) and §25's entity rules, never as a value adjustment.

### 20.7 Decisions
- **ADR-VAL-01 — LEV and continuation count once, in rationals.** The FS-1 identity replay makes any double count
  mechanically visible (B4:521–522).
- **ADR-VAL-02 — Carry is a declared term of every known answer.** An undeclared carry produced a published
  "refuter" (ADJ X4).
- **ADR-VAL-03 — Real-anchored worlds use finite or stochastic continuation, with sensitivity.** Pervasive drift
  breaks the stationary premise behind LEV (B4:375–377).
- **ADR-VAL-04 — Comps support scenarios, not point marks, unless matched with evidence.** Unmatched comps launder
  location and inventory differences.
- **ADR-VAL-05 — One `CapitalCandidate` type on one `ScenarioIndex`.** Uses of capital compete only when drawn from
  the same joint paths (R2:926).
- **ADR-VAL-06 — `fforest-capital` unlocks at M4.** HBU, acquisitions and dispositions lie outside the wedge
  (B5:179), and FS-3 needs them at M4 (spine §S7 item 7).
- **ADR-VAL-07 — Every return claim is decomposed** into yield, appreciation and mark source, which answers owner
  §21's scrutiny request by construction.

### 20.8 Types and interfaces (DESIGN)
Persisted: `ValueOpinion`, `ContinuationSpec`, `CashflowLine`, `CapitalCandidate`, `CapitalProgram`
(FMT-CAPPROG-1).
```rust
// fforest-market::value (→ fforest-value, M2); fforest-capital (M4).
pub struct CashflowLine { amount: Money /* integer minor units */, payer: Party, payee: Party,
    entity: EntityId, contract: Option<ContractId>, at: ForestTime, basis: MoneyBasis, tag: CashTag }
pub enum CashTag { Realized(EvidenceRef), Scenario(DrawId) }
pub struct ContinuationSpec { rule: TerminalValueRule, carry: CarryTerm /* Included(rate) | Excluded */,
    rate: RateClaim /* §8: value, MoneyBasis, compounding, day count */, horizon_end: ForestTime }
pub enum TerminalValueRule { TabulatedContinuation { policy: BaselineId /* default BL-4 */, table: Blake3 },
    FiniteHorizonWithRollout { policy: PolicyRef, rollouts: u32 }, LevBareLand, AppraisalCrossCheck(EvidenceRef) }
// Confirmation tasks accept TabulatedContinuation only (§27.9).
pub struct ValueOpinion { asset: AssetRef, as_known_at: ForestTime, income: CorridorRef,
    comps: Option<CompSet>, cost: Option<CorridorRef>, continuation: ContinuationSpec,
    identity: IdentityReceipt, tornado: TornadoRef, returns: ReturnDecomposition, label: ValueLabel }
pub enum ValueLabel { Full, PartialValue(Reason) }
pub struct ReturnDecomposition { operating_yield: Ratio, appreciation: Ratio, source: MarkSource }
pub enum MarkSource { Transaction(EvidenceRef), Appraisal(EvidenceRef), Model(ClaimRef) }
pub struct CapitalCandidate { id: CandidateId, kind: CandidateKind, stages: Vec<StageGate>,
    entity: EntityId, parcels: Vec<ParcelId>, income_class: IncomeClass /* §22.6 */, cashflows: Vec<CashflowLine>,
    rights_retained: Vec<RightsBundleRef>, obligations: Vec<ObligationRef>, kpis: Vec<KpiEffect>,
    reference_class: RefClassRef }
pub enum CandidateKind { Acquire, Retain, Sell, Delay, HbuConvert, Road, Carbon, MillCapex, Intensify,
    Easement, Buyback, Dividend }
pub struct StageGate { cost: Money, reveals: Vec<ObservationKey>, recourse: Vec<PolicyRef>,
    approvals: Vec<Role> }
pub struct CapitalProgram { entity_graph: EntityGraphRef, candidates: Vec<CandidateId>, budget: Money,
    liquidity_floor: Money, covenants: Vec<Covenant>, cvar: CvarLimit, kpi_prices: Vec<(KpiId, Money)>,
    objective: MandateObjectiveRef /* §26 */, index: ScenarioIndexRef, stability: Stability }
pub struct Stability { resamples: u32 /* 1,000 whole ScenarioIndex worlds */, key: PhiloxKey, threshold: Ratio }
```
**Agent view.** `value compare` returns corridors per alternative, the return decomposition, the tornado, flip
thresholds, `PartialValue` whenever continuation is unknown, and `next_actions` such as
`fforest value lev --carry excluded` and `fforest decision card build`. Every value prints "model value under
stated assumptions; not an appraisal" (OPEN-ENV-1). An agent may compute values in every world; it may not give a
real party an appraisal, tax view or investment advice (MOR_CASE:41).

### 20.9 Invariants and guards
- **INV-VAL-1** Continuation, terminal sale and HBU proceeds never overlap on the same acres and dates (G-HBU-1).
- **INV-VAL-2** Real cash is discounted at real rates and nominal at nominal; a mix is FFOREST-REF-115/117 (§8).
- **INV-VAL-3** Every value receipt carries an exact replay, age-state value = DCF + continuation (FFOREST-REF-186).
- **INV-VAL-4** CVaR and VaR use joint ScenarioIndex draws only; tails from marginals refuse with P3C's
  FFOREST-REF-123.
- **INV-VAL-5** A selection with frequency < 0.8 over 1,000 resampled ScenarioIndex worlds is labelled fragile, with
  its MC SE (G-CAP-C).
- **G-CAP-REF** An acquisition or disposition without a reference class refuses (FFOREST-REF-187; the G-CAP-A
  analogue). A missing carry term raises §15's FFOREST-REF-147.
- **G-CAP-OPT** Option value needs a stage gate revealing a named observation and a recourse policy that uses it
  (the G-CAP-D analogue).

### 20.10 Refusals
| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-185 | INV-VAL-1 | TerminalValueDoubleCounted | 3 | one terminal disposition per acre and date |
| FFOREST-REF-186 | INV-VAL-3 | IdentityReplayFailed | 8 | `fforest value dcf --plan <digest> --continuation <rule>` |
| FFOREST-REF-187 | G-CAP-REF | NoReferenceClass | 3 | `fforest refclass list` / attach a realized-deal class |
| FFOREST-REF-188 | ADR-VAL-04 | UnmatchedCompAsMark | 3 | widen to a scenario or match the comps |
| FFOREST-REF-189 | G-CAP-OPT | OptionValueLaundered | 3 | stage the candidate with a revealing gate and recourse |
| FFOREST-REF-190 | ADR-VAL-03 | PartialValueAsTotal | 3 | declare continuation or accept `PartialValue` |
| FFOREST-REF-191 | ADR-VAL-05 | CandidateIncomplete | 3 | add entity, cash timing, retained rights, obligations |

### 20.11 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest value lev` | `--regime --rate --carry included\|excluded --basis real` | M0 |
| `fforest value dcf` | `--plan <digest> --continuation <rule> --tornado` | M1 |
| `fforest value compare` | `--alternatives --index` | M1 |
| `fforest value decompose` | `--irr --source transaction\|appraisal\|model` | M2 |
| `fforest capital candidate add` / `program check` | `--kind --stages --entity` / `--program --bootstrap 1000` | M4 |

### 20.12 Gates and kills
- **GATE-VAL-01 (M1 [month 6]), known answers.** Exact rational equality on KA-1b's FS-1 LEV −$263.15/ac, KA-1a's
  carry pair $333.53 / −$366.47, the FS-1 identity replay, the flip thresholds $2,279.34 and $2,451.70 and the
  break-evens $730.48 and $773.35/ac; 12 planted errors (missing carry, real/nominal mix, double continuation; 4
  each) all refused. Deterministic, so a correct build passes with P = 1. Feeds GATE-GYM-KA-01 (§27).
- **GATE-VAL-02 (M4 [month 24]), capital program.** Selection frequency over B = 1,000 resampled whole ScenarioIndex
  worlds (PhiloxKey-seeded; MC SE 0.013 at 0.8) reported on FS-3 fixtures; 8 planted cases (2 each: laundered
  option, marginal CVaR, missing reference class, HBU double count). Pass 8/8 refused and every fragile selection
  labelled. OC of the label (DERIVATION): a selection at true frequency 0.82 is called fragile 4.7% of the time,
  one at 0.78 is caught 93.3%. Cost: resampling reuses cached cash paths, so it costs B × t_prog; TARGET ≤ 5% of
  GATE-GYM-COST-01's 22.4 core-h, i.e. t_prog ≤ 4.0 core-s, measured here.
- **KILL-VAL-1 (M4 [month 24]).** Fewer than 5 matched public transactions within 3 years in the FS-3 region (a
  DESIGN threshold, fixed now). Fallback: income corridors only, no NAV point.

### 20.13 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-VAL-1 | public comps corpus for the FS-3 region, E277 (value lead + §33; M3) | income corridors only |
| OPEN-VAL-2 | R4 [verify] items: ASC 805-50, Reg. §1.611-3, §1060, ASC 610-20/606, TRS (§25; M4) | none asserted |
| OPEN-VAL-3 | reference class of realized timberland deal outcomes (value lead; M4) | acquisitions refused |

### 20.14 What value does not claim
No appraisal, fair value, tax position or investment advice for any real party (MOR_CASE:41); no claim that
timberland hedges inflation or diversifies a portfolio; no calibrated HBU premium or carbon proceeds; no NAV point
from unmatched comps.


## 26. DecisionCards, the PlanOfRecord and the company tier

Agents author and humans ratify the economic decision objects defined here, and the company tier scores whole
timberland companies. One acyclic digest graph links them: PolicyArtifact (§27) → PlanCertificate (§16) →
DecisionCard → PlanOfRecord. This section owns the `PlanOfRecord` type and content; §28 owns ratification and
release. Homes:
`DecisionCard`, `OperatingPlan` and `PlanOfRecord` in `fforest-market::value` (→ `fforest-value`, M2), with §28's
`PlanLineRef` in `fforest-core::authz` pointing into them; the company tier in `fforest-capital` (M4).

### 26.1 What it owns and decisions served
**Owns:** DecisionCards (alternatives, loss, flips, VOI, tail field); the two-tier split; the `PlanOfRecord` (lines,
tolerances, triggers, contingencies, envelopes); mandate cards serving as the investment policy statement (IPS);
company KPIs with shadow prices; QoE gates; the interface to §25's after-tax scoring. **Decisions served:** every slow
decision (rotation, sale programme and format, regime, roads, acquisitions, dispositions, HBU, carbon, mill capex)
and the annual plan agents author and humans ratify. Harvest timing is never mandate-eligible (B7:31, :293).

| Quantity | Value | Anchor |
|---|---|---|
| Quote horizon | years 1–2 hold 9.0% of FS-1 operating PV ($6.603m of $73.048m); years 1–5 hold 21.0% | X3:17 |
| Regret decoy | in {idle (0,0), reserve (70,45), all_weather (55,52)}, decoy (20,100) flips the pick | X3:59 |
| EV rule | reserve beats all_weather iff p(disruption) < 15/22 | X3 App. A P2 |
| Option sign | costs (24,20,20): +$1.384m; with a 125k cap: +$3.732m; (24,22,22): −$0.154m | X3:72–74 |
| Terminal state | ≈ 53% of episode value sits in the terminal state | IW-03 |
| Robust headroom | 3.0/10.6/34.3 $/ac/yr; the central value is 17.6% of net cash | P01:124–129 |
| LLM in loop | 5.4×10⁹–5.4×10¹⁰ tokens per evaluation, so PolicyArtifacts are scored instead | P01:441 |

### 26.2 Verdicts on method
| Candidate | Verdict | Role |
|---|---|---|
| Helm card with do-nothing and buy-evidence options | ADOPTED (mining §22, :4800–4895; B4:406–410) | slow decisions |
| Contingent policy envelope (H-B4-E) | UNFIRED; GATE-DEC-01 before any SURVIVE (ADJ X3 r4; D-3) | strategic tier |
| H-B4-E quote-tier recourse at M0–M1 | GATED behind Shadow/MVC-2 data (D-12) | fixed-price checks |
| Two tiers: quote horizon and strategic | ADOPTED (ADJ X3 r4) | card structure |
| Minimax regret as headline | REJECTED (X3:59) | displayed only |
| EV with joint CVaR, frozen slate, leave-one-out stability | ADOPTED (ADJ X3 r4) | headline rule |
| Preposterior VOI by nested MC with SE | ADOPTED (mining §22) | buy-evidence |
| VaR95 and CVaR95, or Indeterminate with estimator path | ADOPTED (ADJ X3 r6; INV-AUTH-5) | mandate eligibility |
| In-episode LLM micro-actions | REJECTED for scoring (P01:441; IW-05) | agents author plans |

### 26.3 The digest graph
Each artifact stores its parents' digests and never a descendant's, so the graph is acyclic; a changed parent stales
every descendant (FFOREST-REF-192, exit 6).
- **PolicyArtifact (§27):** the root. It runs on the frozen interpreter with an open-loop arm (ADJ X1 r2).
- **PlanCertificate (§16.4):** its `policy` field holds the PolicyArtifact digest; it adds the feasible primal,
  bounds or the reason they are absent, rule editions and the pricing mode (fixed prices at M0–M1; QuoteBook and
  reservation snapshots only after GATE-WOOD-05).
- **DecisionCard:** certificate digests, pricing-mode or QuoteBook digests, the ScenarioIndex digest, the slate
  digest.
- **PlanOfRecord:** the PolicyArtifact digest, card and certificate digests per line, tolerance streams and the
  plan it supersedes.

A qualification or confirmation receipt confers no release authority (ADJ X1 r9), and Sim, Shadow and Replay
receipts never satisfy a Real guard (INV-P3).

### 26.4 DecisionCard and the two tiers
- **Fields:** question, owner, `as_known_at`; alternatives (always do-nothing and `buy_evidence`); loss, flips, KPI
  prices, info options, UU terms, monitors, kill gates and registered forecasts; weakest-colour headline, signoffs,
  refusals; and a `TailField`: VaR95, CVaR95 and breach probability with bounds, or `Indeterminate{path}`. VaR
  alone hides tails (a 4% chance of a $1m loss has VaR95 = $0 and CVaR95 = $800k; ADR-AUTH-03), so a §28
  `tail_ceiling` compares CVaR95. There is no authority field. Each alternative binds a recourse policy, its
  obligations and retained rights (B4:406–410).
- **Quote-horizon tier** (years 1–2 by default, OPEN-DEC-2). **At M0–M1, and until GATE-WOOD-05 admits a
  Shadow/MVC-2 feed, this tier is a fixed-price check under outlet shocks:** alternatives are certified plans at
  stated fixed outlet prices, stressed by `MarketEvent` closures, curtailments and residue-outlet losses, with flips
  stated in those prices. H-B4-E's quote-tier recourse (contingent plans against time-stamped offers and reserved
  capacity, spine §S7 item 6) is gated behind that admission (D-12); building it on synthetic offers is refused
  (FFOREST-REF-162).
- **Strategic tier** (the remaining ≈ 91% of FS-1 PV): alternatives are PolicyArtifacts scored across B3 conditions
  including PriceProcess, MarketStructure and Adoption (B3:353); the headline is EV with CVaR on joint draws, regret
  shown alongside.
- **Frozen slate (G-DEC-SLATE):** frozen and digested before evidence, with any change re-freezing it; every
  headline reports leave-one-out stability (drop each alternative in turn; does the choice change?).
- **VOI:** preposterior nested Monte Carlo with SE, net of acquisition and delay cost (B4:410–413); Indeterminate
  within 2·SE; zero when no result could flip the choice. Retrospective cards are rebuilt bitemporally with nothing
  after `as_known_at` (G-DEC-HINDSIGHT); a lookahead refuses with P2's 108.

| Action class | Estimator | Status |
|---|---|---|
| Dispatch | none yet | Indeterminate; no mandate before GATE-WOOD-03, then only per D-13 (§17.7) |
| Sale acceptance within a ratified line | tolerance-bounded line exposure | DESIGN, M2 (OPEN-DEC-1) |
| Harvest timing, land sale, easement | none: never mandate-eligible (B7:31) | — |

### 26.5 The PlanOfRecord body: the Operating Plan
The `OperatingPlan` IR (IW-05) is the PlanOfRecord's body. The `PlanOfRecord` (B7) wraps it with digest, version,
the plan it supersedes, world, period, recipients and a salted commitment; §28 ratifies it with `HumanRoot`
signatures and owns line release, leases, earned-autonomy levels and the ratifier gate (ADJ X5 r2, r4).
- **Scope and prescriptions:** entity, tracts, period and next scheduled epoch; prescriptions per stand class
  (forest type × site class × age class × condition) with per-stand overrides (§15).
- **Sale programme (§17):** units, operability windows, sale format, merchandising and destination specs; each
  line is a `PlanLine` with `LineTolerances` (price: reserve ≥ index × k on a pinned stream and vintage; volume
  ± x%; window ± w days) and the rule editions it relies on.
- **Triggers** are declarative and bounded: "damage ≥ 30% BA from a named event → prepare salvage within 90 days"
  (E216); "pulp outlet lost within haul range → defer thinnings" (E229); "sawtimber stumpage below band → defer final
  harvests up to 3 years" (E186). **Contingencies:** wet-weather swap lists, salvage rules, mill-outage reroutes.
- **Envelopes:** clear-cut acres per year, spend caps, CVaR limit, counterparties and irreversibility classes, with
  IW-05 classes mapped to B7 as I ↔ `R3Permanent`, II ↔ `R2Rotation`, III ↔ `R0Free`/`R1Bounded`.
- **Economic conformance** is checked here (authority conformance is §28's): every tolerance names a stream and
  vintage (FFOREST-REF-197); every line is covered by a §16 certificate at its pricing mode, plus a §17 reservation
  snapshot only once GATE-WOOD-05 has passed; triggers use registered observation keys only. Lease expiry and the
  send-time `ReliefPending` recheck (§23) are §28.7's.

### 26.6 The company tier
- **Mandate card (IPS):** the objective depends on owner type (IW-05; E194). REIT: AFFO and NAV per share. TIMO:
  fund IRR to a dated exit plus the exit mark. Family: multi-generation value above a liquidity floor. Crown
  licensee: within the AAC and its obligations. The card also sets CVaR, certification, carbon stance, HBU and
  distribution policy; a task without an objective refuses (FFOREST-REF-199).
- **Entity graph:** REIT/TRS, fund, operating companies and mills with intercompany flows; internal realized cash
  pairs are eliminated, and intercompany profit follows §25's elimination rule (FFOREST-REF-511; §34); FS-3 entity
  templates are OPEN-DEC-3.
- **KPIs with shadow prices (R2:908):** merchantable t/ac, growth by product, drain/growth by age class, stumpage
  $/t, value recovery $/log t, OEE, kiln yield (E240); a Goodhart alarm watches for over-harvest.
- **QoE gating (E237; G-QOE-1):** all nine §25.3 QoE classes run before any recurring metric, and a flagged item
  cannot enter a recurring metric or company score (FFOREST-REF-198): harvest above normalized age-class capacity
  (1), land-sale gains as recurring (2), internal logs below market (3, from §18's `InternalTransferValuation`),
  maintenance capex below sustaining (4), working-capital liquidation (5), inventory hiding replacement cost (6),
  acquisitions lifting EBITDA while ROIC falls (7), mills at peak spreads on spot earnings (8) and deferred
  reforestation (9).
- **Biological capital and tax:** each company period reconciles the roll-forward (E211; IW-03) while the gym owns
  the sealed mark (§27). After-tax scoring (IW-15) is §25's (REIT/TRS, §631(b), §611, §194 [U per §25]): the tier
  passes pre-tax entity cash and receives after-tax lines, via a local exact ledger at M3 and FA from M4. FS-3 at M4
  runs the full tier: entity graph, mills (§18), capital program (§20), mandate and lint.

### 26.7 Decisions
- **ADR-DEC-01 — One acyclic digest graph.** PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord, with
  any upstream change staling everything downstream (ADJ X3 r6), makes a ratified plan auditable back to its
  evidence; no artifact stores a descendant's digest, so no digest depends on itself.
- **ADR-DEC-02 — Two tiers, two evidence rules.** The quote horizon holds ≈ 9% of FS-1 PV and is checkable against
  dated prices; the strategic tier holds the rest and is scorable only as policies across conditions (X3:17).
- **ADR-DEC-03 — EV/CVaR headline, frozen slate, leave-one-out stability.** Minimax regret flips when a decoy is
  added (X3:59), so it is shown but never decides.
- **ADR-DEC-04 — A tail field or explicit Indeterminate.** Indeterminate fails closed for mandates (INV-AUTH-5);
  every card names its estimator path or states that none exists, and carries CVaR95 beside VaR95 (ADR-AUTH-03).
- **ADR-DEC-05 — The Operating Plan is the PlanOfRecord's body.** Real forestry already authorizes work through
  management and annual plans (IW-05), so one artifact serves Sim, Shadow and Real.
- **ADR-DEC-06 — Mandate cards carry the owner-type objective.** The owner asks for rankings by owner type (E194);
  a typed IPS makes those objectives comparable without hand-tuned rewards.
- **ADR-DEC-07 — §25's QoE checks gate recurring metrics.** The report's red flags (E237) are exactly how an agent
  would game a company score, the top item in the loss function; §25 detects them and this tier refuses to score
  them as recurring.
- **ADR-DEC-08 — Agents author plans and policies, not micro-actions.** Token cost rules out in-loop agents
  (P01:441); the PolicyArtifact is the scored unit (spine §S7 item 5).
- **ADR-DEC-09 — The quote tier runs as fixed-price checks under outlet shocks until Shadow/MVC-2 data exist.**
  Contingent recourse against offers needs offer expiry, mill slots and crew capacity that no MVC-0/1 source
  carries (Appendix E; D-12); the tier split stays, and only its executable recourse waits for GATE-WOOD-05.

### 26.8 Types and interfaces (DESIGN)
Persisted: `DecisionCard`, `OperatingPlan`, `PlanOfRecord`, `PlanLine`, `MandateCard`, `CompanyPeriod`
(FMT-DECCARD-1).
```rust
// fforest-market::value (→ fforest-value, M2). PlanOfRecord ratification and line release: §28.
pub struct DecisionCard { id: CardId, question: String, owner: Role, as_known_at: ForestTime,
    tier: CardTier, parents: Vec<Blake3> /* certificates, pricing mode, index, slate */,
    alternatives: Vec<Alternative>, headline: Headline, regret: RegretTable, flips: Vec<Flip>,
    voi: Vec<VoiEstimate>, tail: TailField, uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>,
    kill_gates: Vec<GateRef>, forecasts: Vec<ForecastRef>, colour: EvidenceColour /* weakest */,
    signoffs: Vec<Signoff>, refusals: Vec<RefusalRef>, digest: Blake3 }
pub enum CardTier { QuoteHorizon { until: ForestTime, pricing: PricingMode },
    Strategic { conditions: Vec<WorldConditionId> } }
pub enum PricingMode { FixedPrice { prices: Vec<FixedOutletPrice>, shocks: Vec<MarketEventRef> } /* M0–M1 */,
    QuoteBook(QuoteBookId) /* only after GATE-WOOD-05, D-12 */ }
pub struct Alternative { id: AltId, kind: AltKind /* DoNothing | BuyEvidence(ObsKey) | Plan | Policy */,
    recourse: PolicyRef, obligations: Vec<ObligationRef>, rights_retained: Vec<RightsBundleRef> }
pub struct Headline { choice: AltId, ev: ClaimRef, cvar: ClaimRef, loo_stable: Vec<(AltId, bool)>,
    slate: Blake3 }
pub enum TailField { Estimated { var95: ClaimRef, cvar95: ClaimRef /* a §28 tail_ceiling compares this */,
    breach_prob: ClaimRef, bounds: ClaimRef, estimator: EstimatorId }, Indeterminate { path: EstimatorPath } }
pub struct OperatingPlan { scope: PlanScope, prescriptions: Vec<StandClassRule>, programme: Vec<PlanLine>,
    triggers: Vec<Trigger>, contingencies: Vec<Contingency>, envelopes: Envelopes, cards: Vec<Blake3>,
    policy: Blake3 /* PolicyArtifact */, digest: Blake3 }
pub struct PlanOfRecord { digest: PlanDigest, version: u32, supersedes: Option<PlanDigest>, world: WorldKind,
    period: Interval<ForestTime>, body: OperatingPlan, recipients: Vec<RecipientRef>, salted_commitment: Blake3 }
// ratified by §28 HumanRoot signatures; leases and release are §28.7's
pub struct PlanLine { id: PlanLineId, action: ActionClassId, qty: QtyBand, window: Interval<ForestTime>,
    tolerances: LineTolerances, editions: Vec<RuleEditionId>, certificate: Blake3,
    reservations: Vec<ReservationId> /* empty pre-gate */ }
pub struct LineTolerances { price: Option<Tolerance>, volume: Option<Ratio>, window_days: Option<u16> }
pub struct Tolerance { stream: StreamId, vintage: Vintage, k: Ratio, kind: TolKind /* Floor | Band */ }
pub struct Envelopes { clearcut_ac_per_yr: ExactQty, spend_caps: Vec<(SpendCat, Money)>, cvar: CvarLimit,
    counterparties: Vec<Party>, irreversibility: Vec<Reversibility> /* B7 R0..R3 */ }
pub struct MandateCard { entity: EntityId, objective: MandateObjective, cvar: CvarLimit,
    certification: Vec<SchemeRef>, carbon: CarbonStance, hbu: HbuPolicy, distribution: DistributionPolicy }
pub enum MandateObjective { ReitAffoNavPerShare, TimoIrrToExit { exit: ForestTime },
    FamilyMultiGen { floor: Money }, CrownWithinAac { aac: ExactQty } }
pub struct CompanyPeriod { entity_graph: EntityGraphRef, roll_forward: ValueChangeRef /* §25 */,
    kpis: Vec<(KpiId, ClaimRef, Money /* shadow price */)>, qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>,
    after_tax: Option<Blake3> }
```
**Agent view.** `decision card build` returns `headline`, `loo_stable`, `pricing_mode`, `tail` (or Indeterminate
with its path), `voi[]` and `refusals[]`, with `next_actions` such as
`fforest decision voi --card <id> --test <obs-key> --mc-se` for each buy-evidence alternative and any stale
parent; `plan check` returns line-by-line economic conformance and names the failing tolerance. An agent may draft
cards, plans, mandates and KPIs in any world and propose a PlanOfRecord. It may not ratify, sign or release a line,
grant itself an autonomy level, request `--tier quote --pricing quote-book` before GATE-WOOD-05, or edit a frozen
slate without re-digesting it.

### 26.9 Invariants and guards
- **INV-DEC-1** Every card, policy and plan names current parent digests; a stale parent refuses.
- **INV-DEC-2** Every card has do-nothing and `buy_evidence` alternatives, or states why no evidence can arrive in
  time.
- **INV-DEC-3** Every card carries an estimated `TailField` or `Indeterminate{path}`; Indeterminate ranks above
  every ceiling (INV-AUTH-5).
- **INV-DEC-4** No field on a card or plan grants authority; authority comes only from §28 ratification and release.
- **INV-DEC-5** Plan-line tolerances name a stream, vintage and coefficient; recurring metrics exclude QoE flags.
- **INV-DEC-6** A quote-tier card's `PricingMode` is `FixedPrice` unless a GATE-WOOD-05 admission record exists for
  the cited QuoteBook (D-12).
- **G-DEC-SLATE** The slate is frozen and digested before evidence; every headline carries leave-one-out stability.
- **G-DEC-HINDSIGHT** Retrospective cards use only information at or before `as_known_at`.
- **G-QOE-1** §25's QoE checks run before any company score or recurring KPI; flagged items stay out of both.

### 26.10 Refusals
| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-192 | INV-DEC-1 | ParentDigestSuperseded | 6 | rebuild from current parents |
| FFOREST-REF-193 | INV-DEC-3 | NoTailEstimator | 3 | register an estimator; the card stays advisory |
| FFOREST-REF-194 | G-DEC-SLATE | SlateChangedUnfrozen | 6 | re-freeze and re-digest the slate |
| FFOREST-REF-195 | INV-DEC-2 | RequiredAlternativeMissing | 3 | add do-nothing, buy-evidence or the recourse policy |
| FFOREST-REF-197 | INV-DEC-5 | ToleranceUnpinned | 3 | pin stream, vintage and coefficient |
| FFOREST-REF-198 | G-QOE-1 | QoeFlagInRecurring | 3 | `fforest company kpi --entity <e> --lint` / reclassify |
| FFOREST-REF-199 | ADR-DEC-06 | NoMandateObjective | 3 | attach a mandate card |

### 26.11 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest decision card build` | `--tier quote\|strategic --pricing fixed` | M1 |
| `fforest decision inspect` | `--stability --regret` | M1 |
| `fforest decision voi` | `--card --test <obs-key> --mc-se` | M2 |
| `fforest plan draft` / `check` / `diff` | `--from-policy <digest>` / `--plan <digest>` / `--from --to` | M2 |
| `fforest company kpi` | `--entity --period --lint` | M4 |

### 26.12 Gates and kills
- **GATE-DEC-01 (M2 [month 12], run months 9–12), recourse; amends B4-RECOURSE (B4:453; ADJ X3 r4).** 144
  held-out Sim instances = 36 configurations × 4 disruption patterns (one compound closure). The unit is the
  configuration, since its 4 patterns share structure: a configuration fails if any instance misses, a miss being
  a gap > 5% of `max($1, exact − checked hold value)` or an infeasible report on a feasible case. Pass ≤ 4/36
  failing configurations and 0 false feasibility. OC (DERIVATION, App. D.6): configuration success 0.95 passes
  0.968, 0.75 passes 0.034 (0.127 at 0.80); the CP bound at 4/36 is 23.7%. Before GATE-WOOD-05 the instances use
  fixed outlet prices under outlet shocks, so a pass supports the strategic tier and the fixed-price quote tier
  only. **H-B4-E's quote-tier recourse is not tested, and cannot SURVIVE, until a re-run on instances built from an
  admitted Shadow/MVC-2 QuoteBook (D-12).** A pass is necessary for any SURVIVE claim, not sufficient.
- **GATE-DEC-02 (M2 [month 12]), card known answers.** On the X3 decoy case regret flips while the EV/CVaR
  headline holds; leave-one-out stability reported on 12 fixtures; VOI = 0 on 6 no-flip fixtures; Indeterminate on
  6 fixtures within 2·SE; 6 quote-tier requests citing an unadmitted QuoteBook refused with 162 (deterministic).
- **GATE-DEC-03 (M2 [month 12]), digest graph.** 4 artifact types × 5 mutated fields = 20 mutations; pass 20/20
  downstream refusals with 192 and identical digests on replay of the unmutated graph (deterministic).
- **GATE-DEC-04 (M4 [month 24]), QoE gating.** Alias of GATE-ACCT-02 (one run, one record; §25.7), with no pass
  rule of its own. This section supplies the FS-3 company-period fixtures §25.7 specifies for all nine classes: per
  class 20 planted and 20 clean unambiguous periods and 142 + 142 perturbed ones, 2,916 in all. On every fixture the
  run also confirms that a flagged item stays out of every recurring KPI and score (FFOREST-REF-198).
- **KILL-DEC-1.** GATE-DEC-01 fails. Fallback: slow decisions are compared only as certified plans with explicit
  hold or defer policies, envelope ranking becomes advisory, and the tier split stays.
- **BET-DEC-1.** Two-tier contingent policies beat the best certified fixed plan on stressed FS-1 worlds by more
  than the GATE-DEC-01 margin. Falsified if GATE-DEC-01 passes but the gain CI covers zero on the pre-registered
  stress conditions; the quote-tier half of the bet is unscored until GATE-WOOD-05.

### 26.13 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-DEC-1 | exposure estimator for in-plan sale acceptance (decision lead + §28; M2) | Indeterminate; ineligible |
| OPEN-DEC-2 | quote-horizon length per world, 2 yr vs offer expiry (decision lead; M2) | 2 years, fixed price |
| OPEN-DEC-3 | FS-3 entity templates and mandate objectives (decision lead + §25; M3) | pre-tax, "entity-unaware" |

The Shadow/MVC-2 tenant that would feed QuoteBooks is OPEN-WOOD-1 (D-12 residual).

### 26.14 What it does not claim
A DecisionCard is not advice and carries no authority. A PlanOfRecord is a proposal until §28 ratifies it,
and Real stays closed until OPEN-AUTH-1 closes (ADJ X5 r1). There is no claim that contingent
envelopes or quote-tier recourse beat certified plans until GATE-WOOD-05, GATE-DEC-01 and BET-DEC-1 resolve. No
company score counts a QoE-flagged item as recurring, and no after-tax claim goes beyond §25's labelled rules.

# PART IV — THE GYM, AGENCY AND THE AGENT SURFACE

