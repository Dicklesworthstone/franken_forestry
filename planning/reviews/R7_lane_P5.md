# R7 sweep lane — P5 (§30–§34, App. E, App. F) (2026-11-28)

Scope (R7_RULES §4): `P5A.md` (§30, §31, §32, §34) and `P5B.md` (§33, App. E, App. F). Beads:
`planning/beads/patches_R7_P5.tsv` (12 rows) and `planning/beads/beads_R7_P5.tsv` (BD-820). Backups:
`$BUILD_SSD/tmp/r7_P5/pre/`. Ownership was decided by section (R7_SWEEP_LANE step 2), not by first mention.
Allow rows added: none.

## 1. Candidates fixed (21)

| Rule | Subject | How (plan + bead) |
|---|---|---|
| `crate.unlock`, `crate.contract` | `fforest-simbridge` | New BD-820 (WP-14; deps BD-463, BD-454, M3 closer BD-499): GATE-FSIM-01 run and record at M4 at the earliest. On a pass plus a signed §31.8 amendment it unlocks the crate (allowlist row, `fforest-simbridge/CONTRACT.md`, §31.5 E row); a fail keeps it locked. Optional: no milestone exit waits on it. GATE-FSIM-01 had no bead before. |
| `crate.layer` | `fforest-slice` | §31.5 new row `U research` (experimental workspace, ADR-TRACK-01, BD-601; no `fforest` verbs; may depend on E, S1, K, S0 one way). §31.4 atlas gains an `experimental` row. BD-601 already writes the CONTRACT.md and this row (lead). |
| `crate.contract` | `fforest-fsim-worker` | BD-463 (its unlock bead) now writes the M2 allowlist row and `worker-fsim/fforest-fsim-worker/CONTRACT.md` (§31.6). Being its own workspace, it stays exempt from §31.5 rows. |
| `registry.schema`, `registry.owner` | `registries/distribution_targets.toml` (FMT-DISTTGT-1) | §30.7 typed `toml` block; BD-015 title names FMT-DISTTGT-1 |
| `registry.schema` | `registries/layers.toml` (FMT-LAYER-1) | §31.5 typed `[[module]]`/`[[edge]]` block (layer enum spelled out) |
| `registry.schema` | `registries/lifts.toml` (FMT-LIFT-1) | §31.7 typed block. Real defect fixed: one `path`/`blob` string could not hold the multi-file lifts L-02 (5 files), L-04 (3) and L-07 (2), so each origin file is now a `[[lift.file]]` row with its own blob, edits and excluded ranges. `rev`/`blob` are full `GitObjectId`s (P-10). |
| `registry.schema` | `registries/card_conventions.toml` (FMT-CARDCONV-1) | §32.10 `CardConvention { pack, axis, basis: CardBasis, citation }`; §32.5 cites it |
| `registry.schema` | `registries/upstream_asks.toml` (FMT-ASK-1) | §34.4 typed block (status enum; `sent` required from Sent on, `landed_rev` when Landed) |
| `registry.schema` | `registries/dialects.toml` (FMT-DIALECT-1) | §33.4 typed `[[dialect]]`/`[[dialect.column]]` block: container enum, CRS/IANA zone rules, absence tokens, and a column `role` (qty/id/time/text/pii) replacing the untyped "PII strip roles". qty columns carry QuantityKind, MethodEditionId, MeasUnit id, BasisTag and support tag. |
| `registry.schema`, `registry.owner` | `registries/m0_week1_mirror.toml` (FMT-MIRROR-WEEK1-1) | §33.8 typed block; BD-115 title names the id |
| `registry.schema`, `registry.owner` | `registries/mill_events.toml` (FMT-MILLEVT-1) | §33.8 step 2 typed block; `supersedes` (Sha256) and `end_date` gained types. BD-105 title names the id (BD-092, which only registers 272, is its ancestor). |
| `registry.schema`, `registry.owner` | `registries/mirror_identity.toml` (FMT-MIRROR-ID-1) | §33.7 typed block; BD-098 title names the id |
| `registry.schema` | `registries/resolvers.toml` (FMT-RESOLVER-1) | `ResolverSourceSpec` (§33.4) is tagged as the row. Real defect fixed: the §33.7 prose named wire keys `lag_min_days`/`lag_max_days` while the struct (and P2 §10, `expected_lag_days.1`) used `expected_lag_days`; the prose now matches the struct. |
| `registry.schema` | FMT-NOTICE-1 | §33.4 `NoticeBundle`/`NoticeLine`. The prose JSON map promised licence URL and terms digest, but `NoticeEntry` had neither. |
| `registry.schema`, `registry.owner` | FMT-ORALIC-1 | App. F.1 typed block for the OPEN decision block, `oracle-sbom.toml` `[[component]]` (disposition `held`/`cleared`) and `fvs-linux-build.toml` `[[build]]`; BD-106 title names the id |

Side fixes from the checkers:
- My dialect block named a type the section-wide ancestry heuristic read as used by BD-091 (the workspace skeleton). I reworded the comment and added no false edge; BD-097, the real user, already reaches BD-043.
- The lead's R7 BD-271 title patch turned BD-106's negative "no … FMT-ORACLE-1 dependency" into a use. I reworded BD-106 without the id.

Not P5-owned, verified: `registries/verbs.toml` (FMT-VERBS-1) already has a fully typed `toml` schema at §29.4 (P4), and `registries/refusals.toml` has the typed `RefusalRow` at §11.4 (P2); neither is a candidate. §30 defines only the `substrate *` and `data exchange promote` verbs (registered). `triage`, `next`, `capabilities` and `robot-docs` are §29.5 (P4), `doctor` is §28 (P4) and `explain` is §11/BD-811. `fforest-slice brief` is a research binary, not a verb.

## 2. Candidates handed to other lanes (current run: 49, none in §30–§34 or App. E/F)

| Lane | Candidates |
|---|---|
| P3A (§13–§16) | `fforest-belief#contract`, `fforest-cards#contract` (first user BD-150, WP-05; the M2 split of `growth::cards` could also live beside BD-449 in WP-14 if P3A prefers); FMT-LB-1, FMT-BELIEF-1, `registries/measurements.toml` schema/owner; `schedule *`; layer rows `FiaPairCorpus.evalids`, `FiaPairTree.species`, `BcPlotPairTree.species` (§14.4 types; §33.8 only crosses them); `Evidence.ScaleTicket.lot` (§14) |
| P3B (§17–§20, §26) | `fforest-mill#contract`, `fforest-capital#contract`; `woodflow *`, `mill *`, `value *`, `decision card/inspect/kpi/voi`, `plan check/diff/draft/list/packet/show/status`; FMT-OFFER-1, FMT-LOT-1, FMT-MKTOBS-1, FMT-DECCARD-1 owners |
| P3C (§21–§25) | `fforest-hazard#unlock/#contract` (first use BD-680, WP-17; WP-11 note lists the hazard unlock); `fforest-obligations#unlock/#contract` (no user bead; WP-11); `fforest-carbon#contract` (BD-476); `risk contrast/insurance/transmission#early` (BD-580); `obligations *`, `field *`, `acct *`; `rights_compat.toml` schema/owner; FMT-CONTRACTOR-1, FMT-FAKEY-1, FMT-CASHBRIDGE-1 owners; `RightsBundle.rights: FootprintRef`; §24 `ImportReport` projection of the extended `QuarantineReport` (probe row 5) |
| P4 (§27–§29) | `doctor#late` |
| P2 (§7–§12) | probe rows 20/21: BCTS upset-rate baseline, question and measurand ids, `LossSpan`; `SlotState` has no `NotObservable` for unflown IDS (§10.6) |
| Lead | BD-820 sits under no milestone closer (optional, GATE-FSIM-01 is "M4 at the earliest"). Add BD-529 `depends+ BD-820` only if M4 should record the GATE-FSIM-01 verdict (UA-FSIM-12 is "needed M4" in §34.4). App. H.1/H.2 already cite the owning sections and need no change. |

## 3. R5 probe rows (VALIDATION_PROBE_R5 §9.2) routed to P5

| Row | Disposition |
|---|---|
| 1 (P5A, BD-015) | Closed. §30.7 adds `approval_path` and `restricted_party` to FMT-DISTTGT-1. `--artifact` is one tar or zip archive whose root `LICENSE` lines 12–62 must hash to the rider SHA-256. Restricted Party is the owner's recorded finding (xtask screens no names). BD-015 done_when matches. |
| 5 (P5B, BD-097) | Closed on the P5 side: typed FMT-DIALECT-1 schema; `QuarantineReport` gains vendor, version, `input_sha256`, caps and notices; BD-097 `depends+` BD-094, BD-095. The §24 `ImportReport` projection goes to P3C. No `derive_key` is needed: dialects.toml is a registry, not a CAS-keyed payload. |
| 7 (P5A part) | Already addressed: INV-SUB-1's FMT-SNAP-1 resolver row carries the FIA roster (§10, plan:1681). The rest belongs to P4/P2/lead per R7_RULES §2. |
| 16 (P5A, BD-447) | Closed. `[[analogue]]` gains `unlock`, so citations are checked from the target's milestone (A-02 at the M2 hazard unlock; A-05 `none`). A-05 now cites OPEN-GROW-7 (OPEN-B2-7 does not exist). BD-447 matches. |
| 17 (P5A part) | No P5 text remains. The hazard/obligations unlocks and BD-580's early M3 verbs are P3C's (listed above). |
| 20, 21 (P5B part) | Partly closed: FMT-DIALECT-1 schema; resolver stream ids in the §33.9 table (`wa.dnr.auction`, `bc.bcts.auction`, `us.landfire.dist`, `ca.nbac.burned`, `us.mtbs.burned`, `us.ids.extent`); BD-425 and BD-430 `depends+` BD-421. The baseline, question/measurand ids and `SlotState` parts go to P2. |
| 29 (P5A) | Closed: a reason clause beside each bare label in ADR-SUB-02, ADR-LIFT-01, ADR-LIFT-03, ADR-FSIM-01, -02, -05 and -06. |

## 4. Checks

| Check | Result |
|---|---|
| `verify_all.py --out-dir $BUILD_SSD/tmp/r7_P5/verify` | **VERIFY: clean**. assemble/check/registers problems=0; xrefs 0; every repro drift=0; types undefined=0; gen_beads 593 beads, 1,852 edges, 0 cycles, 0 warnings; ancestry 0; edges 0 |
| `check_ownership.py` | 49 candidates in the whole plan (121 at lane start, with other lanes working in parallel); **0 in §30–§34 or App. E/F** |
| Bead staging | every patch set assembled in a scratch copy (`sim1`–`sim3`) before the live run |
| Hygiene | new non-table lines ≤ 118 chars; no split backtick span (odd counts only on fence lines); done_when ≤ 800 (BD-820 782, BD-463 552) |
| Repro | no new derived numbers, so no repro script was needed |

## 5. Net bytes

| File | Before (R7 start) | After | Net |
|---|---:|---:|---:|
| `planning/plan_parts/P5A.md` | 99,873 | 104,110 | +4,237 |
| `planning/plan_parts/P5B.md` | 112,996 | 117,217 | +4,221 |
| **Total** | | | **+8,458 B (LD7-6 budget +12 KB)** |

The candidate sweep accounts for +7,221 B; the probe rows add +1,237 B.
