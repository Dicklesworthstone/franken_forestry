# B3 decision drafts: WP-16 (FS-3 company tier, capital, accounting and the FA bridge; M4)

Drafter: B3 decider, 2026-11-29. Requests: `planning/beads/br_lanes/B3_DECISIONS_WP-16.tsv` (44, all open). Batch files: `DRAFT_WP-16.tsv`, `EDITS_WP-16.tsv` (17 edits in P2, P3B, P3C, P5A), `PATCHES_WP-16.tsv` (29 rows) and `ROUTE_WP-16.tsv` (127 rows), all in `planning/beads/br_lanes/drafts/`.

Citations: `plan:N` is the frozen `planning/snapshots/plan_final.md`; `plan_now:N` is the current assembly (`$BUILD_SSD/tmp/brconv/decider/WP-16/plan_now.md`) for text added after the freeze. Every `old` string was checked against the parts as they stand now.

## Counts by scope

| Scope | Count |
|---|---|
| plan+beads | 7 |
| bead-only | 37 |
| answered | 0 |
| total | 44 |

Twelve requests are owner scope (16-06, -12, -15, -23, -24, -25, -27, -40, -41, -42, -46, -52). Each has a DRAFT row for its technical part only; the owner values are listed under Owner action and no value is drafted.

## plan+beads items, ranked by beads unblocked

| Rank | Request | Parts | Beads | What changes |
|---|---|---|---|---|
| 1 | B3D-WP-16-05 | P3C.md | 11 (BD-502, BD-504, BD-509, BD-511, BD-512, BD-514, BD-515, BD-516, BD-517, BD-524, BD-806) | §25.6: BD-806 registers after the kernels and writes their CLI adapters; edge reversal |
| 2 | B3D-WP-16-01 | P3C.md, P5A.md, P3B.md | 10 (BD-007, BD-500, BD-507, BD-508, BD-513, BD-517, BD-523, BD-525, BD-526, BD-529) | ClaimType prefix on eight gate register lines, so BD-007 seeds them |
| 3 | B3D-WP-16-07 | P3C.md, P2.md | 6 (BD-502, BD-503, BD-504, BD-506, BD-515, BD-806) | FMT-ENV-1 `Data::Acct(AcctPayload)`; §25.4 payload fence; §25.6 agent view rewrapped |
| 4 | B3D-WP-16-28 | P3C.md | 4 (BD-511, BD-512, BD-529, BD-806) | §25.6 gains `fforest acct entity list --as-of D` |
| 5 | B3D-WP-16-51 | P5A.md | 4 (BD-519, BD-520, BD-521, BD-522) | §31.5 K4 order `regime < schedule < value < capital` |
| 6 | B3D-WP-16-19 | P5A.md | 2 (BD-508, BD-529) | §34.3 GATE-FA-01: Absent lookup/Adjusting legs are predeclared not applicable |
| 7 | B3D-WP-16-20 | P5A.md | 2 (BD-505, BD-508) | §34.3 case 10 cites 503, not 501 |

## Owner action

| Request | Owner decides | Recommendation | Waits on it |
|---|---|---|---|
| B3D-WP-16-06 | FMT-ACLASS-1 values for `acct slot commit`: reversibility, the four clocks, veto window, quote life, tier ceiling, signature act, mandate eligibility. | Irreversible except by FA reversal; human-only (no mandate); the §28 release clocks unchanged; quote life no longer than one close period. | Real slot commit (refuses 325); action_class stays "". |
| B3D-WP-16-12 | Kind-to-method admissibility table for closed-period corrections (IAS 8 / EC-15), materiality. | Owner + auditor adopt it as a ClosedPeriodCorrection policy object; never relabel an error as an estimate. | Every closed-period drift stays held at 508 (OPEN-ACCT-6). |
| B3D-WP-16-15 | Chart of accounts source and posting map (family, flow, debit leaf, credit leaf). | Owner + controller adopt one PostingMap policy object per book; tax blocks and GAAP pools as distinct leaves. | Non-Sim packing (unmapped flow refuses 508); GATE-FA-01 case 4 rows outside Sim. |
| B3D-WP-16-23 | Verified tax_rules.toml rows: URL, fetched date, quote, effective range, filer coverage. | Owner + tax counsel supply the §25.1 Cornell LII rows already fetched; [U] items stay Unverified. | Every non-Sim after-tax result (509), OPEN-ACCT-1, after-tax ranking at M4. |
| B3D-WP-16-24 | FASB source URL and the Topic 818 transition_method vocabulary. | Owner + auditor; the edition dates as drafted (PBE 2027-12-16, Other 2028-12-16). | Any Topic 818 adoption (only 'unadopted', refusing 508), OPEN-ACCT-5. |
| B3D-WP-16-25 | Recognized amounts for the Topic 818 credit-class tests. | Auditor-confirmed fixture amounts per class, added as goldens to BD-702. | Amount-level Topic 818 tests; BD-702 runs structural tests only. |
| B3D-WP-16-27 | Immature-basis entry into the depletion unit, short-year amortization and allocation (part 2). | Owner + tax counsel under OPEN-ACCT-1; until then the kernel fails closed. | Those depletion and §194 paths refuse 509, even in Sim. |
| B3D-WP-16-40 | ValueChangeMapping: price basis, mortality and disturbance split, reclassification, intercompany transfers. | The lane's (a): §20 per-unit value at open and close, all mortality to disturbance, reclassification to remeasure, intercompany as acq_disp eliminated at group level. | `acct value-change` outside Sim (508). |
| B3D-WP-16-41 | Only if a DESIGN QoE threshold value (1.10, 0.95, 0.80, 25%, 0.20, 1/2, p90 of 120) changes. | Keep the DESIGN values as the first edition. | Nothing unless a value changes. |
| B3D-WP-16-42 | Relative reporting tolerance t_k per QoE class. | Rounding to cents plus in-period date shifts as the default tolerance. | GATE-ACCT-02's perturbed arms (the gate stays Pending). |
| B3D-WP-16-46 | OPEN-DEC-3: FS-3 entity template, MandateCard terms and risk budget. | Decision lead + §25 owner commit a dated synthetic fixture by M3. | BD-524's company, BD-522's RiskBudget and BET-ACCT-1 (BlockedByData if still open at M4). |
| B3D-WP-16-52 | Leverage measure for the CapitalProgram constraint (part 6). | Loan-to-value (LTV). | The leverage constraint in BD-522 and its GATE-VAL-02 cases. |

The FA bundle stays as B3D-WP-02a-28 leaves it (an owner action): with no admitted pin, GATE-FA-01 records Fail/529 at `ff-fa-00:none`, BD-508 computes KILL-FA-BRIDGE in that record, BD-527 cites it, and M4 closes only on the tested KILL-FA-BRIDGE outbox/Workpaper fallback (16-01, 16-48; BD-508 and BD-529 patches keep this path).

## Overrides of the lane's recommendation

- **B3D-WP-16-01:** alpha "1/20" on GATE-FA-03 and GATE-ACCT-02 (lane: none) because both are rate bounds; curves as reduced ratios (FMT-GATE-1 Ratio), not decimal text; the ACCT-02 curve adds the 13.9% point; GATE-FA-01 gets an `ff-fa-00:none` slot and GATE-FA-03 an always-registered fallback slot so the KILL-FA-BRIDGE path records.
- **B3D-WP-16-03:** (1) toolchain_digest hashes the P-8 array of toolchain file, `rustc -Vv` and `cargo -V` (lane: the file alone), so the digest binds the compiler actually used; (2) version from the `fa` binary package.
- **B3D-WP-16-05:** 14 rows, not 13 (adds `acct entity list`, 16-28); `slot reconcile` is commit, dry_run n/a (lane: prepare), because it records a final slot state rather than a plan to execute; every row binds all four worlds with 329 and 325 doing the world gating (B3D-WP-12-22 pattern); `--period` is a typed value with no discovery key; MCP buckets computed by the §29.4 rule (acct.read.1, acct.read.2, acct.act).
- **B3D-WP-16-07:** BD-806 adds Data::Acct at M4 (lane: BD-303, which closes at M1); FA cause text goes in x-fforest-untrusted keys, not a new Refusal field (FA-originated text, INV-AUTH-8, and no S0 change).
- **B3D-WP-16-10:** (4) the exit table is re-hashed from the configured file per call (lane: a CAS copy made at admission), matching the per-call check on both digests.
- **B3D-WP-16-15:** No new registries/acct_chart.toml (lane (a)); the chart and posting map are a PostingMap policy object, so no App. H.1 row, schema or owner title is needed.
- **B3D-WP-16-27:** (1) a repeated source id with the same quantity is a no-op and only a different quantity refuses 513 (lane: any repeat refuses), so crash replays stay idempotent.
- **B3D-WP-16-28:** `--filer` takes a FilerId (a String type), so it gets the discovery key 'acct entity list' (lane: closed enum, no key); refusals add 308 (world-bound shared pattern).
- **B3D-WP-16-29:** BD-527, not BD-437, writes the KILL-DATA-02 and KILL-DATA-03 unarmed assessments (lane: BD-437 dispositions and a WP-15b bead), keeping B3D-WP-13-11's single BD-437 assessment and needing no cross-WP edge.
- **B3D-WP-16-31:** No gate_beads.tsv row (lane: add one); gen_beads' LD-01 closure rejects a non-exit gate row.
- **B3D-WP-16-43:** value capital candidate add is commit (lane: prepare), since it writes a candidate and plans nothing; MCP profile finance for all three (lane: 'value'/'decision', which are not §29.4 profiles); decision kpi's entity discovery goes to 'acct entity list' via BD-529 (lane: 'decision card list').

Lane recommendations accepted as written: 16-11, 16-18, 16-44 (as the value lead's proposal), 16-45, 16-50 and 16-52 parts (1)–(5). The other rows follow the lane's option with the details pinned in the DRAFT.

## Undecided

None beyond the owner values above.

## New refusal codes

None. Every refusal cited is an existing App. I row (110, 123, 124, 129, 147, 187, 189, 191, 198, 199, 308, 318, 325, 329, 331, 501–514, 563, 711, and 101/105/117 from S0).

## 16-31: why no gate_beads.tsv row

`gen_beads.py` closure() (LD-01) requires every gate_beads.tsv row to be a §40 exit gate of its milestone, run by a bead under that milestone's closer. GATE-AGENT-01 is an M3 exit gate (§40.5), not an M4 one. A simulation with the lane's row `M4 GATE-AGENT-01 BD-529` added to a scratch copy of gate_beads.tsv failed the milestone closure: 'gate_beads.tsv: M4 GATE-AGENT-01 is not among §40's M4 exit gates' (`$BUILD_SSD/tmp/brconv/decider/WP-16/ld01/add.err`); the unmodified copy passes. BD-529's patch now names GATE-AGENT-01, which clears the second message in that file but not the first. So the M4 run is a §36.2 release rerun with its own registered slot:

```toml
# row.toml, registered by BD-529 before the run (B3D-LEAD-09):
# xtask gate record GATE-AGENT-01 --register row.toml
[[gate.runs]]
milestone = "M4"
scope = "fs3:cli+mcp"
```

A new slot is the one change allowed after a gate's first run, so this does not refuse 240. `xtask gate closure --milestone M4` lists the run, but §40.1 closure covers only required exit-gate scopes, so a Fail is reported in docs/adr/M4-close.md and does not hold M4.

If the lead instead wants an M4 exit scope, two edits are needed together: the gate_beads.tsv row `M4	GATE-AGENT-01	BD-529	FS3 CLI+MCP run (§29.12)` and a §40.6 exit-gates edit in P7_lead.md naming GATE-AGENT-01. Without the §40.6 edit the row fails LD-01.

## Hand-offs

- **WP-15b (15b-16, 15b-18):** neither ruling exists yet. 16-29 puts the M4 KILL-DATA-02/03 assessments in BD-527 and so needs nothing from 15b-16 at M4. If the 15b-16 ruling names an M3 writer for KILL-DATA-03, the M4 assessment still reads from BD-499's bound head. 16-30 matches the lane's reading of 15b-18 (a).
- **WP-13:** BD-437 is untouched. BD-527's rewrite keeps the B3D-WP-13-11 KILL-FCST-1 sentence verbatim.
- **WP-00:** BD-007 seeds the nine WP-16 gate rows (16-01); BD-011 normalises package names (16-02). ROUTE rows only, with no patch.
- **WP-09:** BD-303 is unchanged; the Data::Acct variant lands at M4 with BD-806 (16-07). BD-312 is not touched. 16-05 and 16-43 follow B3D-WP-09-02/-05/-07/-15/-16/-22/-25/-26/-62.
- **WP-06:** BD-583 (FMT-KPI-1) is unchanged; 16-41 keeps thresholds in acctpack code.

## acct verb rows (16-05, 16-28)

Shared by every row: cluster acct; milestone M4; aliases []; caveats []; runs_as []; action_class "" (slot commit until the owner's class row, 16-06); worlds all four (sim, replay, shadow, real); input_schema = row name; default_timeout_s 30; batch_stdin_supported false; mcp.profile finance; at least one example and one mistake. Exits are 0, 2 and each refusal's App. I exit. Reads have idempotency `none (read)`, dry_run n/a and confirm false.

| Row | Kind | Latency | Pages | Idempotency | dry_run | Confirm | Output | Refusals | Exits | Args | MCP bucket |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `fforest acct bridge` | read | fast_sync | no | none (read) | n/a | no | FMT-CASHBRIDGE-1 | 110, 308, 501, 512 | 0, 2, 3, 7 | --period, --rules-version, --basis (typed values, no id_kind) | acct.read.1 |
| `fforest acct depletion show` | read | fast_sync | yes | none (read) | n/a | no | acct depletion show | 110, 129, 308, 508, 509 | 0, 2, 3, 7 | --block id_kind block (optional: without it the row lists every account and block) | acct.read.1 |
| `fforest acct eliminate` | read | fast_sync | no | none (read) | n/a | no | acct eliminate | 110, 308, 509, 510, 511, 514 | 0, 2, 3, 7 | --period (typed) | acct.read.1 |
| `fforest acct entity list` | read | fast_sync | yes | none (read) | n/a | no | acct entity list | 110, 308, 510 | 0, 2, 3, 7 | --as-of (typed date) | acct.read.1 |
| `fforest acct fa-pin show` | read | fast_sync | no | none (read) | n/a | no | acct fa-pin show | 110, 308, 505 | 0, 2, 7, 8 | none | acct.read.1 |
| `fforest acct qoe` | read | bounded_sync | no | none (read) | n/a | no | acct qoe | 110, 308, 510, 512 | 0, 2, 3, 7 | --entity id_kind entity; --period, --rules-version, --basis typed | acct.read.1 |
| `fforest acct schedule 194` | read | fast_sync | no | none (read) | n/a | no | acct schedule 194 | 110, 308, 508, 509, 513 | 0, 2, 3, 7 | --qtp id_kind qtp, --filer id_kind filer | acct.read.1 |
| `fforest acct slot list` | read | fast_sync | yes | none (read) | n/a | no | acct slot list | 110, 308 | 0, 2, 7 | none | acct.read.2 |
| `fforest acct slot show` | read | fast_sync | no | none (read) | n/a | no | acct slot show | 110, 308 | 0, 2, 7 | <key> id_kind key | acct.read.2 |
| `fforest acct tax-rule list` | read | fast_sync | yes | none (read) | n/a | no | acct tax-rule list | 110, 308 | 0, 2, 7 | --status (closed enum) | acct.read.2 |
| `fforest acct value-change` | read | fast_sync | no | none (read) | n/a | no | acct value-change | 110, 308, 501, 508, 711 | 0, 2, 3, 7 | --period (typed) | acct.read.2 |
| `fforest acct slot commit` | execute | bounded_sync | no | wire-key | required | yes | acct slot commit | 110, 308, 318, 325, 329, 331, 502, 504, 505, 506, 507 | 0, 2, 3, 5, 6, 7, 8, 9 | <key> id_kind key; --plan; --confirm (grant_flag false, B3D-WP-09-62) | acct.act |
| `fforest acct slot prepare` | prepare | bounded_sync | no | wire-key | available | no | FMT-FAINTENT-1 | 110, 308, 329, 502, 503, 504, 505, 508, 509 | 0, 2, 3, 5, 7, 8 | <key> id_kind key | acct.act |
| `fforest acct slot reconcile` | commit | bounded_sync | no | wire-key | n/a | no | acct slot reconcile | 110, 308, 329, 504, 505, 506 | 0, 2, 5, 7, 8, 9 | <key> id_kind key | acct.act |

id_discovery keys: block = `acct depletion show`; key = `acct slot list`; entity, qtp and filer = `acct entity list`. next_action uses the row's own verb with `<key>`, `<block>` and `<period>` as held ids. Slot commit refuses 329 in Replay and Shadow and 325 in Real until the owner's class row and a §28 release exist.

## M4 decision and value rows (16-43)

| Row | Cluster | Kind | Worlds | Latency | Idempotency | dry_run | Output | Refusals | Exits | Args |
|---|---|---|---|---|---|---|---|---|---|---|
| `fforest decision kpi` | decision | read | all four | bounded_sync | none (read) | n/a | decision kpi | 105, 110, 117, 198, 308, 512 | 0, 2, 3, 7 | --entity (id_kind entity, added by BD-529), --period, --lint |
| `fforest value capital candidate add` | value | commit | sim, replay, shadow | fast_sync | candidate-digest | available | FMT-CAPPROG-1 | 110, 124, 147, 187, 191, 308 | 0, 2, 3, 7 | --kind (closed enum), --stages (file), --entity (id_kind entity, added by BD-529) |
| `fforest value capital program check` | value | plan | sim, replay, shadow | async_job | program-digest+bootstrap-key | n/a | FMT-CAPPROG-1 | 105, 110, 117, 123, 124, 189, 191, 199, 308 | 0, 2, 3, 7 | --program (digest), --bootstrap |

MCP profile finance for all three; mcp.cluster is the bucket §29.4 computes over the registered decision and value rows.

## Bead patches

| Bead | Field | Change | Request |
|---|---|---|---|
| BD-502 | depends- | -BD-806 | B3D-WP-16-05 |
| BD-504 | depends- | -BD-806 | B3D-WP-16-05 |
| BD-509 | depends- | -BD-806 | B3D-WP-16-05 |
| BD-511 | depends- | -BD-806 | B3D-WP-16-05 |
| BD-512 | depends- | -BD-806 | B3D-WP-16-05 |
| BD-514 | depends- | -BD-806 | B3D-WP-16-05 |
| BD-515 | depends- | -BD-806 | B3D-WP-16-05 |
| BD-516 | depends- | -BD-806 | B3D-WP-16-05 |
| BD-806 | depends+ | +BD-502 | B3D-WP-16-05 |
| BD-806 | depends+ | +BD-504 | B3D-WP-16-05 |
| BD-806 | depends+ | +BD-509 | B3D-WP-16-05 |
| BD-806 | depends+ | +BD-511 | B3D-WP-16-05 |
| BD-806 | depends+ | +BD-512 | B3D-WP-16-05 |
| BD-806 | depends+ | +BD-514 | B3D-WP-16-05 |
| BD-806 | depends+ | +BD-515 | B3D-WP-16-05 |
| BD-806 | depends+ | +BD-516 | B3D-WP-16-05 |
| BD-524 | depends+ | +BD-806 | B3D-WP-16-05 |
| BD-806 | done_when | full rewrite | B3D-WP-16-05 |
| BD-515 | done_when | '`acct bridge --period P --rules-version E --basi…' | B3D-WP-16-05 |
| BD-516 | done_when | '`fforest acct qoe --entity N --period P --rules-…' | B3D-WP-16-05 |
| BD-500 | done_when | 'fails on any package named `fa` or `fa-*`…' | B3D-WP-16-02 |
| BD-508 | done_when | '(Supported|Partial|Absent; reconcile-feed != abs…' | B3D-WP-16-48 |
| BD-508 | done_when | 'Two failed pins or no admitted pin by M4 invoke …' | B3D-WP-16-48 |
| BD-527 | done_when | full rewrite | B3D-WP-16-48 |
| BD-527 | title | 'KILL-FCST-1, KILL-AUTH-MANDATE…' | B3D-WP-16-29 |
| BD-529 | done_when | 'positive UA-FA-9 lookup, authorized Adjusting)…' | B3D-WP-16-19 |
| BD-529 | done_when | 'Publish BD-437 GATE-LIVE-01, GATE-MKT-01 cadence…' | B3D-WP-16-29 |
| BD-529 | done_when | 'Use the BD-316 sealed §29.12 JT-M4-FS3 CLI/MCP h…' | B3D-WP-16-31 |
| BD-529 | done_when | 'Real execution remains post-M4 under INV-AUTH-16…' | B3D-WP-16-31 |

Patched done_when lengths: BD-500 460, BD-508 794, BD-515 774, BD-516 764, BD-527 763, BD-529 777, BD-806 780.

## Checks run

- `apply_b3_batch.py --batch WP-16` dry run (no --apply): `apply_b3_batch: batch=WP-16 edits=17 parts=4 patches=29 register+=44 mode=dry`.
- A fresh scratch copy of `planning/` (`$BUILD_SSD/tmp/brconv/decider/WP-16/sim3/`) was verified with `verify_all.py` before and after applying these edits and patches. Every line matched except moved line numbers and higher type and edge counts: check_types 0 undefined, gen_beads 0 cycles (one more edge), check_ancestry 0, check_ownership 0, and every r4–r9 repro check drift=0. The non-clean lines are identical in both runs and are not from this batch: one uncited FFOREST-REF-418 (P3C §24.5 register line), one check_edges layer candidate (BD-543 FMT-LBSRC-1), and r5_A_checks.py, which needs the sibling asupersync repository.
- In-script checks: each EDITS `old` unique in sequence; new prose lines ≤ 118 characters; every patch `old` found once; done_whens ≤ 800; no cycle; BD-518, BD-519, BD-522, BD-524, BD-806 and BD-529 keep BD-329 as an ancestor; BD-806 stays under BD-529.
