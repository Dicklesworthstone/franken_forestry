# Round 4 cross-part items from P3B

Source: `planning/reviews/R4_agy_P3B.md`, the R4 lead rulings and the checked P3B integration.

## Lead

- **§3.5 Journey D.** Replace the calibration negative sentence with “Run the §19.11 market consumer case
  `ldaf_calibration_refused` on the promoted `ldaf.quarterly` fixture. It calls `fit_calibration("ldaf.quarterly")`
  and returns FFOREST-REF-181 (exit 3) before fit or pruning. The fit state is unchanged.” This names the
  checked consumer path without introducing a CLI flag.
- **Appendix D.1.** Keep “§20.3 owns the FS-1 DCF fixture, including the exact matched real/nominal replay.”
  The §20.3 source holds the annual cash, timing and basis derivation and owns the numbers.
- **Type checker.** The review's T4 finding came from splitting enum variants on commas before dropping
  doc comments. Current live checks have no T4 finding after the P5B change. If hardening the heuristic, strip
  Rust line comments from the enum body before splitting its top-level variants.

## P3A

- **§16.4 shared rows.** Add
  `ContractQuota { resource: ResourceId, product: ProductClass, band: Interval<Qty>, period: Interval<ForestTime> }`
  to `SharedRow`, or demonstrate this lower/upper dated band using existing rows. “For committed §17.3 quotas,
  map the outlet to the resource and sum accepted flow by product and period on the band basis. Require inclusive
  bounds in every draw. The checker validates the row, and WP-11 reports any available dual.” The existing
  capacity upper bound alone does not represent a nonzero minimum.
- **§14.3, §14.7, §16.4 and §16.5.** Keep the caller contract: “§20 builds `ContrastEvaluator<Money>` and
  `ObjectiveSpec`; §26 maps quote cards preserving `until` and builds `VoiProblem` for §14.7.” Keep
  `ModelCandidateId` distinct from `RoadCandidateId` and `CapitalCandidateId`, and G-SEP-1 aligned with INV-SCHED-7/8.

## P3C

- **§25.3–§25.5.** Cite “Sustaining road cost uses §17.5 `RoadCostCard.maint_per_km_yr` in the card's basis and
  the §23 schedule. At M4, a requested §26.8 `CompanyPeriod.cash_bridge` resolves the same-period, same-basis
  `CashBridge`. A missing or as-of-incompatible rules version refuses FFOREST-REF-512 (exit 3).”

## P4

- **§29.4, decision VOI registry row.** Add “`decision voi` (M2, async job) takes exactly one of `--card <id>`,
  `--cards <ids>` (comma-separated) and `--ownership` (bound ownership and anchor). It takes `--measurement <id>`,
  `--stands <ids>` when applicable, and optional `--sizes <n>,…`. Advertise these non-grant flags in the input
  schema, CLI help and MCP parity. §26.11 supplies the problem and §14.7 the estimates.” Three flag rows are
  appended to R2_VERB_MAP.tsv. The two new buck forms there are `--from-belief <digest>` and `--compare greedy`
  (§17.12), both non-grant flags for the existing buck leaf.
- **§28.14 and §27.4.** “For a `CostPlusProposed` request outside Sim, use FFOREST-REF-308 (exit 7). The §17.3
  contract mapper uses 169 for baseline use or missing cap after the world check. §19.9 price-process half-life
  and step use §8's `YearFraction`.” P4's authority clock durations remain a distinct clock representation.

## P5A

- **§30.6 FF-NX-00.** Replace “bypass expects 0 flow” with “zero traded flow when every bid is below every ask;
  the bypass carries untraded supply.” Keep NB-1 scoped to MinCostWelfare and keep the separate gated woodflow
  dispatch consumer.
- **§31.5.** Keep the order “M2 `fforest-woodflow` and `fforest-mill`; `regime < schedule < value`;
  `woodflow < capital`; M4 `fforest-capital`.” The M2 road appraisal never imports the M4 crate.

## P5B

- **§33.11 and PART-REGISTERS.** Keep the concurrent retirement of OPEN-DATA-3. One-home register form:
  `OPEN-DATA-3 | Alias of OPEN-MKT-2 (§19.14). Default: see OPEN-MKT-2 | §33.11`.
  In §33.11 and Appendix E.4 point the outstanding amendment and stack decision to OPEN-MKT-2. Keep dated
  source receipt facts in E.4. The §19.14 owner holds the operating default and the Federal Register receipt ask.
- **§33.8.** Keep `residue_outlets` as S0 alias strings and `practical.unit` on the receipt proxy. §19.3
  wraps the strings and uses `practical.unit` for `CapacityTriple.per`, with no rescaling.
