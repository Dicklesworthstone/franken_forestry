# R2 integration report: Part II (P2, §7–§12)

**Result.** `plan_parts/P2.md` went from 109,968 to 109,951 bytes, a net change of **−17 B**. No line is wider than
118 columns. Review history is gone from the body: the R1 NOTE preface, the "R1 R2-nn" tags and the R1 citation on
FFOREST-REF-227 are removed. Retired and alias register lines are kept.

**Checks, run 2026-11-28 on the live tree:**
- `gen_registers` reports 0 problems (1,181 unique ids).
- `assemble_plan.py --check` reports problems=0. The size warning is plan-wide.
- `check_xrefs` shows **P2 at 0**, down from the baseline of 2: OPEN-MONEY-1 and OPEN-SUP-1 are now cited, in §8.4 and §9.4.
- BET-FCST-1 and BET-UNIT-1 remain advisory only, as before.
- Verbs = 0 plan-wide, so `fforest robot-docs ceiling` and `fforest forecast lanes|due|resolve|score|ledger` are registered. This clears the P5B:326 finding.

**Disposition key.** W = agree wholeheartedly, S = agree somewhat (modified), N = do not agree.

## 1. GPT review (`R2_cod_PartII_PartIV.md`)

| # | Change | Disp. | What landed / reason |
|---|---|---|---|
| 01, 02, 04, 06, 07, 15 | P4's | — | §5 lists the P2 consequences. I applied 15's §11.4 hunks: one `Refusal`/`CommandRef` in §11.4, and redaction identical across surfaces through `untrusted` and `receipts` |
| 03 | Committed head vs uncommitted tail | W | `CommittedHead` (temp, fsync, rename, then acknowledge) and CRC32C `Frame` (KAT 0xE3069283). Corruption at or below the head gives 218 (exit 8), never "torn". GATE-LEDGER-01 now crashes at the CAS, frame, head and ack boundaries |
| 05 | Conservative time bounds | S | `TimeBounds`/`TimeEvidence`, with precedence only when earlier.hi < later.lo (INV-FCST-1, GATE-ANCHOR-01). Kept: ADR-TIME-01's why, and the rejected u32-days arithmetic that GPT dropped |
| 08 | Predictable cluster updates | S | ADR-FCST-04 uses one bounded update per closed block over a frozen roster, with a counterexample for per-row factors. Kept as planning arithmetic only: the §10.5 n_eff and equicorrelation table, which GPT deleted. Merged with C6 below |
| 09 | Immutable claims, dated assessments | W | ADR-CLAIM-07, `ClaimAssessment`, INV-CLAIM-3, and typed Value/Selection/Audit provenance edges. 236 SourceNotIndependent for reconciliation (ADR-CLAIM-05) |
| 10 | Partition proof before aggregation | W | Coverage algebra over disjoint atoms with largest-remainder areas; 102 for overlaps; the 2 ha stand KAT; `WorldScope` instance/tenant joins (114) |
| 11 | Canonical-output portability | W | `Certificate` carries semantics, build and trace digests. GATE-DET-01 covers serial/parallel and cancel/resume, one certificate per target, and 0 undeclared dependencies |
| 12 | Independent-world calibration gate | S | Principle adopted as ruled; there is no beta-binomial or ICC model. Each world scores **one hidden slot** J uniform over slots 13–24, so S ~ Binomial(R, μ) exactly under any within-world dependence. The exact binomial is the tightest valid bound. R = 370 per challenge (robust from 368; KL-Chernoff 612, Hoeffding 955); band [278, 314]; joint pass 0.953 at μ = 0.80; 0.017 at 0.70; foil S′ ≤ 258. GPT's 738 (Hoeffding) gives only ≥ 0.85 joint. Cost: 3,110 worlds ≈ 37 core-h ≈ 62 min on 36 cores, 1.7 × GATE-GYM-COST-01's 22.4 core-h. If it does not fit, the verdict is Pending into M2 and R never shrinks. GATE-CAL-02: N = 2,000, ≤ 83 alarms (CP 0.0496). The RESTORE-01/NULL-01 aliases stay: one run, one record. §10 owns the claim; §27 owns the worlds. Script: `planning/repro/cal_gates.py` |
| 13 | Auction status and value scored separately | W | Brier over the frozen statuses plus w·1{AwardPriced}·CRPS(price ÷ upset), proper by sum, with KATs. Replaces the censored CRPS. The floored log score is now diagnostic only, because a floor is improper (0.0280 vs 0.0230 nats) |
| 14 | Money basis and coherent rounding | W | `MoneyBasis`, `DatedCash`, `RateClaim`; largest-remainder leg allocation (two 0.5¢ legs post 1¢); outward-rounded bounds. MoneyOutOfRange is **111**, not 110, because ERGO-05 takes 110 |

## 2. ERGO review (as ruled)

| Change | Disp. | What landed |
|---|---|---|
| ERGO-02 | W | §11.4 is the single `Envelope` type, in key order. It adds `decision_grade`, `active_claim_ceiling`, `non_decision_reasons`, `world.effects_real`, `anchor.freshness`/`stale_parents`, `fallbacks_active[]` and `contract_version`, with computed-only semantics. P4 §29.6's example must validate against it (GATE-ENV-01). INV-ENV-4 is the stdout/stderr rule. The JSON example in §11.4 is removed (D-05) |
| ERGO-03 | W | `claim show --view card\|full`, default `card` = `ClaimCard`; `--card` stays a retired alias. Flags other than `--view` are P4's |
| ERGO-05 | W | FFOREST-REF-110 UsageError (exit 2). Its fix_cmd is the edit-distance-1 registry match or the id-discovery verb, never a mutating verb |
| ERGO-06 | W | `Refusal` gains `retryable`, `retry_after_s`, `stale_refs[]` and `requires_input[]` (`InputNeed::Arg\|Role`). A fix_cmd must be runnable by the receiving role, otherwise it is null and `requires_input` names the role. Applied to 258/270, which are mirror-role only and name `fforest-mirror` |
| ERGO-12 | W | ADR-GUARD-03: exit 0 = a complete result, including empty lists and unknown, not_observable or indeterminate claims; 4 = partial or fallback; 3 = contract demands more; 9 = outcome unknown only |
| ERGO-16 | W | `fforest-core::ids` prefix grammar (`PREFIX-body`, hex BLAKE3 with a unique ≥ 12-digit prefix, or the owner's serial). Wrong kind gives 110; P4's `explain` dispatches on the prefix. It includes P3B's `CTR` ContractorId, `RSV` ReservationId and `TKT` ScaleTicketRef |
| ERGO-08 | — | No verbs renamed, as instructed. The only change is the `fforest ` prefix on `forecast lanes`, now in a §10.9 Verb table |

## 3. Other inputs

- **Validation probe.**
  - BD-275 SequentialPit: algorithm, `ResolutionOrder` and alarm levels. Defined in §10.6:
    - randomized PIT;
    - `loc` at m = ½ and `disp` at m = 1/3 as `BlockPair`s, alarming at 200;
    - Coverage alarms at 100;
    - CUSUM with k = 0.5, h = 6.25;
    - suite ≤ 0.03 over T = 24.
    - Planted latency is a median of 49, 28 and 65 blocks; 0 of 4,000 null runs alarm (`cal_gates.py`).
  - q_min = 0.5, applied by G-ABS.
  - BD-048: UuTerm enum, the "decision-facing" predicate, the h₀ ≥ 0.05 floor and the refclass row format (§7.4).
  - ADR-CLAIM-05: an independence predicate (disjoint Value and Selection roots, a rule-chosen source) and a tolerance (the 95% interval, or exact after declared rounding).
  - §10.4: the +4-month rule is replaced by `FirstPublicationHashed`. PPI and HOUST are forecast 1 and 3 releases ahead. A Federal Register AD/CVD and §232 row is added.
  - BD-065: 235 MissingPrincipal, and structural segmentation (segment key in the storage and score-index keys).
  - ADR-LEDGER-05 has its why.
- **R2_RULES §1–§2.** Every ADR in §7–§12 now states its decision, a why and one-line rejections.
- **Dedup clusters.** Each is replaced by a citation, never appended.
  - **D-01:** verdict-table rows folded into ADR "Rejected" lines. Only lineage rows remain. This is the main offset.
  - **D-02:** lane cadence. §10.4 is the home, and §10.5 cites it.
  - **D-05:** the JSON example is out; §11.4 holds the type.
  - **D-14:** `KernelCtl` is cited to P5A §30.8.
  - **D-17:** Agent origin. ADR-CLAIM-05 carries the AgentUpload rejection.
  - **D-18:** the statutory code split appears once, in §9.5.
  - **D-22:** the sealer FACT is cut.
  - **D-25:** the GATE-CAL arithmetic lives in §10.9 only.
  - **D-32:** the TTPT/GA prose below the §10.5 table is cut.
  - **D-36:** the GATE-FCST-03 arithmetic lives in §10.9.
- **Coordinator items.**
  - 492 ClaimAboveCeiling (exit 3, fix_cmd `fforest robot-docs ceiling`) for P7 G-CEIL-1.
  - Exit 9 is worded as "outcome unknown".
  - The §10.5 LDAF MDE is one figure (0.42–0.93).
  - `ResolverSourceSpec.unit_basis` is a `UnitRef` over a `BasisSet` (§8.4).
  - P3B 165 and 173 are named in §9.5.
  - `R2_VERB_MAP.tsv` is not applied.
- **R2_cc_lead_parts, §10 side.**
  - **C1 (S).** Registration starts in week 2 through a bootstrap registrar, and the auction lane is mandatory in GATE-FCST-01(a). GATE-FCST-03 counts n_eff.
    - Re-derived with `fcst03_alpha_spending.py`: 290.7 resolutions a year from month 0.46 gives n_req 368–375 at month 15.7–15.9 and ≈ 425 by month 18 (BCTS ≈ 280, WA DNR ≈ 145).
    - M3 holds while deff ≤ 1.13, and M4 while deff ≤ 1.52. From day 105 the lane would reach only ≈ 352.
    - OPEN-FCST-2's default now estimates SD[d] and ρ̂ on archived sales.
    - P2 does not cite BD-116 until it exists.
  - **C6 (W).** ADR-FCST-04 states a composite null, bounded bets, out-of-span scores refused (231) and never clipped, one update per closed cluster, and n_eff ≈ n/deff.
    - This also fixes my own draft, which said "clipped".
  - **C11 (W).** OPEN-FCST-4 adds a Southern sale-level public lane (default none; M0 week 6) and states the tension between the wedge and the powered lane. "Does not claim" also cites it.
  - **C14 (W).** The GATE-FCST-03 replay check is now 2,000 seeded draws from a registered generator: ≤ 38 alarms, a one-sided 95% bound below α₁, and P(pass) 0.94 at 1.5%.
    - It no longer quotes a rate from planted fixtures. No other §7–§12 gate quotes a rate from named fixtures.
- **Rejected or held.** ERGO-02's hunk that put the canonical layout in P4 is rejected; the ruling makes §11.4 canonical. P2 names "the id registry" and "the reference-class registry" without paths until App. H.1 has rows for them, because the assembler fails on unlisted `registries/*.toml` paths.

## 4. Size accounting

The new content cost about +6.8 KB:
- ERGO-02/06 envelope and refusal: about +3.1 KB.
- GPT 09/12/13/14 and the probe items: about +3.5 KB.
- C1/C6/C11/C14: about +1.1 KB.

It was paid for by:
- GPT 12's rewrite of the GATE-CAL block: −4.2 KB.
- Removing the JSON example: −1.2 KB.
- The D-01 verdict-row folds: about −3.5 KB over six tables.
- FACT bullets deduplicated into the ADRs that cite them.
- Register row texts shortened: about −1.6 KB.

Net change: −17 B.

## 5. Items for other parts

**P4.**
- FMT-ENV-1:
  - The register row (P4.md:1685) should move to P2 §11.4 in one lead pass. P2 cannot add it while P4 holds it, because that would duplicate the ID.
  - §29.6 must drop "this section owns the layout", and its example must validate against §11.4. The example's `world.task` is not in `WorldView`, and the example lacks `decision_grade`, `active_claim_ceiling`, `effects_real`, `freshness` and `fallbacks_active`.
- INV-SURF-9 should cite P2 INV-ENV-4.
- §29.7's fix_cmd rule should match §11.4: runnable by the receiving role, otherwise `requires_input`.
- §29.8 `explain` dispatches on the `fforest-core::ids` prefixes.
- §27.20/§27.12 and GATE-GYM-COST-01:
  - The aliases cite §10.9 (R = 370 per challenge, one hidden slot, 3,110 worlds ≈ 37 core-h ≈ 1.7 × the cap).
  - Drop the R = max(50, ⌈20.5(1 + 11ρ_U)⌉) rule.
  - §27 supplies the worlds and the foil.
- OPEN-AUTH-10 default: the M0 git witness counts only with a signed receive receipt; unanchored non-Sim registrations are ineligible (225). This is OPEN-FCST-1's alias.
- §28.12 and INV-AUTH-9: adoption appends authority to the `ClaimAssessment`, never class, and NL-2 caps Value/Selection edges to an Assertion (change 09).
- Change 04: "real-world forecasts qualify through §10".

**Other parts.**
- **P3A:** state INV-LB-1's canonical disjoint coverage atoms and largest-remainder area rounding, which §9.4 cites.
- **P3B:** `CTR`/`RSV`/`TKT` ids exist in §12.4.
- **P5B:**
  - Reconcile the TTPT first-release lag: §10.4 has 27–88 d (verified, 1 issue) against P5B's 46–72 d.
  - 258/270 rows: fix_cmd null, with `requires_input` = `fforest-mirror`.
- **P7:** 492 is defined in §11.5.

**Lead.**
- App. H.1: add rows for `registries/ids.toml` and `registries/refclass.toml`. P2 can then name the paths.
- App. I: exit table per ADR-GUARD-03, new codes 110 (exit 2), 111, 235, 236 and 492, and exit 9 as "outcome unknown".
- App. D.4/D.6, `PD_appendixD_lead.md:84` and `P6_lead.md:101`: cite §10.9's exact-binomial R = 370 and GATE-CAL-02's 83/2,000, and drop the R rule.
- App. D.5: cite ADR-FCST-04 (C6).
- C1/C11 lead hunks: BET-4 cites C062, §40.5/§40.8 week 2, §5.2 tension, §39.3 OPEN-FCST-4.
- `R2_VERB_MAP.tsv` lacks P2's `forecast due|resolve|lanes`, `monitor show`, `investigate open|show` and `robot-docs ceiling`.
- On 2026-11-28 I mistakenly ran `assemble_plan.py --help`. The script does not parse `--help`, so it rewrote `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` from the parts as they stood at about 10:50. The next lead assembly refreshes it.

## 6. Bead items (report only; no bead file edited)

- **BD-116 (new, C1):** week-2 bootstrap registrar for the auction, TTPT and PPI lanes, outside every Cargo graph. It writes a hash-chained NDJSON file, anchored daily to the M0 witness, and reports n per lane, SD[d] and ρ̂ from archives.
- **BD-289/BD-291:**
  - The auction lane is mandatory.
  - BD-289 imports from the BD-116 chain. A line witnessed after availability is missing, never imported.
- **BD-495:** count n_eff; the gate month comes from the measured ρ̂. M3 holds while deff ≤ 1.13.
- **BD-260/BD-292/BD-293:**
  - The R formula and "pooled over R ≥ 50 worlds (n ≥ 600)" are obsolete.
  - BD-292 needs R = 370 worlds per challenge, slot 13 onset and one hidden slot uniform over 13–24.
  - BD-293 needs S ∈ [278, 314] for all three challenges and foil S′ ≤ 258.
- **BD-294:** T = 24 blocks, ≤ 83 of 2,000 alarmed, sharpness loss < 0.10.
- **BD-275:** done_when becomes outcomes: the §10.6 alarm levels, the planted median latencies from `cal_gates.py`, and 0 null alarms over 4,000 runs.
- **BD-048:** UuTerm enum, the decision-facing predicate, h₀ ≥ 0.05, refclass row fields.
- **BD-065:** 235 MissingPrincipal; segment key in the storage and score keys.
- **BD-401:** adoption appends authority to the assessment; reconciliation needs an independent source, otherwise 236.
- **GATE-DET-01:** BD-088 now exists (`beads_LEAD.tsv`). Its done_when should take the new gate text: canonical output and trace digests, serial and parallel runs, cancel/resume, a certificate per target, and 0 undeclared dependencies.
