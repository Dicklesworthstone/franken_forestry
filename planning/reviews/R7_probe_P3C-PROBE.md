# R7 probe-row closure — P3C-PROBE (`planning/plan_parts/P3C.md`, rows 18 and 24)

Scope: open R5 validation probe (`planning/reviews/VALIDATION_PROBE_R5.md` §4, §5, §7.3, §9.2) rows **18**
(`BD-385`) and **24** (`BD-489`) in `planning/plan_parts/P3C.md`.

Edited files:
- `planning/plan_parts/P3C.md` (146,683 → 150,661 B, net **+3,978 B**; backup in
  `$BUILD_SSD/tmp/r7_P3C-PROBE/pre/P3C.md`)
- `planning/beads/patches_R7_P3C-PROBE.tsv` (5 patch rows: `BD-380`, `BD-385`, `BD-580`, `BD-489`, `BD-805`;
  no new bead needed; all touched `done_when` ≤ 800 chars: 669, 741, 355, 791, 565)
- `planning/repro/r6_P3AC_checks.py` (appended `checks_r7_p3c_probe()`; backup in
  `$BUILD_SSD/tmp/r7_P3C-PROBE/pre/r6_P3AC_checks.py`)

Edit scripts live under `$BUILD_SSD/tmp/r7_P3C-PROBE/` (`apply_p3c_probe.py`, `append_repro.py`).
No file was deleted, no allow row was added, and every modified line in `P3C.md` is ≤ 118 chars with 0 split
backtick spans.

## Probe rows closed

| Row (bead) | Defect as found (R5 probe §4/§5/§9.2) | Current status before edit | Fix | Locations (`P3C.md`) | Beads | Net bytes |
|---|---|---|---|---|---|---:|
| **18** (`BD-385`, `GATE-RISK-ABS-01`, §21) | (1) 0 lawful A2 positive-update negative controls blocking always-`not_observable`/always-`122`; (2) 0 registered Philox IID generator & strata for ≥ 200 cells; (3) `EventSetManifest.held_out` (`LineageKey`) fails re-encoding (`DisturbanceEvent` lacks lineage/digest) and 0 refusal code in §21.7 for `INV-RISK-1`; (4) `"Scope cap attribution to selected support"` has 0 prose hits; (5) 0 beads unlock `fforest-hazard` / `CONTRACT.md`; (local) `ClaimType` unstated. | **(5) already closed** by R7 P3AC sweep (`BD-800` unlocks `fforest-hazard` + `layers.toml` + `CONTRACT.md`, `BD-380 → BD-800`, §21.1 names `BD-800`). **(1)–(4) and local `ClaimType` still open** (R6 FS-07 added continuous `q=0.5` prose to `BD-385`, but no counted control arm, Philox strata, re-encoding content digest, `INV-RISK-1` refusal code, bound-scope prose or `ClaimType`). | Added `EventSetManifest.held_out_content_digests`, `DisturbanceEvent.{lineage, content_digest}` (`derive_key("FMT-EVENTSET-1/event-content")` over P-8 `[kind, atoms, measurand, valid, region]`), `check_confirmation_lineage` refusing P4 `FFOREST-REF-619` (exit 3), and the `P4 619` row in §21.7. Pinned `GATE-RISK-ABS-01` battery in §21.9: primary `ClaimType::KnownAnswer` (`INV-RISK-1` scan as required measurement predicate, §35.1), Philox `SeedRoot` `"GATE-RISK-ABS-01/v1"`, 200 IID guard cells (4×50: outside extent, outside season, 25 A0 + 25 A1, 25 low-`q` A2 + 25 expired/low-cov A2; 0/200 → CP 95% 1.487% < 1.5%), 20/20 IID lawful A2 negative controls (exact `FMT-SURVEYLIK-1` + `OccupancyTransition` posterior & clearance; CP 95% 13.911% < 13.92%, blocking trivial always-`NotObservable`/`122`), fixed FS-07 KAs + 3/3 planted `619` leaks (raw `Backbone`, `LineageKey`, re-encoded `content_digest`) + 1 clean draw, and explicit App. D.6 bound-scope rule replacing cryptic `"Scope cap attribution"`. Synced `PART-REGISTERS` (`FMT-EVENTSET-1`, `GATE-RISK-ABS-01`, `OPEN-RISK-2`). | §21.6 L172–190, L232–233; §21.7 L245–249, L271; §21.8 L278; §21.9 L300, L304–322; `PART-REGISTERS` L1582, L1585, L1591 | `BD-380`, `BD-385`, `BD-580` (`patches_R7_P3C-PROBE.tsv`); `BD-800` (existing R7 P3AC unlock) | +3,043 B |
| **24** (`BD-489`, contractors & M3 work orders, §24) | (1) `RxId(Digest32)` has 0 prescription struct, `required_certs` field or `FMT-*` CAS schema for `(+ rx extras)`; (2a) `workorder prepare` omits `--window`, `--measurand`, `--destinations`, `--bucking` tested by `e2e/field_contractors.sh`; (2b) 0 beads register `fforest field *` in `verbs.toml`; (local) `Contractor.contractor_id` comment `ContractorId(principal.0)` mixes `Digest32`/`String`. | **(2b) already closed** by R7 P3AC sweep (`BD-805` registers all 5 §24.6 `fforest field *` rows in `registries/verbs.toml` at M3; `BD-489` title owns `FMT-CONTRACTOR-1`). **(1), (2a) and local `ContractorId` comment still open.** | Defined `FieldPrescription { unit, regime, treatment, smz, maps, required_certs }` persisted immutably in CAS as P-8 JSON under `FMT-CONTRACTOR-1` and addressed by `RxId(derive_key("FMT-CONTRACTOR-1/rx"))`. Fixed `Contractor.contractor_id` comment to `ContractorId(hex_lower(principal))` (64 lowercase hex chars of `PrincipalId`, §12.4). Expanded `fforest field workorder prepare` in §24.6 with all 8 flags (`--unit`, `--rx`, `--contractor`, `--volume`, `--window`, `--measurand`, `--bucking`, `--destinations`), CAS `FieldPrescription` lookup + `rx.unit == U` check (else P2 `110/2`) populating `WorkOrder.{smz, maps}`, `release_window` containment in `Contractor.capacity_window`, `rx.required_certs` enforcement, and `SafetyProgram` pass/refusal cases in `e2e/field_contractors.sh`. Synced `PART-REGISTERS` (`FMT-CONTRACTOR-1`) and `BD-489`/`BD-805`. | §24.4 L931–940, L957; §24.6 L1003–1015; `PART-REGISTERS` L1690 | `BD-489`, `BD-805` (`patches_R7_P3C-PROBE.tsv`); `BD-581` (M2 unlock) | +935 B |
| **Total** | | | **2 of 2 rows closed** | `planning/plan_parts/P3C.md` | 5 patch rows, 0 new beads | **+3,978 B** |

## Checks

Final verification command:
`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r7_P3C-PROBE/verify`

| Check | Result |
|---|---|
| `assemble --out` / `assemble --check` | `problems=0` / `problems=0` |
| `gen_registers` | `problems=0` |
| `check_xrefs` | `xref problems=0 (refs=0 ids=0 verbs=0 uncited=0)` |
| All repro scripts (r4–r6, `appendix_d.py`) | `drift=0`. `r6_P3AC_checks.py` (`checks_r7_p3c_probe`) adds 9 checks: CP 95% `0/200` (1.4867% < 1.5%) and `0/20` (13.9108% < 13.92%), 4×50 strata, seeded `"GATE-RISK-ABS-01/v1"` simulation (0/200 guard misses, 20/20 lawful A2 pass, trivial 0/20), re-encoding `content_digest` → `619` vs clean draw, 64-hex `ContractorId`, `workorder prepare` verdicts (0, 110, 414 × 4), and `P3C.md`/bead wiring |
| `check_types` | `defined=3078 used=2560 undefined=0 (in beads 0; in code 0)` |
| `gen_beads` | `exit 0; 602 beads, 1900 edges, 0 cycles; warnings 0` |
| `check_ancestry` | `candidates=0 on 0 beads; ambiguous owners=0` |
| `check_edges` | `candidates=0 (cite 0, ref 0, layer 0)` |
| `check_ownership` (`REQUIRED_OWNERSHIP = True`) | `candidates=0 (crate 0, verb 0, registry 0, layer 0)` |
| **VERIFY** | **`clean`** |
