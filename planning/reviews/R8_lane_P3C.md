# R8 lane P3C: report (2026-11-28)

File edited: `plan_parts/P3C.md`, 150,661 → 153,467 B (**+2,806 B**, under the +4 KB cap). Bead files:
`beads/patches_R8_P3C.tsv` (29 rows) and `beads/beads_R8_P3C.tsv` (one new bead, `BD-860`; 861–864 unused). No new
numbers: the §631 figures are already in `repro/r4_p3c_checks.py` (KA-ACCT-3/4 block), so `repro/r6_P3AC_checks.py`
is unchanged. The backups are `$BUILD_SSD/tmp/r8_P3C/pre/{P3C.md,r6_P3AC_checks.py}`. Every edit was an
exact Python replacement that asserted its old text occurs once and kept lines ≤ 118 with whole backtick spans
(`$BUILD_SSD/tmp/r8_P3C/edit_p3c.py`, `edit2.py`–`edit5.py`; beads: `make_beads.py`). Part line numbers below
are in the current `P3C.md`.

## Items

| # | Item | Defect | Fix | Locations | Beads | Net B |
|---|---|---|---|---|---|---|
| 10 | BD-805 order (D5) | `BD-805`, which registers `fforest field *`, depended on `BD-487`/`488`/`489`, so their e2e ran before the generated CLI knew the verbs (322) | `BD-805` now depends only on `BD-329` (WP-09 exit) and `BD-419` (WP-12 exit, which carries the `BD-581` fforest-field M2 unlock). FMT-VERBS-1 rows carry string schema ids, so registration needs no kernel output. `BD-487`, `488` and `489` depend on `BD-805`, and its done_when names the kernel that runs each row. §24.6 says registration comes first. | P3C:1030–1032 (§24.6) | `BD-805` depends−/depends+/done_when (646 ch); `BD-487`, `BD-488`, `BD-489` depends+ `BD-805` | +122 |
| 10 | BD-806 order (D5) | `BD-806` (`fforest acct *`) depended on `BD-502`/`504`/`509`/`511`/`512`/`514`/`515`/`516` | `BD-806` now depends only on `BD-329` and `BD-501`, the same-WP bead that unlocks `fforest-acctpack`/`fforest-fa-bridge` with their types. The eight kernel beads depend on `BD-806`, and its done_when maps each row to its kernel. §25.6 says registration comes first. | P3C:1505–1506 (§25.6) | `BD-806` depends−/depends+/done_when (784 ch); `BD-502`, `504`, `509`, `511`, `512`, `514`, `515`, `516` depends+ `BD-806` | +93 |
| 10 | Sweep: BD-804, same class | `BD-804` (§21.8 M3 risk `contrast`/`insurance`/`transmission` rows) depended on its kernels `BD-474`/`BD-475` | `BD-804` now depends only on `BD-329` and `BD-389` (WP-11 exit, which carries the `BD-800` hazard unlock and the `BD-380` §21.6 types). `BD-474` and `BD-475` depend on it. The other P3C registration beads already conform: `BD-580` (`BD-329`, `BD-380`) and `BD-803` (`BD-329`, `BD-368`, `BD-382`, `BD-802`, which build types and run no verbs) are unchanged. | P3C:288 (§21.8) | `BD-804` depends−/depends+/done_when (481 ch); `BD-474`, `BD-475` depends+ `BD-804` | +44 |
| 18 | `check_bundle` atom resolver (BD-484/BD-481) | `FootprintRef.atoms` is a `Digest32`, and K2 may not do fs/CAS I/O (INV-CX-1). So `check_bundle(bundle, matrix, mode)` could not intersect atom sets. | New S0-free K2 input `ResolvedFootprints { landbase, atoms: BTreeMap<Digest32, Vec<(CellId, u16, u32)>> }`. The tuple keeps §13.4 `CoverageAtom`'s `area_cm2` beside the probe's `(CellId, u16)`. The §22.8 handler resolves each digest through the K0 `LandbaseView`. A landbase mismatch is 119, and an unresolved digest leaves its pairs `Unknown`. `check_bundle(bundle, resolved, matrix, mode)`. §22.5 reads atom sets from it. §22.6 now has an explicit K2 home comment (`fforest-carbon`, M3, `BD-481`). P3A §13.4 is untouched. | P3C:497–499 (§22.5), 547, 557–562 (§22.6) | `BD-481` done_when (758 ch); `BD-484` done_when (538 ch) | +650 |
| 18 | Local: S0 rights DTOs unowned (probe §4 BD-484, §7.4 item 3) | `RightsBundle`, `RightKind`, `IncomeClass` and `IncomeStream` are S0 but had no M0–M2 builder | `BD-700` (WP-01, M0) builds them, as it already does the §26.8 QoE DTOs. The §22.6 comment names `BD-700`. | P3C:539 | `BD-700` done_when (612 ch) | +14 |
| 18 | Local: GATE-CARB-03 IID battery gave counts only | The generator had no draw rule | The IID generator now states its space. There is one synthetic `LandbaseId` and two rights per bundle, delivered as `ResolvedFootprints`. A positive is a uniformly drawn `Exclude` or unlisted non-Timber pair that shares ≥ 1 atom over an overlapping `TimeInterval`. A control is a `Coexist`/`Constrain` pair, or any pair with disjoint atoms or intervals. Counts and CP bounds are unchanged (5.82%, 13.92%). | P3C:611–617 (§22.9) | `BD-484` (text unchanged) | +330 |
| 19 | QoE classes (BD-516/BD-518), **fixed differently** | (1) Class 5 was "`Diagnostic`/`PolicyBreach` per rule", but `[[rule_edition]]` has no such field. (2) Indeterminate was "never a flag" while `classes` reads "empty = clear". (3) The class 4/7/8/9 inputs were prose. | The probe's fix edits P3B §26.8 (`[[rule_edition]]` field, new `QoeCheckReport` slot), which is not my file. These P3C-only fixes match §26.8/§26.9 as written. (1) Class 5 now has a deterministic severity on existing `CashBridge` fields: `PolicyBreach` (198) if `paid_distributions > dist_cash − wc_change` (the payout needs the one-off release), else `Diagnostic`. The trigger is unchanged: 25% of `ocf`, below the 60-month mean − 1 sample SD. (2) An `Indeterminate` check is one non-refusing flag, so empty means clear. Its kind is `ModelUnknown` when present inputs are undecidable and `EvidenceFailure` when an input or witness is missing or mismatched, and its `metric` cites the input. These are existing `QoeFindingKind` variants, already used for Indeterminate in §26.9 G-QOE-1. (3) New §25.4 types: `SpendActual` (classes 4, 9; FA certificate via `BD-506`), `EbitdaAttribution` (class 7), `EarningsBasis` + `MillSpreadSeries.valued_on` (class 8) and `PriceIndexSeries` (class 5). | P3C:1240–1256 (§25.3), 1307–1318 (§25.4) | `BD-516` done_when (790 ch); `BD-518` done_when (790 ch) | +914 |
| 20 | Borderline ADRs (D6) | 4 P3C ADRs had rejected alternatives without a reason clause | One short reason per rejection. **ADR-RISK-05:** clamping `fs-atmo` biases every thinning contrast, and height-only ratios leave `d`/`z0` unchanged under thinning from below. Both are new; R5 rejected a different item. **ADR-RISK-06:** "no polygon" read as clean is restored from R5. Discarding `q < 0.5` surveys and heuristic decay get new reasons. **ADR-OBL-02:** the expected-fine relaxation is restored from R5 (H-B6-F). Excluding lawful compliance costs gets a new reason. **ADR-FIELD-04:** deterministic joins are restored from R5. Categorical origin weights used as blend allocations get a new reason. A screen of every P3C ADR (`adr_rej.py`) found no other bare rejection. | P3C:53–76, 680–689, 908–921 | — | +454 |
| §7.4 | §631 kernel owner for BD-513 | KA-ACCT-3/4 were specified, but only gate bead `BD-513` tested them, and no bead built §631(a)/(b) | New §25.4 signatures `gain_631a(e, unit)` → (gain, cost of cut timber) and `gain_631b(e, date, realized, unit)` → gain. They are exact until rendering, refuse 508 (no adopted election) and 513 (holding, right, purpose or date), and carry a `BD-860` home comment. New bead `BD-860` (WP-16, M4) reproduces the r4 KA-ACCT-3/4 figures: $109,714.29 gain, $224,000 cost, $16,000 ordinary, $30,000 §631(b), and 508/513/509 refusals with the disposal-date cases. | P3C:1292–1296 (§25.4) | `BD-860` new (deps `BD-509`, `510`, `511`; 722 ch); `BD-513` depends+ `BD-860`; `BD-529` (M4 exit) depends+ `BD-860` | +473 |
| `verb.order` | `acct bridge` (BD-515), `acct qoe` (BD-516) | Both beads named their keys while the registering bead `BD-806` was not an ancestor | Closed by the BD-806 inversion above: `BD-806` is now an ancestor of `BD-515` and `BD-516`. `check_ownership` no longer lists either (lane baseline 7 → 1; the remaining candidate is P3A's). | — | (see BD-806 row) | 0 |
| Size | Duplicated restatements | §24.6 `workorder prepare` restated §24.4/§12.4 (CAS P-8 `RxId` derivation, `derive_key`, `contractor_id` hex binding). §25.3 restated the refusal policy that §26.8/§26.9 hold. | §24.6 now reads "prepares a §24.4 `WorkOrder`, resolving `R` to its CAS `FieldPrescription`, checking `rx.unit == U` (else P2 110/2) and populating `WorkOrder.{smz, maps}`". The removed facts stay canonical in the §24.4 comments and §12.4. In §25.3, one sentence keeps the `FFOREST-REF-198` scope and points to `G-QOE-1`. No requirement, number or fixture was cut. | P3C:1018–1020, 1238–1240 | — | −288 |
| | **Total** | | | | | **+2,806** |

Not in my rows, left for probe R8: probe §4 also notes for `BD-489` that no verb sets `Contractor.capacity`,
`capacity_window` or `data_terms` (§24.4). `contractor verify` writes only `CertRecord`s. Closing it needs new
contractor flags or a new verb, which is a design choice outside row 10, so it is unchanged.

## Handoffs

1. **Lead, README interface rows: none needed.** Every new cross-WP edge targets an exit bead: `BD-804 → BD-389`
   (WP-11 exit), `BD-805 → BD-419` (WP-12 exit) and `BD-804`/`805`/`806 → BD-329` (WP-09 exit). `BD-806 → BD-501` and
   `BD-860 → BD-509`/`510`/`511`/`BD-513`/`BD-529` are within WP-16.
2. **Lead, App. H: no row needed.** P3C added no format, registry or refusal code. `ResolvedFootprints`, the QoE input
   types and the §631 signatures are DESIGN types in §22.6/§25.4.
3. **P3B, §26.8 (no edit required).** Row 19 is fixed on the P3C side to match your existing text: an `Indeterminate`
   check is a `ModelUnknown`/`EvidenceFailure` `QoeFlag`, so `classes` "empty = clear" now holds. `[[rule_edition]]` and
   `QoeCheckReport` are unchanged, because class 5 severity is a deterministic rule on `CashBridge` fields pinned by
   `rules_version`. Optionally, the `classes` comment could read
   `/* index = class − 1; empty = clear; Indeterminate is a ModelUnknown/EvidenceFailure flag */`.
4. **P5 (your handoff 4, §21 ingest crossing), lead decision.** §21 names its sources (App. E.2–E.5) and pins them by
   `SourcePin { source, snapshot }`, but it does not say whether the event-set compiler runs in ingest or main. So I
   did not cite a crossing format, which would decide that. If the lead rules that main reads only quarantine output,
   the §21 "Sources" sentence should end: "each reaches main only as `FMT-DATASRC-1` quarantine output, which
   `SourcePin.snapshot` pins, with footprints on `FMT-LB-1` atoms (INV-SUB-1)". If the compiler runs in ingest,
   `FMT-EVENTSET-1` needs its own INV-SUB-1 row (P5A).

## Checks

`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r8_P3C/verify` (final run after this
report; output `$BUILD_SSD/tmp/r8_P3C/verify_all.out`). The baseline is the lane-start ownership report
`$BUILD_SSD/tmp/r8_P3C/own.md`.

| Check | Lane start | After | Owner of any failure |
|---|---|---|---|
| assemble --out / --check | — | problems=0 | — |
| gen_registers | — | problems=0 | — |
| check_xrefs | — | problems=3 (ids=3: `FMT-FIAPAIR-1` no register row, cited at P5A:112, P5B:228, P5B:500) | **P3A** (D3: defines `FMT-FIAPAIR-1` in §14.4); not P3C |
| repro r4–r8 + appendix_d | drift=0 | drift=0 (21 scripts, incl. `r4_p3c_checks.py`, `r5_C_checks.py`, `r6_P3AC_checks.py`) | — |
| check_types | undefined=0 | undefined=0 (defined 3,114) | — |
| gen_beads | 604 beads | 605 beads, 1,928 edges, 0 cycles, 0 warnings | — |
| check_ancestry | 0 | 0 (a transient `BD-091 ExactQty` from P5's §33.4 cleared with P5's allow row) | — |
| check_edges | 0 | 0 (cite 0, ref 0, layer 0) | — |
| check_ownership | 7 (`verb.order` 7; P3C's: `acct bridge`/BD-515, `acct qoe`/BD-516) | 1 (`verb.order`: `schedule check#order:BD-361`) | **P3A** (schedule check, BD-364/BD-361). P3C's two are closed; P3B's `plan status` closed during the lane. |
| VERIFY | not clean | 2 not clean (check_xrefs, check_ownership), both owned by P3A | — |

Own checks:

- **Lines.** 65 added lines, none over 118 characters and none with an odd backtick count. The only over-118 lines in
  `P3C.md` are 4 pre-existing table rows.
- **Labels and lengths.** Claim labels: 26 before, 26 after. Every patched or new done_when is ≤ 800; the longest is
  `BD-516`/`BD-518` at 790.
- **Graph.** All new edges are acyclic, and milestones are as intended: `BD-804`/`805` at M3, `BD-806`/`860` at M4.
- **Cross-lane overlap.** No other lane's R8 patch file touches a P3C bead.
