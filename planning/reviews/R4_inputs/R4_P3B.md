<!-- R4 extract 'P3B' from plan.md (sha256 fb9675ed644ce7cb); 1460 lines. The §42 bead table is not included: read planning/beads/beads.tsv. -->

## 17. Woodflow: procurement, sale forms, merchandising, logging, haul, dispatch

Reproduce fixtures and every DERIVATION in §17–§20 and §26 with `python3 -I planning/repro/p3b_r2_arith.py` and
`p3b_r3_arith.py`.

Woodflow turns a lawful harvest right into accepted, paid and conserved lots at named destinations. It covers owner
scope §5 (procurement, harvesting rights, merchandising), §6 (logging contractors, equipment, roads) and §14
(transport, distribution, inventory). Home: `fforest-market::woodflow` and `::contracts` at M0–M1, split into the
crate `fforest-woodflow` at M2 (spine §S9). Quote and dispatch admission is §17.7.

### 17.1 What it owns and decisions served
**Owns:** contract and sale-form state machines with risk assignment; outlet prices, offers and capacity
reservations; bucking and destination; logging-system and contractor capacity; roads as route capacity; haul, yards
and inventory; custody lots from stump to gate; measurement reconciliation. **Decisions served:** sale form per
tract; who cruises, appraises, prescribes, buys, hires the logger and routes logs; merchandising and destination per
stem; crew windows; road build or upgrade; haul and dispatch; hold, sell or reroute inventory before it degrades.

| Quantity | Value and basis | Anchor |
|---|---|---|
| Crew [REPORT] | 150–200k green t/yr; high-single to low-teens $/t; 10–20% downtime severe | E215; MOR_CASE:469 |
| Haul rule | max haul ≈ (mill value − stumpage, logging, handling − margin) ÷ freight $/mile | E230 |
| Cut-and-haul [S] | South $19–24/t; AR Q3-2023 cut-skid-load $13.50/t, haul $0.12/t·loaded mi | P01:35, :113 |
| Owner capture | FS-1 sells stumpage: cut, haul and bucking value is mostly the buyer's | P01:368–373 |
| Levers $/ac/yr | L5 0.4/3.1/17.6; L6 0.6/2.6/8.0 (per-bidder effect missing); L7 0/2.1/9.2 | P01:109–113 |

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

Cash per state entered (DESIGN; dated §20.8 `CashflowLine`s; other forms use their underlying column):

| State entered | Lump-sum standing | Pay-as-cut | Delivered |
|---|---|---|---|
| Executed | buyer pays price (or instalments); bond posted | bond or advance posted | none |
| Cutting | none | none | supplier pays logging and haul |
| Measuring | none | buyer pays scale × grade schedule per ticket | mill pays per accepted ticket |
| Defaulted | bond forfeits per remedy; uncut rights revert | same, plus billed tickets | rejects stay supplier's |
| Settled, Closed | escrow and bond (net of damages) released | `Disputed` resolved (§17.7) | `Disputed` resolved |

- **Transitions.** Draft → Offered → Executed → Cutting → Measuring → Settled → Closed. Cutting may suspend and
  resume; ReliefPending freezes cutting and fee accrual (§23). Default can follow execution, cutting, suspension
  or measurement, then close by settlement. Extensions require the signed cap (169). Keep escrow as a liability
  until adjudicated settlement; apply only the signed remedy. Reconcile undelivered rights to standing inventory
  and keep cut lots in custody. Terms pin price, quotas, deductions and remedies; long-term terms bind §16 and §20.
- **Roles:** institutional and small private owners differ in who cruises, appraises, prescribes, buys and routes,
  so the role map is contract data. Asymmetry and tract size enter as bidder count and type and cruise quality; no
  format premium is claimed because the per-bidder effect is missing (P01:111; OPEN-WOOD-4).
- **Cost-plus** is absent from both owner documents (MOR_CASE:467) and stays a labelled Sim-only proposal
  (OPEN-WOOD-3). On FS-1 a 10% fee on $2.425m year-1 reimbursable cost is $242,500, cutting year-1 hybrid uplift
  from $277,500 to $35,000 (DERIVATION, B4:534–536).
- **Recognition** is §25's: woodflow emits, never posts, a dated `RecognitionEvent` per entry above with its
  `SaleRoute` (lump-sum `OutrightSale` at closing [verify per filer]; pay-as-cut `RetainedInterestCut` at each
  ticket's cut; delivered `OwnerCut` per accepted ticket; R4:639–657), which §25 maps to disposal date and tax.

### 17.4 Merchandising and bucking: the stem-to-board chain (IW-14)
Products are veneer, poles, sawtimber, chip-and-saw, pulpwood and fuel (owner §5); the wedge uses pulpwood,
chip-and-saw and sawtimber (B5:178). The DAG DP's vertices are feasible cuts (trim, kerf, swept diameter, defect
boundaries) at discrete heights, so non-linear log rules (§8) score each log exactly; an arc is a qualified log to
a destination, or cut-to-waste. The recursion is `V[i] = max_{j,d}(netback(i,j,d) − λ_d·q(i,j,d) + V[j])`, netback
= price-matrix entry − incremental haul − processing penalty (E214), q the log's volume on quota d's basis. λ_d is 0
when slack, else bisected on [0, max netback per unit] (30 halvings, canonical quota order) until the DP meets the
quota; U(λ) = Σ_stems max_pattern(value − λ·q) + λ·cap bounds every feasible plan and L fills quotas greedily by
stem gain. Ties break on canonical lot keys (B4:286–289). **KAs (DESIGN, DERIVATION).** Stations 0…4 with arcs 0→1
($7), 0→2 ($18), 0→3 ($23), 1→4 ($22), 2→4 ($8), 3→4 ($0): greedy pays $23, the DP $29. Two stems, sawlog $29 on one
quota unit or pulp $23, quota 1: λ = 6, L = U = $52. Once §16's solver unlocks, LP duals on shared mill-period rows
may replace bisection. Target certified gap (U−L)/max(|L|, one minor unit) ≤1%; otherwise report
bounds or solve jointly. Dispatch uses integer min-cost arcs through landings and yards to mills, plus
capacity-limited deferral. **Wrong-destination cost** (owner §5) is chosen-routing regret and quota duals, per lot and
product, so a binding quota never reads as mis-routing. The chain runs tree list (§14) → taper → DP against each
mill's price matrix → sort and destination (E214) → mill recovery card (§18; E217, E220) → grade and price. FrankenSim
supplies geometry and quality evidence only (`fs-query`, `fs-geocon`); bucking is ours (R3:1388–1395) and log rules
stay downstream as business rules (R3:1384).

### 17.5 Logging systems, contractors and roads (owner §6)
- **Logging-system card:** feller-buncher/skidder, harvester/forwarder, cable, in-woods chipping; t per productive
  machine-hour by slope class, tree size, skid distance, layout, trafficability and restriction windows. Southern
  $ levels (DOE BT23, USFS SRS/Treesearch, BLS QCEW/OEWS wages, EIA Gulf Coast diesel) are `ModelledUncalibrated`
  with a ±25% `UuTerm::RefClass` band, checked top-down against delivered-only, product-mix-bridged 10-K Southern
  realizations minus TTPT stumpage (P5B REIT-MACRO-CHECK, M2+; B5:146; OPEN-WOOD-2). $/t = Σ_machines (own +
  fuel·diesel + crew·wage·(1 + fringe) + R&M per scheduled hour) ÷ (t/PMH × utilization); KA (DERIVATION): $60,
  5 gal at $4, 1 crew-h at $25 × 1.4, $15, 25 t/PMH at 80% → $6.50/t.
- **Contractor card:** P&L (revenue, labour, fuel, maintenance, financing, insurance, replacement, utilization,
  cash), solvency `Active | Stressed | Exited`, and commitments across ownerships, so a crew booked elsewhere is
  unavailable, not cheaper; E215 seeds scenarios only. B3 conditions cover contractor exit, equipment lead times,
  labour shortage, seasonal downtime and payment-term stress; scarcity can starve a mill with a full forest (E215).
- **Roads:** a segment is a Landbase edge (§13) with class, season, axle limit and an access or easement reference
  (§23). A build or upgrade is a staged §20 `Road` candidate priced by a `RoadCostCard` (±25%, OPEN-WOOD-6); it
  changes route capacity only at `ready_at`, the later of job completion and last approval (earlier booking refuses
  163 naming what is pending). On one ScenarioIndex, net = PV(cash with road) − PV(cash without, re-solving the
  unlocked units on the existing network) − PV(build, upkeep, §23 obligations). KA (DESIGN, DERIVATION): 420 ac,
  $441,000 stumpage, 5% real, $120,000 at t=0, ready t=1: PV with road $420,000.00; reachable anyway at t=3, net
  −$80,952.38; only at t=10, net +$29,264.26 but −$735.74 at +25% cost, so the receipt flags it band-sensitive.

### 17.6 Haul, yards and inventory (owner §14)
- **Routes:** a §13.4 `RouteClaim` ends at the node §13.4's `MarketAttach` binds in its §19.9 `haul_cell`, with §13's
  `UnitTerrain`; a node closed or not yet open on the decision date is unbookable (163; X3 §4). The economic
  radius is computed per product and season from E230 on that product's netback; a pulpwood radius never transfers to
  lumber, panels, hardwoods or market pulp. Outbound freight (truck, rail, barge, ocean) is a per-product card on the
  mill (§18) and node (§19).
- **Truck Fermi (DERIVATION, B4:307–311):** 5 trucks × 3 trips (9 h/day, 150-min cycles) × 25 t = 375 t/day, or
  15,000 t in 40 trafficable days. Loaded, empty-return, backhaul, loading delay, queue and unload are separate
  legs, so empty miles and rail service are priced, not averaged.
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
  dispatch run only after GATE-WOOD-05. Until then, and throughout M0–M1, woodflow uses **fixed-price checks** (the
  shared-row checker at `FixedOutletPrice`s) and **outlet shocks** (§19 `MarketEvent`s); an offer-shaped object
  built from synthetic inputs refuses 162 (in a real gate, P5B's 259).
- **Ledgers (M2+, after GATE-WOOD-05):** one capacity ledger per crew, truck, landing slot, gate window, quota and
  shift (INV-WOOD-2). Each commit is one §28 `Reservation` (a witnessed compare-and-swap in `fforest-effects`, one
  winner per unit of capacity); a multi-ledger commit lists every ledger in its `shared` set in canonical
  `CapacityLedgerId` order, so it never half-books or deadlocks; leases and release are §28.7's. Time buckets carry
  crew-hours, equipment, productivity by slope and distance, truck duty, cycle and axle limits, landing slots,
  bridge and wet-road rights and mill receiving windows (B4:294–298).
-  **Effects and mandates.** Work orders use §28 occurrence id and uncertain-send receipt. FS-1's 422,000 t/yr at 25
  t/load implies ≈4,162 loads/90 d (422,000/25 × 90/365).
  GATE-WOOD-03 supplies evidence only; §28.16 owns dispatch eligibility.
- **Reconciliation (IW-07):** cruise → harvester → deck → scale → mill, each hop a `HopObservation` (measurand,
  basis, 95% half-width h). With Tᵢ hop i's conversion card, gap = qᵢ₊₁ − Tᵢ(qᵢ) and bound = Tᵢ(hᵢ) + hᵢ₊₁ + h_T,
  P2 §7.4's conflict law summed linearly. Beyond it, FFOREST-REF-166 names, as the buy-evidence alternative of the
  lot's settlement card (§26), the hop candidate whose `measurements.toml` `confounds_with` covers the explanations
  with the highest §14.7 net VOI; none separating is P2's 104. Candidates: check cruise or taper audit; head
  calibration or deck sample; moisture and SG sample or load trace; scale certificate or conversion-card audit.
- **Escrow.** On pay-as-cut and delivered lots max(0, |gap| − bound) stays in custody as `Disputed`, neither revenue
  nor loss, until measured or settled (`Resolve`); lump-sum lots reconcile inventory only, and tickets and cycle times
  follow the same rule. KA (DESIGN, DERIVATION): deck 1,000 t ± 20, shrink 3% → 970 t; scale 880 t ± 5; conversion
  ± 10; bound 34.4 t; gap −90 t → 166 naming the moisture and SG sample (fixture VOI above the load trace's), 55.6 t
  ($528.20 at $9.50/t) `Disputed`; a 945 t scale (gap −25 t) reconciles.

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
- **ADR-WOOD-07 — Certify separability at M0–M2.** *Why:* Stand optima are jointly optimal only when no shared
  haul, mill or quota row binds. The §16 checker proves that at fixed prices or names the binding row, settling most
  FS-1 plans without a joint solver.
  *Rejected:* An early joint MILP exceeds the wedge budget and has no in-process certifying solver (X3).
- **ADR-WOOD-08 — Use `fnx-algorithms =0.4.1` integer network simplex.** *Why:* Dispatch and §19.3 network
  clearing are min-cost flows, which network simplex solves exactly. Integer minor-unit costs and a pinned version
  make results and tie-breaks byte-replayable.
  *Rejected:* Discrete-event simulation spends compute on queues that do not change routing. A model call per
  dispatch adds latency and cannot replay.
- **ADR-WOOD-09 — Apply §17.7 before executing quotes or reservations.** *Why:* Execution needs offer expiry, mill
  slots and crew capacity, and the MVC-0/1 recount found no public source with them. Machinery built first
  would be tested only on invented inputs.
  *Rejected:* Early execution has no admissible feed. Synthetic books are not commitments (162).

### 17.9 Types and interfaces (DESIGN)
Persisted: `SaleContract`, `FixedOutletPrice`, `OutletOffer`, `QuoteBook` (FMT-OFFER-1); `Lot`, `CustodyEvent`,
`DispatchReservation`, `ReconciliationRecord`, `RecognitionEvent` (FMT-LOT-1).
```rust
// fforest-market::{contracts, woodflow} (→ fforest-woodflow, M2). Persisted amounts are §8 ExactQty and Money;
// prices name a MeasurandId and MoneyBasis. ContractorId, ReservationId, ScaleTicketRef: fforest-core::ids.
pub enum ContractForm { LumpSumStanding, PayAsCut, Delivered, Auction(AuctionKind), Negotiated,
    LongTermSupply { term: Interval<ForestTime> }, CostPlusProposed /* Sim-only, OPEN-WOOD-3 */ }
pub struct RiskAssignment { volume: Bearer, quality: Bearer, price: Bearer, weather: Bearer, access: Bearer,
    execution: Bearer }
pub struct SaleContract { id: ContractId, form: ContractForm, right: RightsBundleRef /* §22.5 */,
    title_transfer: TransferPoint, measurement: MeasurementPoint, payor: Party, roles: RoleMap,
    risk: RiskAssignment, price: PriceFormula, commitment: Option<QtyBand>, quotas: Vec<Quota>,
    remedies: Vec<Remedy>, obligations: Vec<ObligationRef> /* §23 */, bond: Option<Money>,
    period: Interval<ForestTime>, extensions_used: u8, max_extensions: u8, world: WorldKind,
    state: ContractState, digest: Blake3 }
pub enum ContractState { Draft, Offered, Executed, Cutting, Suspended(SuspendReason),
    Measuring, Settled, Defaulted, Closed }
pub enum SuspendReason { Weather, ReliefPending, ForceMajeure }
pub enum Bearer { Owner, Buyer, Contractor, Shared(FormulaRef) }
pub struct QtyBand { lo: ExactQty, hi: ExactQty, per: MeasurandId }  // lo ≤ hi; §26 PlanLine.qty, P4 headroom
pub enum ReconStage { Cruise, Harvester, Deck, Scale, Mill }
pub struct HopObservation { stage: ReconStage, claim: ClaimRef, measurand: MeasurandId, half_width: ExactQty }
pub struct ReconciliationRecord { lot: LotId, hops: Vec<HopObservation>, conversions: Vec<CardId>,
    tickets: Vec<ScaleTicketRef>, gaps: Vec<GapReport>, disputed: ExactQty, anchor: AnchorRef }
pub enum SaleRoute { OutrightSale, RetainedInterestCut, OwnerCut }  // §17.3; §25 maps it to a disposal date
pub struct RecognitionEvent { contract: ContractId, route: SaleRoute, state: ContractState, at: ForestTime,
    qty: Option<ExactQty>, per: MeasurandId, amount: Money, lots: Vec<LotId>, evidence: EvidenceRef } // no posting
pub struct PriceFormula { per: MeasurandId, money: MoneyBasis, index: Option<StreamRef>, lag_days: u32,
    reopener: Option<TriggerRef>, surcharges: Vec<Surcharge>, deductions: Vec<QualityDeduction> }
// M0–M1 executable surface: fixed outlet prices under outlet shocks.
pub struct FixedOutletPrice { outlet: MarketNodeId, product: ProductSpec, price: Money, per: MeasurandId,
    money: MoneyBasis, feed_band: QtyBand, shocks: Vec<MarketEventRef> /* §19 */, source: ClaimRef }
// DESIGN only until GATE-WOOD-05 admits a Shadow/MVC-2 feed.
pub struct QtyPriceCurve { steps: Vec<(ExactQty, Money)> } // monotone non-increasing marginal
pub struct Slot { window: Interval<ForestTime>, max_qty: ExactQty }
pub struct DailySlots { day: Interval<ForestTime>, slots: Vec<Slot> }
pub struct CrewCapacity { window: Interval<ForestTime>, crew_hours: ExactQty, max_qty: ExactQty }
pub struct OutletOffer { id: OfferId, buyer: MarketNodeId, product: ProductSpec, per: MeasurandId,
    curve: QtyPriceCurve, slots: Vec<Slot>, valid: Interval<ForestTime>, prerequisites: Vec<Prereq>,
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
    Scale(LotId, ScaleTicketRef), Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, ExactQty),
    Dispute(LotId, ExactQty), Resolve(LotId, EvidenceRef /* measurement or signed settlement */),
    Dispose(LotId, DisposalKind, ForestTime, EvidenceRef) }
pub enum DisposalKind { SalvageSale, PermittedBurnOrLeave, Casualty /* §21.5 */ }
pub struct DecayCurve { stain_days: u16, downgrade_days: u16, unmerchantable_days: u16,
    daily_value_loss: Ratio, salvage_floor: Option<ProductSpec> }
pub struct DegradeRule { id: DegradeRuleRef, edition: RuleEditionId, product: ProductSpec, stage: InventoryStage,
    season: SeasonMask, loss: DecayCurve, basis: MeasurandId, evidence: EvidenceClass }
pub struct DegradeClock { rule: DegradeRuleRef, start: ForestTime, cause: EvidenceRef }
pub struct LoggingSystemCard { kind: SystemKind, machines: Vec<MachineRate>, cost: CostPriorRef /* ±25% */,
    domain: ValidityBox }
pub struct MachineRate { machine: MachineKind, own_per_smh: Money, fuel_gal_per_smh: ExactQty,
    crew_h_per_smh: ExactQty, rm_per_smh: Money, t_per_pmh: CurveRef /* slope, size, distance */, util: Ratio }
pub struct ContractorCard { id: ContractorId, systems: Vec<LoggingSystemCard>,
    pnl: CashModelRef, solvency: Solvency, commitments: Vec<ReservationId> }
pub struct GapReport { lot: LotId, hop: (ReconStage, ReconStage), bound: ExactQty, observed: ExactQty,
    separating: Option<MeasurementId> /* §14.7; None → 104 */, net_voi: Option<ClaimRef> }
pub struct RoadCostCard { from: RoadClass, to: RoadClass /* §13.4 */, per_km: ClaimRef, fixed: ClaimRef,
    permit_lead: DurationDist, maint_per_km_yr: ClaimRef, domain: ValidityBox }  // ±25%, OPEN-WOOD-6
pub struct RoadAppraisal { segment: EdgeId, from: RoadClass, to: RoadClass, candidate: CandidateId,
    unlocked: Vec<UnitId>, with_road: ClaimRef, without: ClaimRef, cost: ClaimRef, net: ClaimRef,
    ready_at: ForestTime, pending: Vec<ObligationRef>, index: ScenarioIndexRef }
```
**Agent view.** Agent-view fields in §17–§26 are Claims in the FMT-ENV-1 `data` object, never bare numbers
(INV-ENV-2). Woodflow's are `pricing_mode` (`fixed_price` or `quote_book:<digest>`), `routes[]` (bookable,
conditional, or unbookable with reason), `shocks_applied[]`, `unmatched_volume` and `stranded_lots[]`;
`next_actions` holds registered commands such as `fforest market stress --event mill-closure:<node> --layer 1` or
`fforest decision voi --card <id> --measurement <key>` when available. Verb milestones are §17.12's;
`woodflow quote` and `reserve` are absent before GATE-WOOD-05
(FFOREST-REF-322) and then run in Shadow only; in Real a reservation or work order is an `fforest effect prepare`
effect under §28.

### 17.10 Invariants and guards
- **INV-WOOD-1** Custody moves the same lot or emits a conserving split/merge; mass on the declared basis is
  conserved within measurement bounds.
- **INV-WOOD-2** One ledger per physical capacity; nothing is reserved twice across owners, plans or forms.
- **INV-WOOD-3** Price × quantity needs one basis (unit, moisture, log rule, thickness), else FFOREST-REF-105/107.
- **INV-WOOD-4** Merchantable volume leaves only by accepted delivery, a dated `Dispose` or a degrade rule;
  `Disputed` quantity stays in custody, neither revenue nor loss, until `Resolve`.
- **INV-WOOD-5** Lump-sum exposes no per-load owner action (B7:202); one stem feeds one pattern per draw.
- **INV-WOOD-6** Every `OutletOffer` and `DispatchReservation` traces to a QuoteBook admitted by GATE-WOOD-05 or to
  a signed contract; no executable offer exists before admission.
- **G-OFFER-1** No code path lets a `MarketObservation` or a world-spec draw fill an `OutletOffer` slot.
- **G-SEP-1** "Jointly optimal" requires a passing shared-row checker receipt at stated fixed prices.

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
| FFOREST-REF-169 | ContractTermsIncomplete | 3 | drafter: complete signed terms or cap |

### 17.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest woodflow contract compare` | `--tract <id> --forms <list> --world <id>` | M0 |
| `fforest woodflow buck` | `--matrix <id>` with `--stems <file>` or `--from-stdin`; optional `--compare` | M0 |
| `fforest woodflow check` | `--plan <digest> --prices fixed --shocks <world>` → receipt and certificate | M1 |
| `fforest woodflow reconcile` | `--lot <id>` or `--tract <id>` → gap report | M2 |
| `fforest woodflow road appraise` | `--segment <e> --upgrade-class <a>:<b> --world <w> --index <i> --rate <r>` | M2 |
| `fforest woodflow quote` | `--quote-book <digest> --window <range>` (Shadow) | M2+, post-GATE-WOOD-05 |
| `fforest woodflow reserve` | `--offer <id> --qty <q> --key <id>` (Shadow) | M2+, post-GATE-WOOD-05 |

### 17.13 Gates and kills
- **GATE-WOOD-01 (M1).** 12 stems match exhaustive maximum (includes $29 vs $23), 12 contracts match dated
  cash answers, and 12 custody chains close. Plant 12 basis errors (105), 12 invalid terms (169) and 12 custody
  residuals (165); all refuse. CP(0/36)=8.0% under iid sampling; this battery is deterministic. GATE-GROW-COST-01a
  (§14.8) owns the separate ≤2.0 µs/stem target.
- **GATE-WOOD-02 (M3 [month 18]), separability at fixed prices.** 24 exact-enumerated instances (12 jointly
  optimal, 12 with a binding shared haul or mill row). Pass 12/12 certified, 12/12 flagged, 0 false feasibility
  (deterministic). Two 70 t plans sharing a 100 t limit refuse 148 (§16). Independent 40 t and 60 t choices
  with no tighter row remain feasible.
- **GATE-WOOD-05 (no earlier than M2 [month 12]), executable-machinery admission.** Precondition for any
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
| OPEN-WOOD-1 | Shadow tenant for MVC-2 quotes, slots, crews and outcomes (lead + §33; M2) | machinery gated |
| OPEN-WOOD-2 | Southern cut-and-haul prior digested (woodflow lead; M1) | ±25% band, never "calibrated" |
| OPEN-WOOD-3 | evidence of cost-plus practice (woodflow lead; M2) | Sim-only; out of baselines |
| OPEN-WOOD-4 | per-bidder sale-format effect (woodflow lead; M3) | bidder count stressed |
| OPEN-WOOD-5 | species × damage × season decay evidence (woodflow + §21; M2) | §17.6 Sim defaults only |
| OPEN-WOOD-6 | road build, upgrade and upkeep cost by class pair (woodflow lead + §13; M2) | ±25%, uncalibrated |

### 17.15 What woodflow does not claim
No calibrated logging cost, crew availability or contractor solvency for any real party; no executable quote,
reservation or dispatch before GATE-WOOD-05; no sale-format uplift for a real tract; no claim that DP bucking is what
loggers do; no authority to dispatch, award or contract (§28); no access right beyond a §22.5 rights bundle.

## 18. Mills and conversion (sawmill, kiln worker, OSB, pulp, residues)

Mills are the local conversion assets that timberland value depends on (E199). This section covers owner scope §7
(sawmills), §8 (treating, specialty), §9 (panels, engineered wood), §10 (pulp, paper, tissue, packaging), §11
(residues, whole-tree economics), §15 (cost curves, operating leverage) and §16 (investment, curtailment, closure)
as process cards and cost-curve objects at the fidelity the gym needs. `fforest-mill` unlocks at M2 (B5:179); before
then a mill is a §18.1 T-Outlet. Kiln physics runs in `fforest-fsim-worker` (M2+) and returns only
reduced surfaces.

### 18.1 What it owns and decisions served
**Owns:** process cards and validity boxes; the capacity triple; feed demand by product and basis; fibre and
moisture balances; residue dispositions; cost curves and operating thresholds; run, curtail, idle, close and invest
options; mill KPIs. **Decisions served** (the mill owner's in FS-3; in FS-1 they reach the landowner only through
outlets): feed acceptance and gate prices; product mix and recovery targets; shifts, curtailment, mothball, restart
and closure; debottleneck, modernize, expand, build or acquire; residue contracts.

**Fidelity tiers (DESIGN).** T-Outlet reads §33.8's `AnalogMillUniverse` (FMT-MILLU-1) for capacity and events;
fixed price cards and executable offers follow §17.7. Its capacity is §33.8's receipt proxy (step 3; §19.3 copies
it), never
rescaled to product throughput. T-Card adds stages, stage triples, `economic`, costs and residues at M2, bounded by
that proxy,
never overwriting it. T-Physics admits a kiln surface after GATE-MILL-02. REPORT magnitudes are unverified (E197).

| Quantity | Value | Anchor |
|---|---|---|
| Sawmill 200 MMBF | $100m lumber + $10m residues − $98m = $12m EBITDA; 180 BF/green t → 1.111m t | E218, E239 |
| Treating 100 MMBF | $58.0m − $56.0m = $2.0m EBITDA (3.4% of sales) | E222, E223 |
| OSB 650 MMSF | 650 × 0.90 × $280 = $163.8m; 585,000 MSF × 1.3 = 760,500 green t; EBITDA $19.9m | E225, E226 |
| Pulp 600k ADMT | ($750 − $560) × 600,000 = $114m; 4.5 green t/ADMT → 2.7m green t | E227, E228 |
| Log cost | the sawmill implies ≈ $45/green t, while OSB and pulp use $40 | MOR_CASE:470 |
| FS-3 lever | 1–3% value recovery ≈ $3–9 per supplying ac/yr [REPORT] | P01:120 |

### 18.2 Verdicts on method
Choices and alternatives are in §18.8.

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
- **Balance (INV-MILL-1).** Close dry solids and water separately on the same boundary, species and lot,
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
  $47.94m, close $5.00m, so idle; run wins iff the low contribution exceeds −859/176 ≈ −$4.88m.
- **Investment kinds:** greenfield, brownfield expansion, debottleneck, modernization, acquisition; each a staged
  `CapitalCandidate` (§20) with ramp curve, permitting-time distribution [U] and construction-risk draw; minimum
  efficient scale is [U] (OPEN-MILL-4). Site attractiveness is computed on the §19 basket: fibre by product within
  radius, competing mills, residue outlets, labour, utilities, transport, permits, incentives.
- **New capacity raises the stumpage it pays.** That feedback is a Layer-2 world condition, so siting runs under
  price-taker, stress and league conditions with no calibrated elasticity (X1, X3).
- **Maintenance capex and accounting:** sustaining capex is normalized to the card's reliability and recovery path,
  rebuilds and outages are spread on a stated rule, and deferred maintenance is a QoE flag (E237). PP&E that may be
  impaired or re-lived stays in the forestry register until FA can supersede schedules; impairments are rehearsed,
  then posted above agent ceilings (R4:686–703; §25).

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
- **ADR-MILL-02 — Use four-layer cards, validity boxes and a capacity triple.** *Why:* Test work, attested factors,
  caps and the modelling route carry different evidence classes (E221), so layers show where each number came from.
  The box refuses extrapolation; the triple separates what equipment can do, normally does and profitably does.
  *Rejected:* Maximizing BF recovery ignores product value. Extrapolation drops the evidence boundary (210).
- **ADR-MILL-03 — Use margin for dispatch and full cash for asset choices.** *Why:* One more load pays if price
  covers avoidable variable cost, but keeping or building a mill must also cover fixed cost, sustaining capex and
  capital. One basis for both gets one decision wrong.
  *Rejected:* Average cost charges fixed cost to marginal loads and hides capex in dispatch (175).
- **ADR-MILL-04 — Close dry solids and water and assign each residue once.** *Why:* Wood trades wet and dry and
  kilns evaporate water, so only separate dry-solid and water balances close. One disposition per residue lot keeps
  by-product economics honest.
  *Rejected:* Board-foot yields cannot close mass (173). Two dispositions double count revenue (172).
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
Persisted FMT-MILLCARD-1 covers process, cost, option, balance and kiln cards.
```rust
// fforest-mill (M2). Pre-M2: MillOutlet in fforest-market::market (nodes from §33.8 FMT-MILLU-1).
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
pub enum StageOp { Scale, Sort, Debark, Saw, EdgeTrim, Kiln, Plane, Treat, Strand, Press, Digest, Boiler, Dry }
pub struct StageFactor { out_per_in: ClaimRef, in_basis: MeasurandId, out_basis: MeasurandId }
pub struct ResourceDraw { kind: ResourceKind /* PowerKwh|GasMmbtu|LabourHr|ChemKg */, per_unit: ClaimRef }
pub struct ResidueSpec { kind: ResidueKind /* Chip|Sawdust|Shaving|Bark|BlackLiquor */, dry_share: Ratio }
pub struct Stage { id: StageId, op: StageOp, factor: StageFactor, capacity: CapacityTriple,
    residence: Option<DurationDist>, draws: Vec<ResourceDraw>, residues: Vec<ResidueSpec> }
// Stage capacity is §19.9's CapacityTriple (fforest-market::market); a T-Card sets its `economic` rule.
pub struct FibreDemandCard { output: ClaimRef, period: Interval<ForestTime>, feed: Vec<FeedDemand> }
pub struct FibreBalance { boundary: BoundaryId, dry_solids: Ledger<ExactQty>, water: Ledger<ExactQty>,
    residues: Vec<(LotId, ResidueDisposition)> }
pub enum ResidueDisposition { ExternalRevenue(OutletRef), InternalFuel(EnergyRef),
    AvoidedPurchase(EvidenceRef), AvoidedDisposal(EvidenceRef), WasteLiability(ObligationRef) }
pub struct CostCurveCard { card: CardId, period: Interval<ForestTime>, fixed_cash: Money,
    variable: Vec<(Driver, Money)>, maintenance_capex: Money, growth_capex: Money, working_capital: WcModelRef,
    per: MeasurandId, money: MoneyBasis, internal_transfer: Option<InternalTransferValuation> /* ADR-MILL-07 */ }
pub struct InternalTransferValuation { reported_cost: ClaimRef, market: ClaimRef, opportunity: Option<ClaimRef> }
pub struct OperatingThresholds { per: MeasurandId, contribution: Money, sustaining: Money, replacement: Money }
pub struct IdleTerms { pres_yr: Money, labour_yr: Money, det_yr: Money, mothball: Money, max_mo: u16 }
pub struct RestartTerms { capex: Money, ramp_mo: u16, requal_mo: u16 }
pub struct CloseTerms { salvage: Money, land_net: Money, severance: Money, remediation: Money, exit_cost: Money }
pub struct MillOptionCard { card: CardId, run: CashPathRef, idle: IdleTerms, close: CloseTerms,
    restart: RestartTerms, process: PriceProcess }
pub enum SorptionClosure { HailwoodHorrobinEq4_5 /* P5A §32.5 */, Gab /* fs-thermochem */ }
pub struct EmpiricalKilnEnvelope { species: SpeciesId, thickness_mm: ExactQty, schedule: ScheduleId,
    tau_h: ClaimRef, energy_base: ClaimRef, energy_per_mc_pp: ClaimRef, downgrade_band: ClaimRef,
    final_temp_c: ExactQty, final_rh: Ratio, valid: ValidityBox, source: ClaimRef }
pub struct KilnSurface { domain: ValidityBox, closure: SorptionClosure, surface: SurfaceRef, gate: GateRecordRef }
```
**Agent view.** `mill card check` returns the binding stage per draw, the capacity triple, and out-of-box flags
with the nearest in-box card; `mill option compare` returns the three values with dated cash lines and the product
price at which the choice flips. Agents build and compare cards in Sim only (§18.15).

### 18.10 Invariants and guards
- **INV-MILL-1** Dry solids and water each close, |in − out − Δstock| ≤ the summed 95% half-widths (§17.7; 0 on
  exact Sim fixtures), never via a log scale or BF yield (106/109; open → 173).
- **INV-MILL-2** A card never extrapolates: outside its validity box or furnish set it refuses with P2's
  FFOREST-REF-210 (§7), naming the edge.
- **INV-MILL-3** A recovery or throughput gain is credited only up to the next binding stage's headroom on the
  same draw.
- **INV-MILL-4** `Value_idle` includes preservation, retained labour, restart and deterioration, each with an
  evidence class.
- **INV-MILL-5** nameplate ≥ practical, and practical ≥ economic once a T-Card sets it, at every evaluated mix;
  dispatch and asset decisions keep their own cost bases (FFOREST-REF-171, 175).
- **G-RESIDUE-1** Each residue lot takes exactly one disposition.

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

### 18.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest mill outlet show` | `--node --world` (T-Outlet: fixed price, feed band, shocks) | M0 |
| `fforest mill card check` | `--card <id>`; optional `--feed <lot-dist> --draw <id>` | M2 |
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
- **GATE-MILL-03 (M2).** Sawmill-to-pulp, OSB and black-liquor kraft close dry solids and water on §18.4
  boundaries. All 12 planted double dispositions refuse 172.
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
| Mean reversion | DF power 8/12/26% at half-life 10/4/2 yr on 25 yr; AR(1) on a random walk → 3.7 yr | P01:254–256 |
| Timing alpha | L2 0/1.0/5.6 $/ac/yr, ≤ 0 under a random walk | P01:117 |
| Paid series | TMS, Forest2Market, Random Lengths, RISI, NCREIF, Forisk; no free delivered-log series | E276, E277 |
| CVD, 2024 POR | West Fraser 15.31, Resolute 12.42, others 14.11% | E290–E291 |
| AD, 2024 POR | Canfor 17.00, West Fraser 4.71, Resolute 13.13, others 10.64% | E290–E291 |
| Structure | Rayonier–PotlatchDeltic closed 2026-01-30; Canadian mill closures 2025–26 | E274 |

### 19.2 Verdicts on method
Choices and alternatives are in §19.8.

### 19.3 The basket network and why it is not identified
- **Nodes.** Main reads only the promoted FMT-MILLU-1 digest of §33.8's S0 DTOs, and `fforest-market::market`
  projects them (`impl From<&AnalogMillNode> for MarketNode`, likewise events), so S0 and V never name a K type. It
  copies `haul_cell`, `opened_at` (None: open at as-of), `residue_outlets`, `capacity_class` and the receipt proxy
  unchanged, `economic: None` (§18.1); Close, Open and Curtail map to `MarketEvent`s, a curtailment ending at `end`
  or the next Resume. Nodes hold no slot or price; executable prices stay §17.7's. Logging and trucking
  constrain flows; Layer 3 alone adds strategic mill agents (E215, E238).
- **Outlet concentration:** per product and unit, HHI = 10,000 × Σsᵢ², sᵢ node i's share of capacity reachable
  within the unit's economic radius at that world's prices; M0–M1 use `practical` and print `capacity_basis:
  practical`, M2 the §18 `economic`. KA (§33.8 `mill_universe_2county`): one pulp mill 10,000; two 0.50 M t/yr
  sawlog mills 5,000, 10,000 once one closes. Reported on every FS-1 world, so a one-buyer basket shows early.
- **Clearing.** `PartialEq` (M1) scans one supply and one demand `PiecewiseCurve` (linear between strictly
  increasing exact vertices) in breakpoint order: `Cleared{q,p}` at the first crossing, `NoTrade{[D(0), S(0)]}` if
  S(0) > D(0), `CapacityBound{q_max, [S, D]}` if D > S at the last vertex, least quantity where curves overlap.
  Neither clearing identifies elasticity.
  KAT in $/t: D=40−0.2q; S=10+0.1q or 19+0.01q. Both clear at (100,20); shifting D down 4 gives
  (86.667,18.667) or (80.952,19.810), a $1.14/t difference.
- **Network clearing.** `MinCostWelfare` (M2, `fnx-algorithms =0.4.1`, §30.6) cuts curves into `qty_step` blocks
  priced at midpoints in i64 minor units (half to even), adds a zero-cost bypass so no trade is feasible, and solves
  integer min-cost flow on ask + haul − bid; a node's price is the band between its marginal accepted and first
  rejected block. KAT (DERIVATION): S=10+0.1Q; D₁=40−0.2q₁, haul $0; D₂=30−0.1q₂, haul $5/t: p=22, q₁=90, q₂=30;
  1 t blocks give 90/30, node 1's band [21.9, 22.1]; with every bid below every ask only the bypass flows.

### 19.4 Price streams and their roles
Stream roles, observation definitions, licence ceilings and tiers are §10.4's and Appendix E.4/F.2's. With TTPT alone,
forecasts target the reported mean `Σ q_i p_i / Σ q_i` over the actual reporting support, including sale-mix changes
(B4:363–365); a tract price is not a TTPT forecast (INV-MKT-1), and the product list is OPEN-MKT-1. Outcomes resolve
from hashed first-publication snapshots; a TTPT or LDAF revision is its own restated event (P5B's 270), never an
overwrite or a re-score (P2 ADR-FCST-03; P5B ADR-DATA-04). Missing prices stay missing, and inactive and unknown
mill states stay distinct (B4:367–369); no stream is an offer (G-OFFER-1). Licensed series are excluded (ADR-MKT-05);
TPO distances are OPEN-MKT-3.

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
draw. **Hedging is deferred** to M4 (ADR-MKT-06, OPEN-MKT-4): M0–M3 worlds offer only contract protection,
inventory policy and integration, and an earlier financial hedge refuses with FFOREST-REF-184.

### 19.7 Cycles, international competition and structural change (owner §17)
- **Price processes.** Set Δt in years and ε standard Normal. For log(p/p_ref) use OU pull to log(μ/p_ref),
  ρ=2^(−Δt/half-life), and innovation σ√((1−ρ²)/(2 ln(2)/half-life))ε. The level martingale multiplies p by
  exp(−σ²Δt/2+σ√Δt·ε). Regimes transition by each state's stay probability, then sample its lognormal level
  with the same mean correction; seasonal uses that corrected multiplier around quarter levels averaging base.
  Clip no price draws. ASSUMED impact η ∈ {0, 0.1, 0.25, 0.5, 1}; apply p=max(0,p₀(1−η·Δshare)),
  where Δshare is extra flow over the registered baseline divided by reference basket volume (C018).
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
  looks profitable by assumption (§20.3 at $18/t: wait $1,739.90 against $1,497.24 under the martingale). A
  NearRandomWalk world shows how much timing gain survives without reversion.
  *Rejected:* One reversion model cannot separate assumption from skill. PPI is mismatched to stumpage (182).
- **ADR-MKT-04 — Type trade measures with status and date.** *Why:* An announced duty may never take effect, and an
  implemented one changes cash only from its effective date (E192). Sim may stress announcements; Real-anchored
  worlds apply only implemented measures.
  *Rejected:* Applying unimplemented measures in Real fabricates cash (180).
- **ADR-MKT-05 — Exclude `T4Banned` series.** *Why:* A paid series' licence forbids redistribution, and everything
  derived from it inherits the limit, including fitted parameters and replay bundles. Markets stores neither its
  values nor parameters fitted on it; §33 assigns the tier (INV-DATA-1).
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
// fforest-market::market, price processes in market::process. MarketNode/MarketEvent: From §33.8 DTOs (§19.3).
pub struct MarketNode { id: MarketNodeId, kind: NodeKind, haul_cell: CellId /* §13.4 MarketAttach binds here */,
    capacity: Option<CapacityTriple>, capacity_class: EvidenceClass, residue_outlets: Vec<ResidueOutletRef>,
    opened_at: Option<ForestTime> /* None: open at as-of, date unknown */ }
pub enum NodeKind { Mill(ProductClass /* P2 §8; §33.8 uses it too */), Yard, Export, Demand }
pub struct CapacityTriple { nameplate: ExactQty, practical: ExactQty, per: MeasurandId /* M0: receipts per yr */,
    economic: Option<EconomicCapRule> /* M2 T-Card only */ }
pub struct EconomicCapRule { curve: CardId, steps: Vec<(u8 /* shifts */, ExactQty)> } // largest contribution>0 step
pub struct ProductSpec { class: ProductClass /* P2 fforest-core */, species: Vec<SpeciesId>, grade: Option<GradeId>,
    min_sed_mm: Option<u16>, min_len_mm: Option<u32>, basis: MeasurandId }
pub struct ObservationKey { stream: StreamId, region: RegionRef, product: ProductSpec,
    measurand: MeasurandId, support: ReportingSupport, vintage: OutcomeVintageRule } // §10, §33
pub enum MarketEvent { MillClosure { node: MarketNodeId, at: ForestTime, notice_days: u32 },
    MillOpening { node: MarketNodeId, at: ForestTime, ramp: Option<RampRef> /* None until a card binds */ },
    ResidueOutletLoss { node: MarketNodeId, at: ForestTime },
    Curtailment { node: MarketNodeId, shifts: u8, span: Interval<ForestTime> } }
pub struct PiecewiseCurve { knots: Vec<(ExactQty, Money)> /* q strictly increasing */, qty_step: ExactQty }
pub enum AdjKind { Species, Grade, Dimension, Geography, Freight, Discount, Rebate, Mix, Lag }
pub enum Clearing { PartialEq /* M1 */, MinCostWelfare /* M2 */ }
pub struct HaulArc { from: NodeRef, to: MarketNodeId, cost: Money, per: MeasurandId, cap: Option<ExactQty> }
pub enum ResponseModel {
    CurveClearing { supply: Vec<(NodeRef, PiecewiseCurve)>, demand: Vec<(MarketNodeId, PiecewiseCurve)>,
        haul: Vec<HaulArc> /* PartialEq: one curve each, no arcs */, clearing: Clearing },
    OwnImpact { eta: ImpactElasticityFamily, baseline_flow: ExactQty, basket_volume: ExactQty } }  // §19.7
pub struct ResponseFamily { id: WorldConditionId, product: ProductSpec, model: ResponseModel,
    calibration: NotCalibrated }
pub struct NotCalibrated;  // no constructor takes a calibration claim (INV-MKT-2)
pub struct WorldConditionId(Blake3);  // digest of the canonical §27.4 WorldCondition
pub enum ClearResult { Cleared { q: ExactQty, p: Money }, NoTrade { band: (Money, Money) },
    CapacityBound { q_max: ExactQty, band: (Money, Money) },
    Network { flows: Vec<(NodeRef, MarketNodeId, ExactQty)>, bands: Vec<(MarketNodeId, Money, Money)> } }
pub struct ReportingSupport { period: ReportingPeriod, weighting: Weighting, min_reports: Option<u16> }
pub enum ReportingPeriod { Month, Quarter, Release }
pub enum Weighting { Unweighted, VolumeWeighted, ReportCountWeighted }
pub struct MarketObservation { stream: StreamId, region: RegionRef, product: ProductSpec,
    per: MeasurandId, money: MoneyBasis, support: ReportingSupport /* carries Weighting */, vintage: Vintage,
    snapshot: Blake3 /* first publication; a revision is a new observation */, access: LicenceTier,
    purpose: Purpose, value: ClaimRef }   // no conversion into OutletOffer (G-OFFER-1)
pub struct BasisBridge { from: StreamId, to: ExposureRef, adjustments: Vec<(AdjKind, ClaimRef)> }
pub struct DemandDriverCard { segment: Segment, denominator: Denominator, path: ScenarioPathRef,
    substitution: Vec<SubstitutionCurve> }
pub struct TradeMeasure { instrument: Instrument, scope: HtsScope, origin: Origin, rate: Ratio,
    effective: Option<ForestTime>, status: MeasureStatus /* Announced | Implemented */, source: EvidenceRef }
pub enum PriceProcess {
    MeanReverting { level: Money, half_life: Duration, sigma: Ratio, step: Duration },
    NearRandomWalk { sigma: Ratio, step: Duration }, // exact price-level martingale control
    RegimeShift { levels: [Money; 2], p_stay: [Ratio; 2], sigma: Ratio, step: Duration },
    Seasonal { base: Money, quarterly_mult: [Ratio; 4], sigma: Ratio } }
pub struct ImpactElasticityFamily { members: Vec<Ratio> } // §19.7 stress grid, uncalibrated
// Forecasts are §10 `ForecastRecord`s whose estimand is a market `ObservationKey`.
```
**Agent view.** `market basket show` returns nodes, the concentration KPI, active conditions and the layer that
priced each number; `forecast register` (§10) on a TTPT observation key returns a registry receipt and release
date; Layer-2 numbers carry `world_condition_id` and `calibration: none`. Agents may register forecasts, stress
events and compare policies across conditions, within INV-MKT-2, G-OFFER-1 and ADR-MKT-05.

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

### 19.12 Verbs
| Verb | Key flags | When |
|---|---|---|
| `fforest market basket show` | `--world [--kpi concentration]` | M0 |
| `fforest market observe` | `--stream ttpt\|ldaf\|wadnr\|bcts` | M0 |
| `fforest forecast register` (§10) | `--question ttpt:<product>:<release> --rule strict` | M0 |
| `fforest market stress` | `--event mill-closure:<node>\|residue-loss:<node> --layer 1\|2` | M1 |
| `fforest market trade show` | `--product --origin --as-of` | M1 |

### 19.13 Gates and kills
- **GATE-MKT-01 (M4, month 24).** TTPT monitor on pinned first releases: ≥ 10 releases and ≥ 90% of roster slots
  resolved (DESIGN). Publish carry-forward error and §10 monitor inputs; use §10 for inference and power.
- **GATE-MKT-02 (M4, month 24).** Recheck §10.9 GATE-FCST-03 admission using its registered blocks and power.
  The market gate reports status and adds no second statistical test.
- **GATE-MKT-03 (M1).** For pre-registered openings/closures, compare the last complete pre-event and first complete
  post-event TTPT periods in the same vintage protocol, region and product. Score the sign of Δp; ≤1% relative
  move or unknown sign is Indeterminate (DESIGN); keep all slots. Exclusion is §10.3 ADR-FCST-06's test: per
  family a one-sided bet at m = ½ on sign mismatches (Indeterminate: factor 1), excluded at e ≥ K/0.05 over the K
  families tested (K = 5: 100, ≥ 13 informative mismatches).
  A single mismatch is diagnostic. The gate fails only when that rule excludes every family.
  With k independent fair signs a blind rule matches all with probability 2^(−k), or 3.125% at k=5.
  Zero informative slots means NotRun; insufficient evidence stays Pending.
- **KILL-MKT-1 (M1).** If §10 excludes every registered family, use exogenous shocks and stress bounds.
  Missing or inconclusive sign data leaves the family intact.

### 19.14 OPEN
| ID | Question (owner, deadline) | Fail-closed default |
|---|---|---|
| OPEN-MKT-1 | TTPT products/counts (market + §33; M0) | §33.9 defaults, unweighted |
| OPEN-MKT-2 | Section 232 layer and CVD amendment, E268 (market lead; M1) | `Announced` [U]; not in Real |
| OPEN-MKT-3 | TPO procurement distances; mill-level confidential, E278 (lead + §33; M2) | falsifier "not run" |
| OPEN-MKT-4 | hedging instrument specifications and liquidity (market lead; M4) | no financial hedges |

### 19.15 What markets do not claim
No calibrated Southern stumpage forecast within 24 months (PM-6); no elasticity, market power or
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
| FS-1 PV ($m) | PAC 56.098 + 16.950 = 73.048; hybrid 60.385 + 16.950 = 77.335 | Appendix D.1; B4 |
| Break-even | $730.48 and $773.35/ac (total PV ÷ 100k ac); at $200m ask, NPV −$126.952m and −$122.665m | B4:532–534 |
| Report stumpage | $21.50 vs $18.37/t on the same mix, 17.0% higher (3.13/18.37) | P01:98–99 |
| Bare-land LEV | −$182 to +$580/ac at 2026 prices, 4–6% real | P01:100–102 |
| Levers $/ac/yr | L1 rotation 0.7/1.2/5.6; L12 capital 0/2.5/15 (can be < 0); L9 HBU 0.02/0.2/1.5 | P01:112–118 |
| Baselines | baseline choice changes measured uplift 2–4×; the report gives no LEV | P01:348; MOR_CASE:466 |

### 20.2 Verdicts on method
Choices and alternatives are in §20.7.

### 20.3 Value views, continuation and the terminal mark
- **LEV and timing.** Count dated cash and bare-land LEV once (Appendix D.1). DESIGN for finite age/price grids:
  backward solve `V(a,p)=max(R(a,p)+bare, −carry+β Σ P(p'|p)V(a+1,p'))`, forcing cut at the registered terminal
  age. **Grid (DESIGN, `GridSpec`):** 64 log-price bins over μ ± 4σ of the stationary law (martingale: p₀·e^(±4σ√H)),
  plus a tail bin each side cut at quantile 10⁻⁶; integrate §19.9 transition mass exactly per bin. **Bound:** solve
  at every bin's lower (V_lo) and upper (V_hi) edge, tails at cut point and conditional mean with their mass
  printed; each §19.7 process is stochastically monotone in p within a regime and season, so V_lo ≤ V ≤ V_hi. A
  choice agreeing in both solves is certified, else `unresolved`. Export cut/hold intervals where they exist and
  compare with the best fixed-age policy on identical support. Gain is HYPOTHESIS; measure in §27
  against KA-12, with no assumed uplift. One-step KAT: 100→104 t/ac, β=1/1.05, carry $35/ac, bare −$263.15/ac,
  E[p'|p]=$21.50+0.30·(p−$21.50) per t on {$18,$25}/t (P($25|$18)=0.35, P($25|$25)=0.65).
  At $18/t, cut=$1,536.85/ac vs wait=$1,739.90/ac; exact martingale
  wait=$1,497.24/ac. At $25/t, cut=$2,236.85/ac vs wait=$1,947.90/ac. Linear break at $20.89/t.
- **Terminal rule.** `ContinuationSpec` names the rule and horizon. §27.9 owns the harness mark.
- **Identity replay (INV-VAL-3).** Normal FS-1 pay-as-cut opening age-state value equals 30-year DCF plus
  continuation in exact rationals. Use matched real/nominal bases (INV-VAL-2; Appendix D.1).
- **Deterministic flips.** Use the §15.1 fixtures and Appendix D.1.
- **Comps** record date, exposure, tenure, age and product mix, post-cut inventory, access, easements, bundled
  assets, working capital and terms (B4:381–386); matched means same region and §22.5 rights bundle within 3
  years. Adjusted $/ac = comp $/ac − Σ_k (comp_k − subject_k) × unit value_k over evidenced attributes (merchantable
  inventory at the §19 price, bundled assets, working capital, financing); mark = median adjusted $/ac of ≥ 5
  matched comps, else income corridor only (KILL-VAL-1). NCREIF is paid;
  public substitutes are SEC deal disclosures, state trust sales, Forest Legacy appraisals and recorded sales (E277).
- **Manufacturing:** normalized earnings from the §18 cost curve, replacement economics from its replacement-return
  threshold, ROIC with sustaining capex at its normalized level (owner §21). Every receipt carries a tornado over
  discount rate, growth family, harvest schedule, prices and capex on one ScenarioIndex.

### 20.4 Capital alternatives and the CapitalProgram
- **Alternatives (B4:387–393):** acquire, retain, sell, reserve or delay; HBU; roads and contracts; compatible
  carbon; mill capex; intensification; easements; buybacks and dividends at FS-3. Each is a `CapitalCandidate` whose
  stage gates reveal information and offer recourse (R2:869–893). Its parcels and income class pass §22.6's
  `CompatibilityRow` matrix before it joins a program; a conflict refuses with P3C's FFOREST-REF-124 (ADR-CARB-06).
- **CapitalProgram.** On §21 joint scenarios, maximize Σw_s U(x,s) over feasible binary bundles x, U the §26.6
  mandate objective. A `FinancingBase` fixes opening cash, debt tranches, base EBITDA path, shares, money basis and
  the ScenarioIndex `RatePathId`; `DebtDraw`, `Refinance` and `EquityIssue` are candidates, so leverage competes for
  the budget. KPIs enter only as `KpiConstraint`s, never as prices in U.
- **Constraints.** Budget per period; `liquidity_floor`, the owner's hard cash floor in every period of every
  registered required path; each `Covenant`, the lender's test on its `CovenantTest` dates (no tranche: 191); §22.6
  rights compatibility (124).
- **Tail.** L_s(x) = Ū₀ − U(x,s), Ū₀ = Σw_s U(0,s) the do-nothing mean (as §26.4); require
  `min_ζ (ζ+Σw_s max(0,L_s−ζ)/(1−α))≤limit`, unrestricted ζ, Σw_s=1. The constant reference makes it total-program
  CVaR, so a hedge that removes tail is credited.
- **Search.** Branch in canonical candidate-ID order. A node's bound is U of its included set + Σ max(0, `value_ub`)
  over undecided candidates + Σ max(0, `max_gain`) over `Interaction`s touching one; prune below the incumbent, or
  when the budget shortfall exceeds the undecided Σ `funds_ub`. Floor, covenants and CVaR are tested on complete
  bundles only, since a later hedge or financing can restore them. A bundle above its parent's bound voids the
  certificate (bounds only, as for unresolved gaps). Re-simulate the final bundle jointly; a ratio with undefined
  denominator is unavailable.
- **Infeasible.** If no complete bundle meets floor, covenants and CVaR, `ProgramResult.status` is `Infeasible` and
  the card is `Blocked` (§26.4), naming for do-nothing and the least-breach bundle each breached constraint, first
  breach date and breach share; a do-nothing breach is reported even when another bundle is feasible.
- **Shadow prices.** Re-solve with the budget or a `KpiConstraint` relaxed by its step; report ΔU/Δbound as
  `DiscreteIncremental{step}`. KA (DESIGN, DERIVATION): a ($4m, U 5.0), b ($3m, 3.9), c ($2m, 2.4); $5m picks {b,c}
  at 6.3, $6m {a,c} at 7.4, so 1.1 per $; the LP dual 1.25 shows only so labelled. The result is a strategic card:
  do-nothing, the best bundle per registered condition and the pooled best, with binding constraints.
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
  $2,745,000 / $4,117,500 / $1,830,000 / $457,500. §25 and the FA bridge post the allocation and opening depletion
  rate at M4 (OPEN-VAL-2).
- **Deal limits.** Bid ceiling = r̃ × V_asset − deal costs, V_asset the ScenarioIndex mean after-tax value of the
  acquired streams, r̃ = min(1, median realized ÷ underwritten value in the matched reference class; under 5 deals
  187), then lowered until the CapitalProgram with the deal stays feasible. KA (DESIGN, DERIVATION): r̃ 0.92,
  V_asset $10.0m, costs $0.15m → $9.05m. Ask floor = lowest price whose after-tax net proceeds equal after-tax hold
  value (§25), by bisection.
- **Dispositions** are event sequences (bid, award, removal, acceptance, cash, closeout; B4:417–419) with retained
  rights, cutting periods and obligations transferred explicitly, and a §17.3 `SaleRoute` that dates the disposal.
- **HBU and partial rights.** Fee conversion zeroes extinguished timber continuation (185). Include title,
  approval, §23 obligations and rollback-tax applicability/cash from §25; missing applicable costs give 191.
  Compatible partial sales keep the rights allowed by §22.6 and zero only the extinguished cash streams. Treat
  sale proceeds as finite monetization (§25) and route any dealer-sale classification through §25. Conversion and
  sale dates use the §20.3 kernel on the $/ac land bid (`ConvertHbu`, `SellFee`), with the `NearRandomWalk` control.

### 20.6 Return claims under scrutiny (owner §21)
Every IRR splits into operating yield and appreciation: the report's 3.8% is appreciation-driven, with a year-1
cash yield of 1.33% (P01:145–150). Appraisal-index returns, transaction evidence and listed-stock performance stay
in separate lanes, compared only after leverage, fees and liquidity are on one basis. Inflation hedging and
diversification are HYPOTHESES, tested on stated series with their support and window, never asserted. REITs, TIMO
funds, family owners and integrated firms differ in taxes, fees, leverage, distribution rules and horizon; those
enter through the mandate card (§26.6) and §25's entity rules, never as a value adjustment.

### 20.7 Decisions
- **ADR-VAL-01 — Count each right and terminal cash stream once.** *Why:* The common valuation error counts a
  right twice, as continuation after an HBU sale or a terminal value on cash already in the horizon. Exact replay
  of value = DCF + continuation turns that error into a refusal.
  *Rejected:* Overlapping extinguished rights double count (185). Float marks cannot replay exactly (186).
- **ADR-VAL-02 — Declare carry in every known answer.** *Why:* A recurring cost c at rate r subtracts c/r from LEV:
  $35/ac/yr at 5% subtracts $700/ac and turns KA-1a's +$333.53 into −$366.47 (Appendix D.1). Carry can decide the
  sign, so every answer states `Included(rate)` or `Excluded`.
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
- **ADR-VAL-07 — Split operating yield, appreciation and mark source.** *Why:* An appraisal gain raises reported
  return but pays no distribution, and timberland IRRs are often mostly appreciation (§20.6). The split shows how
  much is cash, which payout mandates need.
  *Rejected:* Blended returns hide which gains came from cash and which from a mark.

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
// Confirmation follows the §27.9 handoff contract.
pub struct ReservationSchedule { asset: AssetRef, process: PriceProcess, action: TimingAction,
    bands: Vec<(StateKey, Vec<PriceBand>)> /* act inside a band */, fixed_value: ClaimRef, timing_delta: ClaimRef,
    grid: GridSpec, unresolved: Vec<(StateKey, PriceBand)> }
pub enum TimingAction { Cut, SellFee, ConvertHbu }
pub enum StateKey { Age(u16), Date(ForestTime) }
pub struct GridSpec { bins: u16 /* 64 */, span_sd: Ratio /* 4 */, tail_q: Ratio /* 1e-6 */ }
pub struct PriceBand { low: Money, high: Money, per: MeasurandId }
pub struct TaxCashRef { entity: EntityGraphRef, rules: Vec<RuleEditionId>, cash: Blake3 } // §25 result
pub struct ValueOpinion { asset: AssetRef, as_known_at: ForestTime, income: CorridorRef, comps: Option<CompSet>,
    cost: Option<CorridorRef>, continuation: ContinuationSpec, reservation: Option<ReservationSchedule>,
    after_tax: Option<TaxCashRef>, identity: IdentityReceipt, tornado: TornadoRef,
    returns: ReturnDecomposition, deal: Option<DealLimits>, label: ValueLabel }
pub struct DealLimits { bid_ceiling: Option<ClaimRef>, ask_floor: Option<ClaimRef>, shading: ClaimRef /* r̃ */,
    reference_class: RefClassRef }
pub struct PriceAllocation { deal: CandidateId, price: Money, capitalized: Money,
    parts: Vec<(AllocClass, ClaimRef /* fair value */, Money)> }  // Σ parts = price + capitalized, exactly
pub enum AllocClass { Land, Merchantable, PreMerchantable, Roads, Other(String) }
pub enum ValueLabel { Full, PartialValue(Reason) }
pub struct ReturnDecomposition { operating_yield: Ratio, appreciation: Ratio, source: MarkSource }
pub enum MarkSource { Transaction(EvidenceRef), Appraisal(EvidenceRef), Model(ClaimRef) }
pub struct Comp { evidence: EvidenceRef, date: ForestTime, region: RegionRef, rights: RightsBundleRef,
    per_ac: Money, adjustments: Vec<(CompAttr, ClaimRef)>, adjusted: Money }
pub enum CompAttr { MerchInventory, BundledAssets, WorkingCapital, Financing, Access, Easements }
pub struct CompSet { subject: AssetRef, matched: Vec<Comp>, unmatched: Vec<Comp> /* never a mark, 188 */,
    mark: Option<ClaimRef> }
pub struct CapitalCandidate { id: CandidateId, kind: CandidateKind, stages: Vec<StageGate>,
    entity: EntityId, parcels: Vec<ParcelId>, income_class: IncomeClass /* §22.6 */, cashflows: Vec<CashflowLine>,
    rights_retained: Vec<RightsBundleRef>, obligations: Vec<ObligationRef>, kpis: Vec<KpiEffect>,
    reference_class: RefClassRef, after_tax: Option<TaxCashRef>,
    value_ub: Money /* bound on its marginal U */, funds_ub: Money /* cash it can raise; 0 unless financing */ }
pub enum CandidateKind { Acquire, Retain, Sell, Delay, HbuConvert, Road, Carbon, MillCapex, Intensify,
    Easement, Buyback, Dividend, DebtDraw, Refinance, EquityIssue }
pub enum StageSignal { Market(ObservationKey), Measurement(MeasurementId) } // §14.7 measurement registry
pub struct StageGate { cost: Money, reveals: Vec<StageSignal>, recourse: Vec<PolicyRef>,
    approvals: Vec<Role> }
pub enum Covenant { DebtToEbitdaMax(Ratio), InterestCoverageMin(Ratio), MinCash(Money) }  // lender's tests
pub struct CovenantTest { covenant: Covenant, tranche: TrancheId, dates: Vec<ForestTime> }
pub struct CvarLimit { alpha: Ratio, max_loss: Money }  // loss against the do-nothing mean (§20.4)
pub struct DebtTranche { id: TrancheId, balance: Money, rate: RateClaim, amortization: Vec<(ForestTime, Money)>,
    maturity: ForestTime }
pub struct FinancingBase { opening_cash: Money, debt: Vec<DebtTranche>, base_ebitda: ScenarioPathRef,
    shares: ExactQty, basis: MoneyBasis, rates: RatePathId }
pub struct RatePathId(Blake3);  // P4 ScenarioIndex.rates: financing and §27.9 discounting draw jointly
pub struct KpiConstraint { kpi: KpiId /* §26.8 */, bound: Bound /* Min(x) | Max(x) */, step: ExactQty }
pub struct Interaction { a: CandidateId, b: CandidateId, max_gain: Money }  // declared pairwise upper bound
pub enum ConstraintRef { Budget(u16), LiquidityFloor, Covenant(u16), Cvar, Kpi(KpiId) }
pub struct CapitalProgram { entity_graph: EntityGraphRef, financing: FinancingBase, candidates: Vec<CandidateId>,
    budget: Vec<(Interval<ForestTime>, Money)>, liquidity_floor: Money, covenants: Vec<CovenantTest>,
    cvar: CvarLimit, kpi_constraints: Vec<KpiConstraint>, interactions: Vec<Interaction>,
    objective: MandateObjectiveRef /* §26 */, index: ScenarioIndexRef, stability: Stability }
pub enum ProgramStatus { Certified, BoundsOnly, Infeasible }
pub struct ProgramResult { status: ProgramStatus, chosen: Vec<CandidateId>, value: ClaimRef,
    binding: Vec<ConstraintRef>, shadow: Vec<(ConstraintRef, ClaimRef)>,
    breaches: Vec<(Vec<CandidateId> /* [] = do-nothing */, ConstraintRef, ForestTime, Ratio)>, card: CardId }
pub struct Stability { resamples: u32 /* 1,000 whole ScenarioIndex worlds */, key: PhiloxKey, threshold: Ratio }
```
**Agent view.** `value compare` returns corridors per alternative, the return decomposition, the tornado, flip
thresholds, `PartialValue` whenever continuation is unknown, and `next_actions` such as
`fforest value lev --carry excluded` and `fforest decision card build`. Every value prints "model value under
stated assumptions; not an appraisal" (OPEN-ENV-1); §20.14 bounds what an agent may tell a real party.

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
| `fforest value lev` | `--regime --rate --carry included\|excluded --basis real` | M0 |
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
No appraisal, fair value, tax position or investment advice for any real party (MOR_CASE:41); no claim that
timberland hedges inflation or diversifies a portfolio; no calibrated HBU premium or carbon proceeds; no NAV point
from unmatched comps.

## 26. DecisionCards, the PlanOfRecord and the company tier

§26 owns the economic objects and digest graph. §28 owns ratification and release. `fforest-market::value`
hosts the cards until `fforest-value` at M2 (spine §S9).

### 26.1 What it owns and decisions served
**Owns:** DecisionCards (alternatives, loss, flips, VOI, tail field); the two-tier split; the `PlanOfRecord` (lines,
tolerances, triggers, contingencies, envelopes); mandate cards serving as the investment policy statement (IPS);
company KPIs with shadow prices; QoE gates; the interface to §25's after-tax scoring. **Decisions served:** every slow
decision (rotation, sale programme and format, regime, roads, acquisitions, dispositions, HBU, carbon, mill capex)
and the annual plan agents author and humans ratify. Harvest timing is never mandate-eligible (B7:31, :293).

| Quantity | Value | Anchor |
|---|---|---|
| EV rule | reserve beats all_weather iff p(disruption) < 15/22 | X3 App. A P2 |
| Option sign | costs (24,20,20): +$1.384m; with a 125k cap: +$3.732m; (24,22,22): −$0.154m | X3:72–74 |
| LLM in loop | 5.4×10⁹–5.4×10¹⁰ tokens per evaluation, so PolicyArtifacts are scored instead | P01:441 |

### 26.2 Verdicts on method
Choices and alternatives are in §26.7.

### 26.3 The digest graph
Parent-only edges make the graph acyclic. A changed parent stales every descendant (INV-DEC-1; 192, exit 6).
- **PolicyArtifact (§27):** the root. It runs on the frozen interpreter with an open-loop arm (ADR-GYM-03).
- **PlanCertificate (§16.4):** its `policy` field holds the PolicyArtifact digest; its `quotes` and `reservations`
  stay empty until GATE-WOOD-05.
- **DecisionCard:** certificate digests, pricing-mode or QuoteBook digests, the ScenarioIndex digest, the slate
  digest.
- **PlanOfRecord:** the PolicyArtifact digest, card and certificate digests per line, tolerance streams and the
  plan it supersedes.

Receipts confer no release authority (INV-GYM-12; INV-P3).

### 26.4 DecisionCard and the two tiers
- **Card.** Compare paired condition outcomes on the frozen slate; loss L_s(a) = V̄₀ − V(a,s), V̄₀ the do-nothing
  weighted mean (§20.4). **Headline:** the highest EV among alternatives with CVaR ≤ the IPS limit at its α (§26.6);
  ties go to the dominating alternative, then lower CVaR, then canonical `AltId`; if none qualifies, `Blocked`
  names the least-tail alternative. **Dominance** on joint draws, b over a: `PathwiseDominated` if b ≥ a on every
  draw, strictly on one; `FsdDominated` if b's weighted quantile function is ≥ a's; `SsdDominated` if b's partial
  sums of sorted outcomes are ≥ a's at every cumulative weight; `ConditionFragile` (DESIGN) if a loses to
  do-nothing in at least half of eligible conditions. The headline is never strictly dominated. KA (DESIGN,
  DERIVATION; four equal draws, α = 0.5): do-nothing [5,5,5,5]; A [2,10,5,6] EV 5.75, CVaR 1.5; B [9,5,6,0] 5.0,
  2.5; C [3,6,6,6] 5.25, 0.5. A FSD- but not pathwise-dominates B; C SSD- but not FSD-dominates B; limit 1.0 picks
  C, 2.0 picks A, B never. Discrete choices show repriced incremental headroom or a labelled LP relaxation dual.
  Alternatives name obligations, kept rights and recourse (INV-DEC-2).
  Render per-option blockers and advisory §28 release paths. In the 4,096-byte summary, put blockers and
  required release path first; overflow returns their counts and an authorized detail reference.
  A 4% chance of $1m loss gives VaR95=$0 and CVaR95=$800k. An unknown tail remains Indeterminate (INV-DEC-3).
- **Quote-horizon tier** (OPEN-DEC-2) follows §17.7 admission; strategic choices compare bounded policies.
- **Strategic tier.** Alternatives are PolicyArtifacts scored across the registered conditions
  including PriceProcess, MarketStructure and Adoption (B3:353); the headline follows the card rule on joint draws,
  regret shown alongside. The slate rule is G-DEC-SLATE (§26.9).
- **VOI.** `fforest decision voi` passes the frozen card slate, measurement/likelihood key and dated acquisition
  and delay costs to §14.7's `VoiEstimate` engine. Draws, stopping and uncertainty live there. Only structural
  invariance yields zero unpriced information value; finite samples alone cannot prove invariance.
  Retrospective cards use §8 as-of visibility and their committed input anchor (108 on lookahead).

| Action class | Estimator | Status |
|---|---|---|
| Dispatch | none yet | Indeterminate; no mandate before GATE-WOOD-03, then only per §28.16 |
| Sale acceptance within a ratified line | tolerance-bounded line exposure | DESIGN, M2 (OPEN-DEC-1) |
| Harvest timing, land sale, easement | none: never mandate-eligible (B7:31) | — |

### 26.5 The PlanOfRecord body: the Operating Plan
The `OperatingPlan` IR (IW-05) is the PlanOfRecord's body. The `PlanOfRecord` (B7; fields §26.8) wraps it; §28
ratifies it
and owns line release, leases, earned-autonomy levels and the ratifier gate.
- **Scope and prescriptions:** entity, tracts, period and next scheduled epoch; prescriptions per stand class
  (forest type × site class × age class × condition) with per-stand overrides (§15).
- **Sale programme (§17):** units, operability windows, sale format, merchandising and destination specs; each
  line is a `PlanLine` with `LineTolerances` (price: reserve ≥ index × k on a pinned stream and vintage; volume
  ± x%; window ± w days) and the rule editions it relies on.
- **Triggers.** Compile supported policy predicates to `PlanTrigger` with pinned claim, vintage and typed
  threshold, bounded action and target line. Uncompiled or unpinned branches refuse 197. Heat, outage or salvage
  triggers prepare a new candidate check under §28; a threshold match never authorizes a release.
- **Envelopes:** clear-cut acres per year, spend caps, CVaR limit, counterparties and irreversibility classes, with
  IW-05 classes mapped to B7 as I ↔ `R3Permanent`, II ↔ `R2Rotation`, III ↔ `R0Free`/`R1Bounded`.
- **Economic conformance.** Pin tolerances (INV-DEC-5; 197) and use §16 row proof and §17.7 pricing admission.
  Run §28 release validation separately; a stale notice invalidates the affected line.

### 26.6 The company tier
- **Mandate objective (DESIGN; missing → 199).** U(x,s) per scenario before weighting, at the pinned rate (d_t)
  and horizon T. `ReitDistNavPerShare`: Σ_t d_t·DistCash_t/Shares_t + d_T·NAV_T/Shares_T, DistCash §25
  ADR-ACCT-08's distributable cash, payout ≥ `payout_min`, leverage ≤ `max_leverage`, issues per `DilutionRule`;
  FFO and AFFO are `KpiDef`s on the pinned `rules_version` [verify per filer], never in U. `TimoNpvAtHurdle`:
  net-of-fee equity cash and exit proceeds at the hurdle, IRR reported only when cash changes sign once.
  `FamilyMultiGen`: after-tax (§25) cash NPV to `horizon_end`, after-tax cash ≥ `floor` every period.
  `CrownWithinAac`: cash NPV, harvest ≤ the dated legal AAC, every free-growing obligation met. Unset terms stay
  OPEN-DEC-3 (199).
- **Company book.** §25 owns entity eliminations (511), metric bases and the nine QoE thresholds and controls.
- **Company score (DESIGN).** Economic return per share = (distributions + ΔNAV − contributions) ÷ opening NAV,
  ΔNAV from §25.4 `ValueChange` on the §27.9 mark. Selling at the mark scores zero; cutting below the reservation
  price scores the loss (DERIVATION: −$203.05/ac at $18/t under the §20.3 KAT's reversion, 0 under its martingale).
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
pub struct DecisionCard { id: CardId, question: String, owner: Role, as_known_at: ForestTime,
    tier: CardTier, parents: Vec<Blake3>, alternatives: Vec<Alternative>, headline: Headline,
    condition_matrix: Vec<(WorldConditionId, AltId, ClaimRef)>, dominance_flags: Vec<(AltId, DominanceFlag)>,
    capital_shadow_price: Option<ClaimRef>, regret: RegretTable, flips: Vec<Flip>, voi: Vec<VoiEstimate> /* §14.7 */,
    tail: TailField, uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>, kill_gates: Vec<GateRef>,
    forecasts: Vec<ForecastRef>, blocking_obligations: Vec<(AltId, ObligationRef)>,
    required_release_path: Vec<(AltId, ReleasePath)>, one_screen_summary: String, colour: Color,
    signoffs: Vec<Signoff>,
    refusals: Vec<RefusalRef>, digest: Blake3 }
pub enum ReleasePath { Harness, RatifiedPlanLine, Mandate, Token, Dual, Blocked } // advisory, §28
pub enum DominanceFlag { PathwiseDominated { by: AltId }, FsdDominated { by: AltId }, SsdDominated { by: AltId },
    ConditionFragile { loss_share: Ratio } }
pub struct RegretTable { rows: Vec<(AltId, ClaimRef)> }
pub struct Flip { variable: String, threshold: ClaimRef, from_alt: AltId, to_alt: AltId }
pub struct EstimatorPath { required_gate: GateId, missing_inputs: Vec<String> }
pub enum CardTier { QuoteHorizon { until: ForestTime, pricing: PricingMode },
    Strategic { conditions: Vec<WorldConditionId> } }
pub enum PricingMode { FixedPrice { prices: Vec<FixedOutletPrice>, shocks: Vec<MarketEventRef> } /* M0–M1 */,
    QuoteBook(QuoteBookId) /* only after GATE-WOOD-05 */ }
pub struct Alternative { id: AltId, kind: AltKind,
    recourse: PolicyRef, obligations: Vec<ObligationRef>, rights_retained: Vec<RightsBundleRef> }
pub enum AltKind { DoNothing, BuyEvidence(MeasurementId), Plan, Policy } // §14.7
pub struct Headline { choice: HeadlineChoice, ev: ClaimRef, cvar: ClaimRef, limit: CvarLimit /* IPS */,
    loo_stable: Vec<(AltId, bool)>, slate: Blake3 }
pub enum HeadlineChoice { Chosen(AltId), Blocked { least_tail: AltId } }
pub enum TailField { Estimated { var95: ClaimRef, cvar95: ClaimRef /* a §28 tail_ceiling compares this */,
    breach_prob: ClaimRef, bounds: ClaimRef, estimator: EstimatorId }, Indeterminate { path: EstimatorPath } }
pub struct PlanScope { entity: EntityId, tracts: Vec<TractId>, period: Interval<ForestTime>, next_epoch: ForestTime }
pub struct StandClassRule { class_key: String, regime: RegimeId, overrides: Vec<(StandId, RegimeId)> }
pub enum TriggerPredicate {
    PriceBelowBand { observation: ObservationKey, band: PriceBand, reservation: Option<Blake3> },
    DamageAboveBa { threshold: Ratio, window_days: u16 }, OutletLost { product: ProductSpec, max_haul_mi: u16 },
    ContractorStressed { id: ContractorId } }
pub enum TriggerAction { DeferHarvest { max_years: u8 }, DeferThinning, PrepareSalvage { deadline_days: u16 },
    RerouteContingency { swap_id: String } }
pub struct PlanTrigger { id: String, source: ClaimRef, line: PlanLineId, when: TriggerPredicate, then: TriggerAction }
pub enum ContingencyKind { WetWeather, Salvage, MillOutage }
pub struct Contingency { id: String, kind: ContingencyKind, units: Vec<UnitId> }
pub struct OperatingPlan { scope: PlanScope, prescriptions: Vec<StandClassRule>, programme: Vec<PlanLine>,
    triggers: Vec<PlanTrigger>, contingencies: Vec<Contingency>, envelopes: Envelopes, cards: Vec<Blake3>,
    policy: Blake3 /* PolicyArtifact */, digest: Blake3 }
pub struct PlanOfRecord { digest: PlanDigest, version: u32, supersedes: Option<PlanDigest>, world: WorldKind,
    period: Interval<ForestTime>, body: OperatingPlan, recipients: Vec<RecipientRef>, salted_commitment: Blake3 }
pub struct PlanLine { id: PlanLineId, action: ActionClassId, qty: QtyBand, window: Interval<ForestTime>,
    tolerances: LineTolerances, editions: Vec<RuleEditionId>, certificate: Blake3,
    reservations: Vec<ReservationId> /* empty pre-gate */ }
pub struct LineTolerances { price: Option<Tolerance>, volume: Option<Ratio>, window_days: Option<u16> }
pub struct Tolerance { stream: StreamId, vintage: Vintage, k: Ratio, kind: TolKind /* Floor | Band */ }
pub struct Envelopes { clearcut_ac_per_yr: ExactQty, spend_caps: Vec<(SpendCat, Money)>, cvar: CvarLimit,
    counterparties: Vec<Party>, irreversibility: Vec<Reversibility> /* B7 R0..R3 */ }
// The IPS. §28's authority `Mandate` is separate; its tail_ceiling may not exceed `cvar.max_loss`.
pub struct MandateCard { entity: EntityId, objective: MandateObjective, cvar: CvarLimit,
    certification: Vec<SchemeRef>, carbon: CarbonStance, hbu: HbuPolicy, distribution: DistributionPolicy }
pub enum MandateObjective {
    ReitDistNavPerShare { rate: RateClaim, payout_min: Ratio, max_leverage: Ratio, dilution: DilutionRule,
        horizon_end: ForestTime },
    TimoNpvAtHurdle { exit: ForestTime, hurdle: RateClaim, fees: FeeSchedule },
    FamilyMultiGen { floor: Money, rate: RateClaim, horizon_end: ForestTime },
    CrownWithinAac { aac: ClaimRef, rate: RateClaim, free_growing: Vec<ObligationRef> /* §23 */ } }
pub struct FeeSchedule { mgmt: Ratio, base: FeeBase /* Committed | Nav */, carry: Ratio, carry_hurdle: RateClaim }
pub enum DilutionRule { NoIssue, AtNav, AtMarket { max_discount: Ratio } }
pub struct SchemeRef { scheme: CertScheme /* Fsc | Sfi | Pefc */, standard: RuleEditionId }
pub enum CarbonStance { None, CompatibleOnly /* §22.6 rows */, Active { min_price: Money } }
pub enum HbuPolicy { Never, Screen { min_premium: Ratio }, Active }
pub struct DistributionPolicy { min_payout: Option<Ratio>, max_payout: Option<Ratio>, every_months: u8 }
pub struct QoeFlag { class: u8, metric: ClaimRef, threshold: ClaimRef, rules_version: RuleEditionId } // §25.3
pub struct CompanyPeriod { entity_graph: EntityGraphRef, roll_forward: ValueChangeRef /* §25 */,
    score: EconomicReturn, kpis: Vec<(KpiId, ClaimRef, Option<ClaimRef> /* §20.4 shadow price */)>,
    qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>, after_tax: Option<Blake3> }
pub struct EconomicReturn { distributions: Money, delta_nav: Money, contributions: Money, opening_nav: Money,
    per_share: ClaimRef, mark: MarkSource }
// KpiId, KpiDef, KpiFormula and KpiEffect live in fforest-market::market (K), rows in registries/kpis.toml;
// §18.9 cards and P4 use them.
pub struct KpiId(String);  // a KpiDef's registered key
pub struct KpiDef { id: KpiId, formula: KpiFormula, per: MeasurandId, basis: MoneyBasis,
    rules_version: Option<RuleEditionId> /* FFO, AFFO */, excludes: Vec<u8> /* §25.3 classes */,
    higher_is_better: bool }
pub enum KpiFormula { Ratio { num: MetricRef, den: MetricRef }, Sum(Vec<MetricRef>), Claim(ClaimRef) }
pub struct KpiEffect { kpi: KpiId, delta: ClaimRef, at: ForestTime }  // on a §20.8 CapitalCandidate
```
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
- **G-QOE-1.** The plan's one QoE lint: apply the nine §25.3 pack checks (their only home) before recurring KPIs
  and company scores, on the same `rules_version` and trailing window. Flagged inputs in recurring scores refuse
  198; an `Indeterminate` check is reported, never a flag.

### 26.10 Refusals
192 and 194 carry `stale_refs` and require rebuilding or re-freezing before retry. Remedy rules are §17.11's.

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
| `fforest decision card build` | `--tier quote\|strategic --pricing fixed\|quote-book` (§17.7) | M1 |
| `fforest decision card list` | authorized cards at the selected anchor | M1 |
| `fforest decision inspect` | `<id> --stability --regret --one-screen` | M1 |
| `fforest decision voi` | `--card <id> --measurement <id> [--stands <ids>]` plus §29 async job flags | M2 |
| `fforest plan list\|show\|status` | scoped list; show/status take `<id>`; status includes leases | M2 |
| `fforest plan draft\|check\|diff` | `--from-policy <id>` / `--plan <id>` / `--from <id> --to <id>` | M2 |
| `fforest plan packet` | `<plan-digest> [--max-bytes <n>]` capped at 4,096 B | M2 |
| `fforest decision kpi` | `--entity <id> --period <period> --lint` | M4 |

### 26.12 Gates and kills
- **GATE-DEC-01 (M2, month 12; runs months 9–12), recourse.** 144
  held-out Sim cases = 36 configurations × 4 disruptions (one compound closure). The unit is the
  configuration, since its 4 patterns share structure: a configuration fails if any instance misses, a miss being
  a gap > 5% of `max($1, exact − checked hold value)` or an infeasible report on a feasible case. Pass ≤ 4/36
  failing configurations and 0 false feasibility. OC (DERIVATION, App. D.6): configuration success 0.95 passes
  `0.968`, `0.75` passes `0.034` (`0.127` at `0.80`); CP bound `23.6%`. Pre-`GATE-WOOD-05` (§17.7), passes cover
  strategic and fixed-price quote tiers only; H-B4-E quote recourse needs re-run on an admitted `QuoteBook`.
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
| OPEN-DEC-2 | quote-horizon length per world, 2 yr vs offer expiry (decision lead; M2) | 2 years, fixed price |
| OPEN-DEC-3 | FS-3 entity templates and mandate objectives (decision lead + §25; M3) | pre-tax, "entity-unaware" |

### 26.14 What it does not claim
Cards and plans carry no release authority (§28). Real stays closed in-program. Contingent claims require their
quote and recourse gates. Company scores use §25's QoE and tax controls.
