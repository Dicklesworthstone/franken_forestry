# Round 7 sweep lane — P2 (§7–§12)

Scope: `planning/plan_parts/P2.md` (§7 claims, §8 units and money, §9 spatial support, §10 forecasting, §11 guards
and refusals, §12 ledger), bead files `planning/beads/patches_R7_P2.tsv` (38 patches on 27 beads) and
`planning/beads/beads_R7_P2.tsv` (new BD-770), and one appended row in `planning/tools/check_ownership_allow.tsv`.
Backup: `$BUILD_SSD/tmp/r7_P2/pre/P2.md`. Edit and bead scripts: `$BUILD_SSD/tmp/r7_P2/scripts/`
(`apply.py` applies exact unique replacements and checks the ≤ 118-character and even-backtick rules; `mk_beads.py`
checks each patch's `old` against the pre-P2 bead state). No file was deleted.

Result: every candidate owned by §7–§12 is fixed (1 allowed). **0 remain.** Line numbers below are P2.md lines.

## Candidates fixed

### Verbs (LD7-2: the bead that implements each leaf registers it at that bead's milestone)

| Rule | Subject | How |
|---|---|---|
| `verb.unregistered-family` | `claim *` (show, absence, refclass, support, why, trace, adopt) | §7.6 (290) and §9.6 (746) tag each leaf with its milestone. BD-051 (M0) registers `claim show`, `claim absence`, `claim refclass` and `claim support`. BD-311 (M1) registers `why` and `trace`. BD-401 (M2) registers `adopt` and gains `depends+` BD-393 (fforest-authd). |
| `verb.unregistered-family` | `units *` (show, cards, map, money, time, calendar) | §8.7 is tagged M0 (622). BD-049 registers all six and gains `depends+` BD-037, BD-038 and BD-039 (the M0 kernels behind time, calendar and money). Its title names the §8.7 rows. |
| `verb.unregistered` / `verb.early` | `forecast register\|due\|resolve\|ledger` | The §10.9 table has a When column. BD-289 (M0) registers these four. |
| `verb.unregistered` | `forecast lanes\|monitor\|investigate` | New **BD-770** (WP-08, M1; depends on BD-274, BD-276 and BD-283) implements and registers them. `forecast lanes` gives the ids for BD-285's `score --lane`. BD-299 (WP-08 exit) gains `depends+` BD-770. |

### Registries (LD7-3 schema at the owner section; owner bead title names the path or FMT id)

| Rule | Subject | How |
|---|---|---|
| `registry.schema` | `registries/refclass.toml` (FMT-REFCLASS-1) | §7.4 `RefClassRow` (120). The prose points to it. BD-048 done_when names it. |
| `registry.schema` | FMT-CLAIM-1 | The `Claim` caption names FMT-CLAIM-2, and FMT-CLAIM-1 as its v1 (67). |
| `registry.owner` | FMT-CLAIM-2 | BD-044 title: "FMT-CLAIM-1 and FMT-CLAIM-2 canonical codecs". |
| `registry.owner` | FMT-CAUSAL-1 | BD-046 title. |
| `registry.schema` | FMT-SURVEYLIK-1 | `SurveyLikelihood` caption (82). |
| `registry.owner` | FMT-ROBUST-1 | BD-654 title. |
| `registry.schema`, `registry.owner` | FMT-DISCOUNT-1 | §8.4 `DiscountRecord` and `DiscountBounds` (500). The prose now references them, and the KAT values are kept. BD-653 title and done_when. |
| `registry.schema` | FMT-FCST-1 | The `ForecastRecord` caption names FMT-FCST-2, and FMT-FCST-1 as its v1 (912). |
| `registry.owner` | FMT-FCST-2 | BD-277 title "(FMT-FCST-1, FMT-FCST-2)". The old "FMT-FCST-1/2" spelling matched no id. |
| `registry.schema`, `registry.owner` | FMT-FORECASTER-1 | `ForecasterIdentity` caption (942). BD-065 title. |
| `registry.schema` | FMT-SETTLE-1, FMT-SETTLE-2 | `SettlementReceipt` caption (924): version 2 and version 1. |
| `registry.owner` | FMT-SETTLE-1 | BD-285 title "FMT-SETTLE-2 writer and FMT-SETTLE-1 reader". |
| `registry.schema`, `registry.owner` | FMT-RANKAUDIT-1 | `RankAudit` caption (902). BD-650 title. |
| `registry.schema`, `registry.owner` | FMT-NULL-1 | `NullContract` caption (908). BD-274 title. |
| `registry.schema`, `registry.owner` | FMT-CALCERT-1 | §10.6 `CalibrationCertificate` and `CalibrationMetric` (945), which replace the §10.8 prose key list. BD-283 title and done_when. |
| `registry.schema` | `registries/refusals.toml` | §11.4 `RefusalRow` (1337), which replaces the untyped prose list. BD-040 done_when. |
| `registry.schema`, `registry.owner` | `registries/noclaim_allowlist.toml` | §11.4 `NoClaimTemplate` and `NoClaimPhrase` (1340). §11.5 G-NOCLAIM-1 points to them. BD-052 title. |
| `registry.schema` | FMT-ANCHOR-1 | A byte-layout caption directly above `Anchor` (1497). The §12.4 FMT-ANCHOR-1 prose now references it. |
| `registry.schema` | FMT-RECOVERY-1 | `RecoveryManifest` and `RecoveryReceipt` captions (1501). BD-652 done_when. |
| `registry.schema`, `registry.owner` | `registries/ids.toml` (FMT-IDS-1) | §12.4 `IdRow`, `IdStorage` and `IdGrammar` (1506), which replace the prose list. BD-030 title and done_when. |
| `registry.schema`, `registry.owner` | `registries/kernels.toml` | §12.4 `KernelRow` (1511): Philox word, strongest class, ISA/SIMD/reduction flags and the §27.14 unit cost. PhiloxKey derivation reads `KernelRow.philox`. BD-066 title. Its done_when adds "unlisted kernel or class above its row refuses 220". |

### Layer (LD7-4)

| Rule | Subject | How |
|---|---|---|
| `layer.field` | `MeasurandFamily.Counterfactual.branch: BranchSpec` and `.ModelContrast.branch` | K0 claims now hold `BranchRef` (106–107). It is defined as the Rust newtype `pub struct BranchRef(pub Digest32)` in S0 core::ids (§12.4, 1662), per the lead's note that every type needs a Rust definition. It is the digest of the K2 §22.6 `BranchSpec`, so no harness `DrawKey` enters a claim body (192). BD-046 done_when adds the goldens. |
| `layer.field` | `PeriodId.kind: PeriodKind` (first mention §25.4, P3C) | This closed as part of probe row 2. The §8.4 `fforest-core` Types table lists §25.4 `PeriodId` and `PeriodKind` in `time` (S0), and BD-031 builds them. P3C may also tag `PeriodKind` S0 in §25.4; the two fixes are compatible. |

## Candidates allowed (1)

| Subject | Reason (allow-file row) |
|---|---|
| `registries/units.toml#schema` | LD7-3 typed prose at P2.md:447 (§8.4 FMT-UNITS-1). Every `[[unit]]` and `[[constant]]` field already had a type. This lane typed the two remaining tables, `[[rule_edition]]` and `[[merch_spec]]` (451), so every field in the list is typed. |

## Handed to other lanes

| Candidate | Owner | Status at lane end |
|---|---|---|
| `robot-docs *` (§11.5 first mentions), `explain *` | P4 (§29.5, §29.8) | Cleared. BD-308 and BD-811 register them, so P2 does not register them again. |
| `registries/verbs.toml#schema` | P4 (§29.4; the lead's note said §30/P5, but §29 is in P4.md) | Cleared by P4's typed block. |
| `registries/claim_ceiling.toml#schema` (first mention §11.4) | lead, P7_lead §40.1 | **Open** |
| `registries/measurements.toml#schema` / `#owner` (FMT-MEAS-1) | P3A §14.4. It was listed as P2's, but its first mention and its definition are both in §14. | **Open** |
| Crates `fforest-score`, `fforest-effects`, `fforest-authd`, `fforest-authz` | P4 (§28) | Cleared |
| Crates `fforest-cards`, `fforest-belief` | P3A | Not P2's |

These failures in the final verify run come from other lanes, not from P2 edits:

- **check_ancestry: 2 candidates.** BD-106 and BD-153 now need FMT-ORACLE-1, whose owner is BD-271. The cause is the lead's BD-271 title patch (`patches_R7_LEAD.tsv:11`), plus P5's BD-106 title patch.
- **Cleared on rerun.** One earlier run showed a transient BD-091 → `SpatialSupport` candidate. It came from a P5B §33.4 toml block (P5B.md:273).

## R5 probe rows (VALIDATION_PROBE_R5 §9.2) on the P2 seam

| Row | Status | Evidence |
|---|---|---|
| 2 (P2 seam) | **Closed** | MemberId and RatePathId are in the §12.4 tables, built by BD-030. RuleId is S0 in §14 (P3A). The §8.4 `fforest-core` table lists `LandbaseId` in `ids` (BD-030 done_when), `PeriodId`/`PeriodKind` in `time` (BD-031 done_when) and `Untrusted` in `authz`/BD-030. ADR-LEDGER-01 (1415) numbers the cells as `LedgerCell` 1–8, adds `CELL-OBL` (§23, M2, BD-368), reserves 0 and appends later cells. BD-062 done_when pins these numbers. |
| 3 | **Closed (R6 M12, verified)** | `[[rule_edition]]` and `[[merch_spec]]` are in FMT-UNITS-1, now typed (451). `RuleEditionId`/`MerchSpecId` are "log-scale entries in units.toml" (470), and the M3 protocols.toml link is gone. The `LogRule` marker trait exists (458). BD-035 depends on BD-040. |
| 4 | **Closed** | 111 is pinned: a mantissa that overflows checked i128 at the FA unit's immutable scale, never saturating or wrapping (528). BD-039 gives the same rule. The G-UNIT-2 row (607) separates 106 (rules mixed, or BF used as actual volume) from 109 (a mapping with no card or pinned renderer), consistent with 455 and BD-035. Renderers are already S0 core (316, R6), and §8.7 GATE-UNIT-01 matches BD-054. |
| 7 (P2 seam) | **Closed** | S0 `FiaSlot` (950) holds a keyed BLAKE3 hash of PLOT.CN (the key stays in ingest) plus the predecessor tuple. The roster crosses as a FMT-SNAP-1 snapshot under INV-SUB-1's existing resolver-snapshot row (GATE-FCST-02 text). BD-560 done_when names it and gains `depends+` BD-278, BD-279 and BD-281. The FMT-GATEADD-1 part was cleared by the lead. |
| 14 | **Closed (P2 part)** | BD-289 registers `forecast register` at M0. The `<q>` question (`{source, series, target}`, digest context `FMT-FCST-2/question`) and the `<f>` P-8 JSON §7.4 `Representation` are specified (1143), with BD-289 done_when. The persistence-versus-239 case is covered by the point-mass contract (968–970, R6 M16). The §19.12 M0/flag lag is P3B's. |
| 20 (P2 part) | **Closed (P2 part)** | The BCTS upset-rate baseline registers reference-window frequencies over its frozen `StatusSet`, plus a declared Dirac at normalized price 1, which is not 239 (971). Stream, question and measurand ids, the FMT-DIALECT-1 fixture and BD-421 stay with P5 (§33.9). |
| 21 (P2 part) | **Closed (P2 part)** | A resolver `NotObservable` (coverage mask, e.g. an unflown IDS extent) settles the slot as `Void`: kept in the cohort and never scored as 0 (972). BD-281 done_when says the same. The §33.9 stream specs and fixtures stay with P5. |
| 23 (P2 part) | **Closed (P2 part)** | `LandbaseId` gets its S0 WP-01 owner (BD-030) through the §8.4 table. The `RightsBundle.rights: FootprintRef` layer candidate is no longer reported, and the rest belongs to P3C. |

## Sweep fixes beyond the checker

- OPEN-LEDGER-2's register row now carries the default given in §12.6 (1733): a 24 h byte RPO and 1 d RTO drill, at M0.
- §10.9's verbs table gained a When column, so the M1 leaves (`score`, `lanes`, `monitor` and `investigate`) are no longer read as M0.

## Checks

Final run: `$BUILD_SSD/tmp/r7_P2/verify/`.

| Check | Result |
|---|---|
| assemble `--out` / `--check`, gen_registers | problems=0 |
| check_xrefs | 0 problems |
| repro scripts (r4–r6, Appendix D) | all 19 print `drift=0`. This lane derives no new numbers. The cell numbers are a design assignment, and the RPO/RTO values are copied from §12.6. |
| check_types | 0 undefined (3,066 defined). `BranchRef` is now a Rust newtype. |
| gen_beads | 593 beads, 1,847 edges, 0 cycles, 0 warnings |
| check_ancestry | 2, both from the lead's BD-271 title (see above). P2 edits add 0. An earlier BD-037/BD-653 pair caused by my KernelRow `WorkBudget` field and a `§8.4` BD-653 title was fixed in-lane. |
| check_edges | 0 |
| check_ownership | 64 for the whole plan, other lanes still landing. **0 owned by §7–§12.** |
| Editing | Every touched done_when is ≤ 800 characters (max 798, BD-401). P2.md has no line over 118 characters, no backtick span is split, and the claim labels are kept. |

## Net bytes

| File | Delta |
|---|---:|
| `plan_parts/P2.md` (prose) | **+4,188 B** of +12,000 (162,491 → 166,679) |
| `beads/patches_R7_P2.tsv` (new; 38 patches on 27 beads) | 7,708 B, bead source |
| `beads/beads_R7_P2.tsv` (new; BD-770) | 686 B, bead source |
| `tools/check_ownership_allow.tsv` | +1 row |
