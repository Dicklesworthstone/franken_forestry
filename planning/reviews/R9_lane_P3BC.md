# R9 lane P3BC report (P3B §17–20, §26; P3C §21–25)

Scope: probe R8 §9.3 rows 9 (§17.4 side of D5), 12 (§16.4 crew and §21.5 fuel strata, D6), 14 (§25.1 side of D8),
18 (§17.5 bridge, D11) and 20 (`BD-474`). Bead files: `planning/beads/patches_R9_P3BC.tsv` (11 rows) and
`planning/beads/beads_R9_P3BC.tsv` (new `BD-895`). Pre-edit copies are in `$BUILD_SSD/tmp/r9_P3BC/pre/`.

**Bytes.** P3B 169,598 → 170,392 (+794). P3C 154,036 → 156,173 (+2,137). Lane net **+2,931 B**, under the +3 KB cap.
The growth is paid for in part by removing restatements whose canonical copy sits elsewhere (rows S1–S6 below).

## 1. Items

| Row | Defect | Fix | Locations | Beads | Net B |
|---|---|---|---|---|---:|
| 20 (`BD-474`) | The bead rejected z0 or d > 1.0 m, but ADR-LIFT-02 says the 1 m cap is fs-atmo's and that `fforest-hazard` writes the log law with d, z0 > 1 m. The windthrow model and the `WindExposureSpec` semantics were deferred to OPEN-RISK-7, whose row covered only the generator. | New §21.5 **Windthrow** text: the ForestGALES roughness method, λ defined from tpa, crown width and crown depth, Raupach 1994 d/h, u*/U_h and z0/h, an explicit "no cap; fs-atmo never called", refusal only on d ≥ h or z0 ≤ 0, the base turning moment, overturning and breakage resistance, the failed-basal-area modifier, and the meaning of every `WindExposureSpec` field. The card values are named and placed under OPEN-RISK-7, whose row now covers the contrast inputs. KILL-RISK-PHYS now says the equations are §21.5's and the input values are OPEN-RISK-7's. `BD-474` is rewritten: it accepts z0, d > 1 m, carries the `raupach_ka` (h=20 m: λ=0.5 gives 13.17/2.18 m, λ=0.25 gives 11.16/2.56 m), admits the input card, and has signed FS-08 fixtures. Its done_when was 854 chars and is now 791. This also fixes the probe's local defect that §21.5 coupled the M3 lane to the M4 `BD-691` action: fuel treatment moved out of the contrast paragraph. | P3C §21.5 (contrast lane, windthrow), §21.9 KILL-RISK-PHYS, §21.10 OPEN-RISK-7 row and register row | `BD-474` (`*`), `BD-380` (gust U producer, D0) | +1,180 (windthrow paragraph and contrast trim) +21 +40 +9 |
| 12 (§21.5, D6) | The §21.5 fuel coupling was prose plus an external citation, with no fuel-stratum state, transition or decay. `ResponseModifier` is keyed by `TreatmentKind`, which has one fuel variant. The six fixtures had no expected result. | New §21.5 **Fuel strata** text (research, `experimental/`, after the M3 exit, imported by no production §21 code). **State:** five strata loads plus years since the last consuming treatment; CBH comes from the §14 list. **Transition:** yearly `x' = x·e^−k + I`. **Decay:** `x_t = x* + (x₀ − x*)e^−kt` (Olson 1963). Also defined: the per-kind scaling `1 − c_K`, the mastication shift, the fuel-break hold, slash from thins under `WastePolicy`, Rothermel plus Van Wagner `I₀` on one declared fire-weather draw, the fuel-break flame-length rule, and the FS-17 fuel card (schema here). The modifier is keyed by both arms' `FuelTreatmentSpec`s and is never a production `ResponseModifier`. New `BD-895` (WP-20, depends on `BD-691` and `BD-499`) builds this and gives every fixture an expected result, with `decay_ka` (x* = 3.858, x₃ = 2.603, 3-year cycle peak 2.492). `BD-691` is scoped to the grammar: its smoke fixture is signed (0 admissible burns in a breaching window), it points to `BD-895` for the rest, and it gains `depends+ BD-499` (PL adds the same edge; depends+ deduplicates). `BD-643` depends on `BD-895`. | P3C §21.5 | `BD-895` (new), `BD-691` (2 substring patches and depends+), `BD-643` depends+ | +1,195 (fuel strata paragraph) |
| 12 (§16.4 crew as an S0 id) | `crew_cap: ResourceId` in §15.4 names an id that sits in the §16.4 block, which moves to K3 at M2. | **Proven needs no P3B/P3C change; the edit is P3A's.** §15.4 and §16.4 are both in `P3A.md` (P3A owns §13–16). The S0 crew id already exists: `ContractorId` is in §12.4, and §17.9 keys crew capacity by it (`crews: Vec<(ContractorId, CrewCapacity)>`). Once §15.4 uses `ContractorId`, `ResourceId` stays a schedule-only id and §16.4 needs no change. The exact text for P3A is in Handoffs. PL's §5.3 row already says "the crew is an S0 id". | — (P3A.md §15.4) | — | 0 |
| 14 (§25.1 side, D8) | §25.1 listed the FA capabilities "At `f32c64a610…`", and `BD-502` verified the manifest at public `f32c64a610…`. That is a re-pin, which conflicts with the `b91345bc` pin, §34.2 and ADR-SUB-11. | §25.1 now says: `BD-502` asserts the `FaCapabilityManifest` at pin `b91345bc` with no re-pin; a move to `f32c64a610…` is a separate GATE-SUB-02 re-pin (§34.2); the listed entries are the expected values, as the review read them. `BD-502`'s patch asserts at the pinned `b91345bc…`, records each ask as read there, keeps the expected values and states the GATE-SUB-02 rule. Its done_when goes from 715 to 793 chars. | P3C §25.1 | `BD-502` (3 substring patches) | −7 (folded with S5) |
| 18 (§17.5, D11) | "Delivered-only, product-mix-bridged 10-K" was defined nowhere and pointed only to external B5:146. | New §17.5 **10-K bridge** bullet. **Inputs:** `BD-907`'s REIT-MACRO-CHECK capture (FMT-SNAP-1) per issuer, fiscal year and Southern segment, the window being fiscal years with a pinned TTPT issue (matching P5B's `BD-907` and §33.8 text); same-year TTPT `S_p`; `FreightCard` haul `H` over the OPEN-WOOD-2 distance band. **Delivered-only selection.** **Product split required**, never imputed. **Weights:** delivered tons. **Haul netting:** `C_top = Σw(R−S)/Σw − H`, an interval. **Miss rule:** fire iff the whole interval lies outside ±25% of the prior at the same weights; fewer than 2 qualifying filing-years records the shortfall and does not fire. KILL-WOOD-2 in §17.13 now cites the bridge instead of restating it. `BD-214` carries the rule and `bridge_ka`: w=(0.4, 0.6), R=($40, $30), S=($25, $10), H∈[$6, $9] gives C_top=[$9, $12]/t; a $10/t prior holds and a $6.50/t prior fires. `BD-195` records the haul band. | P3B §17.5 logging card and new bullet, §17.13 KILL-WOOD-2 | `BD-214`, `BD-195` (D0) | +658 −70 |
| 9 (§17.4 side, D5) | §17.13 said GATE-GROW-COST-01a "owns ≤2.0 µs/stem", which reads as timing the M1 K2 DP at M0. | §17.4 now ends with **Cost**: M0's GATE-GROW-COST-01a (`BD-157`, §14.8) times c_buck and t_table on the X-B2-1 synthetic K1 kernel, never on this DP, which `BD-192` builds in K2 at M1; §14.8's M1 re-timing on this DP (KILL-GROW-COST) owns its cost check. This matches P3A's new §14.8 text (`BD-886` re-times on §17.4's DP at M1). The §17.13 restatement is removed. | P3B §17.4, §17.13 GATE-WOOD-01 | — (`BD-157` and `BD-886` are P3A's) | +256 −50 |
| S1 (sweep) | ADR-RISK-05 restated the Raupach and `WindExposureSpec` contents that are now canonical in §21.5. | Compressed to the decision and reasons, citing §21.5 and ADR-LIFT-02. The citations, the `fs-atmo/src/lib.rs:49,118` evidence and the z0 range are kept. | P3C §21.3 | — | −157 |
| S2 | The FMT-SURF-1 field list was restated in §21.5 Damage; §32.8 is canonical. | Cites FMT-SURF-1; keeps the §14 bark-thickness wiring. The `§32.8 \`WS-CHAR\` surface` string that `r6_P3AC_checks.py` needs is kept. | P3C §21.5 | — | −68 |
| S3 | §21.6 repeated §21.5's "joint draws key on S0 `ScenarioIndexRef`/`ScenarioDrawId`" sentence. | Removed; the §21.5 statement stays. | P3C §21.6 | — | −77 |
| S4 | §25.1 restated the admission fields that §34.2 ADR-FA-05 and the §25.4 `FaPin` define. | Replaced by "Admission is §34.2's over the §25.4 `FaPin`". | P3C §25.1 | — | in −7 above |
| S5 | §25.1 restated ADR-ACCT-10's isolated-conformance and M4+ rule. | Replaced by a pointer to ADR-ACCT-10. | P3C §25.1 | — | −77 |

## 2. D0: requirements added, with their producers

| # | Requirement added (consumer) | Producer, and where it is extended |
|---|---|---|
| 1 | Windthrow input card: crown width law `cw`, gust factor `G`, `f_edge` with edge zone and acclimation period, streamlining, `C_reg` by species and soil (§21.5, `BD-474`) | `BD-474` admits the card (patched). OPEN-RISK-7, owned by the hazard maintainer, due M2 (M3 contrast) with default "no contrast", now covers it (§21.10 row and register). |
| 2 | Wind `IntensityField` read as gust `U` in m/s (§21.5 windthrow; `damage` already reads it) | `BD-380` event set (patched: "Wind events' IntensityField is peak gust U in m/s (OPEN-RISK-7 distance rules)"). |
| 3 | Tree inputs `ht_ft`, `dbh_in`, `tpa`, `cr_pct`, species and `defect` (windthrow; fuel CBH) | Existing: P3A §14.4 `WorldTreeSlab`/`StandView`. No change. |
| 4 | Green stem mass `SW` (stem volume × green density) and green MOR | Existing: §14 taper card (`StemProfileRef.taper`), the §32 P1 `specific_gravity_basic` pack, and the §32 green-strength packs P3a/P3b, already listed as §32 card asks in §21.5 Damage. No change. |
| 5 | FS-17 fuel card: `k`, `I`, `c_K`, `s` and its split, FMC, fuel-break multiple, cover-class FBFM40 parameters (§21.5) | New `BD-895` registers it (cited, `Assumed`). The schema is in §21.5, as §32.5 requires of downstream cards. FBFM40 is the existing LANDFIRE LF 2025 source. |
| 6 | `FuelTreatmentSpec`/`FuelTreatmentKind` in `experimental/` (fuel strata) | `BD-691` (D6; P3A's §15.4 text, see Handoff H1). |
| 7 | A declared fire-weather draw: fuel moistures and midflame wind | `BD-895` declares it per fixture ("on one declared fire-weather draw" in its done_when). |
| 8 | Removed green tons per thin, and `WastePolicy` | Existing: P3A §14 `StepWitness.removals` and §15.4 `WastePolicy` (`BD-180`). No change. |
| 9 | Per-product delivered $/t, tons and sale basis per issuer, fiscal year and Southern segment, for fiscal years with a pinned TTPT issue (§17.5 bridge, `BD-214`) | P5B `BD-907`, an ancestor of `BD-214` through P5's `depends+`. Its done_when and §33.8 text already transcribe "$/t and tons per product with sale basis (§17.5 inputs)" over the same window. |
| 10 | Same-year mean TTPT stumpage `S_p` by product | Existing: §19 TTPT observations (FMT-MKTOBS-1 held by `BD-196`, digests in `BD-229`; both ancestors of `BD-214` through `BD-210`). |
| 11 | `FreightCard` haul `H` | Existing: §17.9 FMT-OFFER-1 (`BD-229` goldens). |
| 12 | The OPEN-WOOD-2 digest's declared mean haul-distance band | `BD-195` records it (patched). |
| 13 | `BD-502` asserts the manifest at `b91345bc` | `BD-502` (patched). §34.2's GATE-SUB-02 re-pin rule is unchanged (P5A). |
| 14 | GATE-GROW-COST-01a times c_buck and t_table on the X-B2-1 synthetic K1 kernel (§17.4 text) | P3A's §14.8 GATE-GROW-COST-01a now states it (`BD-157`), with `BD-886` re-timing on §17.4's DP at M1. |
| 15 | `BD-643` consumes the §21 fuel model | `BD-895` (`depends+` added on `BD-643`). |

## 3. Handoffs

**H1 → P3A (row 12, §15.4 side; D6, D0 for the crew id). Mostly done by P3A.** `P3A.md` at 00:11 has
`crew_cap: ContractorId` (S0, §12.4) and moves the types into `fforest-slice::fuel` (`experimental/`, no `Action`
variant, no FMT-REGIME-1 change). §16.4 needs no change. One item is left. The assembled `BD-691` still begins
"Implement §15.4 FuelTreatmentKind" and never says `experimental/`. Suggested P3A patch: replace `Implement §15.4
FuelTreatmentKind` with `In experimental/ (fforest-slice::fuel), implement §15.4 FuelTreatmentKind`. If P3A patches
`BD-691` with `*`, the replacement must keep my two substitutions: the smoke-limit fixture and "BD-895 owns the §21.5
fuel strata and their five signed fixtures". My `BD-895` and `BD-643` edges also depend on that sentence.

**H2 → P3A (row 9, D5). Done by P3A.** §14.8 GATE-GROW-COST-01a now times (2)–(3) on the X-B2-1 synthetic DP port,
with `BD-886` re-timing on §17.4's DP at M1. P3B §17.4 matches.

**H3 → P5 (row 18). Done by P5.** `BD-907` and §33.8 transcribe "$/t and tons per product with sale basis (§17.5
inputs)" for fiscal years with a pinned TTPT issue. §17.5 and `BD-214` use the same window.

**H4 → lead.**
- My arithmetic and wiring check is `$BUILD_SSD/tmp/r9_P3BC/r9_P3BC_checks.py` (stdlib, 18 checks,
  `drift=0`). It re-derives the Raupach, fuel-decay and bridge KAs. The lane rules let me edit no `planning/repro/`
  file. If you copy it to `planning/repro/r9_P3BC_checks.py`, `verify_all` will run it; it finds the repo root from
  its own path.
- No App. H row and no README interface row is needed: I added no FMT id, registry or interface bead.
- PL's §5.3 program H row already names `BD-895` for the §21.5 fuel strata, so PL needs no handoff.

## 4. Checks

| Check | Result |
|---|---|
| `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r9_P3BC/verify` | **VERIFY: clean** at 00:10 with all my edits in place: 612 beads, 1958 edges, 0 cycles, 0 warnings; every check reported 0. A rerun at 00:16 showed **1 check not clean**, and it comes from another lane. `r6_P3AC_checks.py` drift=1 is "P5 handoff: FS-16/FS-17 cards name the decision they change (§32.5)", which needs `P3A.md.count("§32.5 downstream") >= 2`. P3A is still editing `P3A.md` (mtime 00:16) and has rewritten its §15.4 `fforest-slice::fuel` comment, removing `(§32.5 downstream corpus)`, so the count is now 1. I did not touch P3A's file. Fix for P3A: put `§32.5 downstream` back in that comment, e.g. `FS-17 cards (§32.5 downstream) bind here, §21.5`. Every other check is 0: assemble, `--check`, registers, xrefs, types, ancestry, edges, ownership, other repros; gen_beads shows 615 beads, 1970 edges, 0 cycles, 0 warnings. Between the two runs, check_edges briefly showed 3 layer candidates (BD-058, BD-291, BD-315). None are my beads or sections, and they cleared without my touching anything. |
| `r9_P3BC_checks.py` (scratch) | 18 checks, drift=0 |
| Done_when lengths of touched beads (≤ 800) | BD-195 737, BD-214 754, BD-380 785, BD-474 791 (was 854), BD-502 793, BD-691 660, BD-895 792 |
| Bead patch collisions | None. On my beads: P5 adds only `BD-214 depends+ BD-907`; PL adds `BD-691 depends+ BD-499` (the same edge as mine) and a `*` rewrite of `BD-643`'s done_when; my `BD-643 depends+ BD-895` survives it (depends: BD-635, BD-389, BD-691, BD-895). P3A has no bead file yet. |
| New prose lines > 118 chars | None. Table rows follow the existing table convention. |
| Bytes | P3B +794, P3C +2,137, net +2,931 (cap +3 KB) |

R9 LANE P3BC DONE planning/reviews/R9_lane_P3BC.md
