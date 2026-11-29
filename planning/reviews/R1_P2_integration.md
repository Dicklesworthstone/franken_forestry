## R1 integration of P2 (Part II, §7–§12)

Sources:
- `planning/reviews/R1_agy_P2_P3C.md`, Gemini's review.
- `planning/reviews/R1_rulings.md`, the lead's binding second table.
- Coordinator items: GATE-CAL-02 ≡ GATE-GYM-NULL-01 (INTEGRATION_NOTES item 19), the MOR AUD03a corrections
  (item 25, `MOR_CLAIMS.jsonl`), and three refusal-overlap rulings raised by P3A's integrator.

Every change was integrated in place in `planning/plan_parts/P2.md`, and no file was deleted. Each number was
re-derived before use:
- `python3 -I` probes for the ForestTime bounds, the lcm values and the CRC32C check value.
- The exact binomial for GATE-CAL-02 and the coverage alarm.
- The new `planning/repro/fcst03_alpha_spending.py` for GATE-FCST-03.

`gen_registers.py` reports problems=0, and every P2 line is ≤ 118 characters.

### What changed, by ruling

| Ruling | Where in P2 | Change |
|---|---|---|
| R2-02 | §8.2, ADR-TIME-01, §8.5, INV-TIME-1, GATE-TIME-01 | `ForestTime(i64)` counts µs since 1970 (−290308-12-22 to 294247-01-10) and is checked. `YearFraction { i128, NonZeroU64 }` has a denominator that divides L = lcm(360,365,366)·8.64e10. Bounds, fail-closed sub-µs rounding and two KATs |
| R2-03 | ADR-GUARD-05, §11.4 `Refusal` and JSON, INV-ENV-2 | `fix_cmd: Option<CommandTemplate>` + `fix_hint`. `epistemic.provenance` nests §33.7's six fields exactly as P4 §29.6 does. INV-ENV-2 adds the INV-DATA-1 join |
| R2-04 | header note, §7.2, §7.5, §9.4, §9.5, §10.8, ADR-GUARD-02, §11.4–11.5 | 490 UnbudgetedUnknowns and 491 NoClaimWording assigned. 140→123; 4xx→P3C 401. Free codes: 110–112, 157–159. 101 → exit 8. 227 retired into P5B 258 |
| R2-06 | §9.2, §9.4, INV-SUP-3 | `FuzzedPoint { coarse: CoarseSupport, … }` replaces the `CellId`: grid side ≥ max(2 km, radius), or County for swapped plots |
| R2-08 | §12.4 | `KernelCtl.determinism`. In the class table, growth stepping is BitwisePortable, with the per-ISA fallback named |
| R2-12 | §7.6, §10.6, §10.9 | `ForecastRecord.vintage: OutcomeVintageRule`. A World resolution needs `is_observation` (otherwise 256). OPEN-FCST-1 is an alias of OPEN-AUTH-10, and OPEN-RISK-2 is noted as an alias of OPEN-CLAIM-1 |
| R2-13 | §12.4, INV-LEDGER-1, FMT-LEDGER-1 | A `Frame` with a CRC32C trailer, plus a torn-tail vs bit-rot rule and CAS pinning of reachable objects |
| R2-16 | §7.4, §9.4 table, §12.4 | Bounded `ProvenanceNode`, with a CAS input-set digest past a fan-in bound. The `Derived` example is fixed, as is the "plots → stand" row |
| R2-17 | §10.6 | `CensoredAuction { span }` is the CRPS of F censored at the reserve u, with y* = max(bid, u). Brier is a diagnostic. Withdrawn lots resolve `Void` |
| R2-18 | §11.5 G-NOCLAIM-1 | Lexical scope: whole words, system prose only, a template lint, and four exemptions with a registered allowlist |
| R2-21 | §8.4, INV-MONEY-1 | `RoundingRule` mirrors FA's nine law ids. `Rounding` is logged once. FA money uses its conversion law's rule (HalfEven), and bounds round outward |
| R2-22 | §10.9 step 2–3 | s²_w uses the R_p − 1 denominator. p̄ ∈ {0,1} → ρ_U = 1, R = 246. A degenerate bootstrap replicate counts as ρ̂* = 1 |
| Item 19 | §10.9 | GATE-GYM-RESTORE-01 and GATE-GYM-NULL-01 are aliases of GATE-CAL-01 and GATE-CAL-02: one run, one record. Supersedes 17d |
| Item 25 | §10.1–10.5, §10.9 | C052, C057/C066, C062, C059/C099 and C100/C056 applied with their ids. GATE-FCST-03 feasibility and BET-FCST-1 restated. OPEN-FCST-3's FIA-lag part closed |
| Overlaps 1–3, 6 | §9.4, §9.5 | An FIA plot-to-imagery match fires 252 only. FIA rows across EVALIDs fire 257 only. 101 is generic, and P3A 130/701/711 fire instead of it. 140→123 |

### Agreed wholeheartedly

- **R2-02.**
  - The diagnosis re-derives exactly:
    - u32::MAX = 4,294,967,295.
    - 1 µs = 1/8.64e10 day = 20.12 × u32::MAX.
    - lcm(365, 86,400,000) = 6,307,200,000 = 1.47 ×.
    - lcm(366, 86,400,000) = 5.27e9 = 1.23 ×.
    - i64 µs spans ±292,277 years.
  - `ForestTime(i64)` is adopted as proposed.
  - Two corrections:
    - Gemini's "1/365 + 1/366 + 1/7 + 1 ms = 13.47e9 = 3.14 × u32::MAX" is wrong. That lcm is 2.693e12, which is 627 × u32::MAX. The conclusion only gets stronger.
    - `ExactDaysRatio` holds year fractions, not days, so it is named `YearFraction`.
  - Gemini claimed it "never overflows" but gave no bound. I added the one the lead asked for:
    - The denominator divides L = 138,506,112,000,000,000, which is 133 × below u64::MAX.
    - Numerators stay < 2⁶⁴·4,453 ≈ 8.2e22.
    - Worst-lcm KAT: 1 µs at Act/360 + 2 × 1 µs at Act/365 + 1 µs at Act/366 = 17,617/L in lowest terms.
- **R2-06.** It is correct: a 30 m `CellId` on a fuzzed plot is a de-fuzzing handle in the main closure. Swapped
  plots get County support only, from P3A INV-GROW-8.
- **R2-22.** The 0/0 at p̄ ∈ {0, 1} is real, and the fail-closed guard is right. I extended it to bootstrap replicates, so a near-degenerate pilot also fails closed.
- **Item 19.** GATE-CAL-02 and GATE-GYM-NULL-01 are aliases. P4 §27.20 already says so. The numbers re-derive:
  - k ≤ 83 of 2,000, with the CP95 bound 0.0496 at k = 83 and 0.0501 at k = 84.
  - P(pass) = 0.998, 0.947 and 0.042 at 3.0%, 3.5% and 5%.
- **Item 25 (MOR).** Each statement was checked against `MOR_CLAIMS.jsonl` and `aud03a_fia.txt`:
  - The Georgia INVYR table shows 8–66% of plots measured in INVYR+1, with evaluations created 0.6–4.0 months after the last plot.
  - Georgia with ICC 0.01–0.05 and m = 960 gives n_eff 90.7 and 19.6.
  - Auction MDE: 290 resolutions give 0.146 fixed-n and 0.21 anytime-valid.
  - The alarm has power ≥ 0.83 for every n from 34 to 120 and 0.796 at n = 33.
  - TTPT reaches n_eff ≥ 34 only at ρ ≤ 0.118, with 10 periods.
- **Overlap rulings 2, 3 and 6.**
  - 257 vs 102: the FIA trigger is P5B's subject.
  - 101 is generic, and the specialised codes carry the growth context.
  - 140 → 123 is correct: P3C 123 is TailFromMarginals (G-RISK-2), and 140 is a P3A code.

### Agreed somewhat (accepted with corrections)

- **R2-03.**
  - The `fix_cmd`/`fix_hint` split is right.
  - Gemini's flat `epistemic` layout and its values `"mvc0"` and `"Public"` conflict with P4 §29.6, which nests a
    `provenance` object, and with P5B's `MvcTier::Mvc0Wedge` spelling. I followed P4 and P5B.
- **R2-04.**
  - Adopted: 490/491, 140 → 123, 4xx → 401, and retiring 227 into 258. 227 and 258 are the same condition, and the
    fix verb `fforest resolver snapshot` exists (P5B:311).
  - 101 → exit 8, with a scope I added:
    - It is consistent with P3A 130/701 and P3B 165/173.
    - P3A 711 RollForwardResidual is exit 3 (a caller's missing booking).
    - So 101 is the generic verification failure, and owners' specialised codes fire instead of it (overlap ruling 3).
  - Not adopted: listing 139 as free. P3A holds all of 130–156 (INTEGRATION_NOTES item 20).
  - Replaced: Gemini's vague "non-statutory" scoping of 120 is replaced by the precise split under overlap ruling 1
    and R-04.
  - Not added: "carbon pool" to G-CONS. P3C 126 is P3C's to settle; see flags.
- **R2-08.**
  - The `KernelCtl.determinism` field is right.
  - Gemini attributes "default confirmation stepping BitwisePortable" to R-14, which says nothing of the kind. The
    rule is P3A INV-GROW-1: one `det` growth path, and a per-ISA path for confirmation worlds only if
    GATE-GROW-COST-01a fails.
  - The confirmation class minimum stays DeterministicPerIsa (INV-DET-2; P4 §27.14). Only growth stepping is
    BitwisePortable.
- **R2-12.**
  - The vintage field and the `is_observation` requirement are right.
  - Gemini's variants `FirstPublicationSnapshot` and `LatestRevision` do not exist. P5B has `FirstPublicationHashed`
    and `FinalRevisionAtHorizon { lag_days }`. A "latest revision" rule would also break ADR-FCST-03.
  - The ruling reverses the alias direction Gemini proposed: OPEN-FCST-1 is an alias of OPEN-AUTH-10.
  - The M0 vs M2 tension Gemini raised is resolved by the lead's rule: a git anchor at M0, with the final witness
    chosen by M2 (`planning/beads/README.md:50–51`).
- **R2-13.**
  - The substance is right.
  - Gemini put `frame_crc32c` inside `LedgerRecord`, the hashed body. The CRC belongs in the segment `Frame`, outside
    the hash chain.
  - I added two things:
    - A torn-tail vs bit-rot rule, which is the point of the CRC.
    - `ReferenceOnly` documents have no CAS copy to pin.
- **R2-16.**
  - The principle is accepted, as ruled.
  - "O(1)" is wrong: immediate parents are O(fan-in). The bound comes from a declared fan-in limit plus a CAS digest
    of the input set.
  - The `Derived` contradiction with NL-13 is real. The same error sat in the §9.4 "plots → stand" row, which Gemini
    missed; both are fixed.
- **R2-17.**
  - The censored CRPS on max(bid, u) is right and needs no Brier/CRPS weight. Its integral form is
    ∫_u^∞ (F(z) − 1{y* ≤ z})² dz.
  - It is strictly proper only for the censored outcome. It cannot see F below u, so "ungameable" overstates it.
  - Gemini's `{ upset_censor_crps, diagnostic_no_sale_brier: bool }` shape is replaced.
  - I added two things:
    - u is taken from the sale-notice snapshot, never from the forecaster.
    - Withdrawn lots resolve `Void`, because not every no-sale is a bid below u.
  - That WA DNR's appraisal is its reserve is marked [U].
- **R2-18.**
  - Scoping is needed, but the "Day-1 deadlock" is overstated. Under whole-word matching, the disclaimer and the flag
    keys use "compliance", "certification", "verification" and "consultation", none of which is on the list.
  - The real collisions are these:
    - Typed identifiers, such as P4's requirement state `Compliant`.
    - The everyday word "additional", which Gemini missed. Templates now use "more" or "further".
  - Gemini's open-ended exemption (d) for "qualified technical proofs" became a registered allowlist whose phrases
    never take a stand, credit, plan or person as subject.
- **R2-21.**
  - A declared rule is needed.
  - Gemini's enum is not adopted:
    - `OutwardBound` has no direction. Outward means `lo` by Floor and `hi` by Ceiling.
    - "GAAP requires HalfToEven" and "IRS schedules require HalfAwayFromZero" carry no anchor.
  - `RoundingRule` mirrors the nine FA law ids (`franken_accounting/registries/rounding_laws.toml:10–53`), so the
    bridge stays lossless.
  - FA money uses its conversion law's rule: HalfEven in all 8 rows of `conversion_laws.toml`. Tax packs declare
    their own.
- **Overlap ruling 1.**
  - I read 120 as broader than the plot-to-imagery case, so I narrowed it. That reading matches R-04's mapping of
    retired P3A 133 (sub-radius join → 120; imagery, lidar, pixel or parcel → 252):
    - 120 keeps the support error: a fuzzed claim aggregated below its coarse support, with no location recovered.
    - An FIA plot-to-imagery, lidar, pixel or parcel match fires 252 only.
  - If the lead meant every FIA sub-radius case → 252, then 120 has no FIA trigger left and should be retired.

### Not agreed (sub-points only; no change was rejected whole)

- 139 is not free (R2-04).
- Gemini's 3.14 × u32::MAX figure is wrong (R2-02).
- Gemini's alias direction is reversed by the ruling (R2-12).
- `OutwardBound` and the unanchored GAAP and IRS claims (R2-21).
- "O(1)" provenance (R2-16).
- The CRC field placement inside the hashed record (R2-13).

### Registers

- **New:** FFOREST-REF-490 and FFOREST-REF-491.
- **Retired:** `FFOREST-REF-227 | Retired: ResolutionSnapshotUnpinned → P5B FFOREST-REF-258 (exit 6)`. It keeps the
  ID-first form, as P3A 133 does, so Appendix I still lists it.
- **Aliases:**
  - `OPEN-FCST-1 | Alias of OPEN-AUTH-10`.
  - OPEN-CLAIM-1 notes OPEN-RISK-2 as its alias. P3C registers the alias line.
  - GATE-CAL-01 and GATE-CAL-02 note their P4 aliases.
- **Meanings updated:**
  - ADR: ADR-TIME-01, ADR-FCST-03, ADR-FCST-05, ADR-GUARD-02 and ADR-GUARD-05.
  - INV: INV-TIME-1, INV-MONEY-1, INV-SUP-3, INV-ENV-2 and INV-LEDGER-1.
  - Guards: G-UU, G-LB, G-CONS and G-NOCLAIM-1.
  - Refusals: FFOREST-REF-101 and 120.
  - Gates: GATE-TIME-01, GATE-FCST-03, GATE-CAL-01 and GATE-CAL-02.
  - Bet and OPEN: BET-FCST-1 and OPEN-FCST-3.
  - Formats: FMT-CLAIM-1, FMT-FCST-1 and FMT-LEDGER-1.
- No P2-owned ID was removed.

### Flags for the lead

1. **R2-07's P2 hunks are not ruled to P2.** The stale IDs are INV-B7-8/9/10/11 (P2:56, 561, 569, 595, 969, 1032),
   B2 INV-B2-6 (P2:433) and B1 INV-LB-5 → INV-LB-6 (P2:431). B2 INV-B2-3 (P2:176) is also stale, and Gemini did not
   list it. I can apply them all in one pass. Lines I rewrote anyway
   already use the current IDs (P3A INV-GROW-1, INV-GROW-8 and INV-LB-4).
2. **P3A 701 shares a name with P2 101.** Both are called ConservationResidual. Suggest that P3A rename 701, for
   example to GrowthStepResidual.
3. **P3C 126** CarbonPoolNotConserved (exit 3) is either a specialisation under overlap ruling 3, which is fine as
   a booking error at exit 3, or should retire into 101 (exit 8). P3C's call.
4. **P4 OPEN-AUTH-10's default.** "Shadow/Real registrations uncounted" should read "unanchored …". Otherwise it
   contradicts the M0 git-anchor rule and GATE-FCST-01.
5. **GATE-FCST-03 at M3 needs two lead decisions.**
   - The script `planning/repro/fcst03_alpha_spending.py` gives these points at δ = 0.2:
     - n_req ≈ 320–330 at α = 0.05, reached in month 13–14.
     - ≈ 370 at α_1 (month 15–16).
     - ≈ 450 at α_2 (month 18–19).
     - ≈ 490 at α_3 (month 20).
   - That is against about 435 resolutions by month 18, so M3 is feasible only as the first test charged to α.
   - Neither stream alone reaches n_req: BCTS has about 285 and WA DNR about 150 by month 18.
   - Decision 1: P2 now combines one author's two regional segments in one e-process. INV-FCST-5 still holds,
     because authors are not pooled. Please confirm this is intended.
   - Decision 2: decide whether M3 should state i = 1.
6. **Beads to patch (not edited here):**
   - BD-031: rational → i64 µs + YearFraction + KATs.
   - BD-039: RoundingRule.
   - BD-040: 490/491; 101 exit 8; 227 retired.
   - BD-041: `KernelCtl.determinism`.
   - BD-043: CoarseSupport; 120 narrowed; 252/257.
   - BD-052: provenance object; G-NOCLAIM-1 scope.
   - BD-273: censored CRPS, Void.
   - BD-281: 227 → 258; OutcomeVintageRule; 256.
   - BD-060 (WP-02): Frame and CRC32C.
7. **P5A §30.8 `KernelCtl` and its INV-CX-2 register text** ("{seed, now, budget, cancel} only") must gain
   `determinism` (INTEGRATION_NOTES item 24; the lead's side).

### Follow-up (lead rulings after acceptance)

- **Flag 1, done.** The R2-07 stale IDs map to current owners, each checked in that part's register:
  - INV-B7-8/9/10/11 → P4 INV-AUTH-8/9/10/11.
  - B2 INV-B2-3 and INV-B2-6 → P3A INV-GROW-3 and INV-GROW-6.
  - B1 INV-LB-5 → P3A INV-LB-6 ("No coordinates outside the manifest").
  - The same-number B1 IDs also moved: INV-LB-1/2 → P3A, and INV-CX-1/2/3 → P5A.
- **Flag 5, ruled.**
  - GATE-FCST-03 is i = 1: the first test charged to the auction lane's α budget, at α_1, with n_req ≈ 370 by month
    15–16. The fallback months come from `planning/repro/fcst03_alpha_spending.py`.
  - One author's BCTS and WA DNR segments form one e-process over cluster ids, and authors stay unpooled.
  - BET-FCST-1 names the BCTS + WA DNR lane.
- **Flag 6, done.** There are 17 patch rows in `planning/beads/lead_patches.tsv`, covering BD-031, 039, 040, 041,
  043, 052, 060, 273 and 281.
  - BD-060 gains BD-061 for the pinning test, and BD-281 gains BD-090 and BD-092 for the P5B types and rows.
  - BD-043 and BD-052 cannot depend on WP-03 without a cycle through BD-059:
    - BD-043 leaves 257 and 252 to the ingest closure.
    - The provenance-join half of INV-ENV-2 is left to WP-09 BD-303, which does not yet state that join property.
  - `assemble_beads.py` and `assemble_plan.py --check` are clean.
- **Size.** Duplicated §10 audit text was condensed, so the assembled plan is back under the 1,150,000-byte cap with
  about 460 bytes of margin.
