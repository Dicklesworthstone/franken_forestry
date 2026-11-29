# R4: franken_accounting as FrankenForestry's book of record, and the forestry domain pack

**Question.** FrankenForestry (FF) is a Rust/asupersync simulation system, agent gym and operating system of record for timberland owners: timber REITs, TIMOs, integrated forest-products companies and family forest businesses. How should FF use franken_accounting (FA) as its book of record, following FrankenMining (FM)? This report covers:
- FA's architecture and vocabulary;
- the domain-pack pattern, and FM's 17-part mining pack;
- the posting model and verification bundles;
- what is implemented and what is planned;
- forestry requirements mapped to FA mechanisms.

**Sources.**
- **FA**, at HEAD `86f817fa` (2026-11-27): 3,401 commits, 1,119 of them since FM's survey of 2026-10-28. I read:
  - `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENACCOUNTING.md` (cited as "FA plan §x");
  - `README.md`, `Cargo.toml` and `registries/*.toml`;
  - source in `crates/fa-model`, `fa-canon`, `fa-journal`, `fa` and `fa-statements`;
  - a skim of `docs/FORENSIC_CASE_STUDIES_PLAN.md`.
- **FM:**
  - plan §21 (lines 4260–4799) and the Appendix F `FD-FA-*` rows;
  - `Cargo.toml` and `franken-stack.lock`, which pins FA at `git:41363acb` (row `FD-FA-00`);
  - `planning/research/R4_accounting_fit.md`, FM's own FA survey at `53c6e953` and the origin of the 17 parts;
  - `crates/fmine-gen/src/fa_book.rs` and `crates/fmine-verify/CONTRACT.md`.
- **FF:** `deep_research_prompt.md` §21 and `deep-research-result-chatgpt.md` ("Accounting, tax and quality of earnings").

Nothing in `franken_accounting` or `franken_mining` was modified.

**Labels.**
- **FACT:** read in source or a registry at the stated revision.
- **INFERENCE:** derived from facts.
- **DESIGN:** a proposal for FF.
- **[verify]:** tax or GAAP content from domain knowledge that this pass did not check against primary sources. Each one needs a cited source before it becomes normative.

---

## 0. Verdict

FA fits FF as its book of record for the same reasons it fits mining. It provides:
- an immutable, bitemporal, evidence-native double-entry journal with exact integer money;
- period law enforced at commit, and restatement lineage;
- certified, replayable reports;
- `.fab` bundles that a std-only verifier checks offline;
- an agent-first CLI and MCP surface.

It is deliberately only the mechanical layer. It "never silently applies a judgment" (FA plan §0.2), and it is not "a tax engine or a GAAP interpreter" (§0.3).

**FA has no domain-pack or plugin concept.** The "17-part mining pack" is FM's own construct (FM §21.5, from FM R4 §8). FF should copy the pattern:
- FF's forestry pack does every valuation, estimate and tax computation;
- FA records the results as reviewed summary entries with evidence;
- each missing compiled registry row becomes an upstream ask.

**What has improved since FM's survey (FACT):**
- straight-line asset schedules and lot disposal now reach posting;
- all six allocation laws are registered;
- single-book consolidation handles partly owned intermediates;
- adjustment layers gained an anchor and a book-to-book bridge;
- FA-INV-12 and FA-INV-01.dimensions are marked live.

**The gaps that matter most to forestry are unchanged:**
- no mass, volume, area or carbon units;
- eight fixed dimension kinds, and no custom event kinds;
- Canon cannot multiply two variables;
- `Rate` documents are currency-only;
- no fair-value, units-of-production or depletion law;
- asset schedules cannot be amended;
- no cross-book translation and no posted eliminations;
- no elimination of unrealized profit in inventory, which is exactly the REIT-to-TRS stumpage case.

**Maturity.** The README reports "RED" at `46e48c36` (2026-11-23). V34 (performance) and V38 (real-book operability) are UNPROVEN. FF must treat FA as a pinned, evolving dependency and run its own acceptance suite, as FM does (FM §21.3.7; KILL-1: never fork FA, never build a GL).

## 1. What FA is (FA plan §0)

| Bet | Name | Meaning |
|---|---|---|
| A1 | One Posting Universe | No balance rows. Every balance, register and statement is a deterministic fold over the immutable entry stream at `(book, branch, known-at, effective)`. |
| A2 | Bitemporal; period law mechanized | Effective civil date vs recorded `CommitSeq`. Close, reopen and restate are journaled controls, not flags. |
| A3 | Evidence-native, outsider-verifiable | Every entry carries a content-addressed provenance closure; bundles verify offline. |
| A4 | Ledger as an REA graph | Accounts, entities, parties, instruments, documents and findings are vertices. |
| A5 | Exact and deterministic | `Amount { unit, mantissa: i128 }`. Every rounding, allocation and FX conversion names a registered law; reports carry replay certificates. |
| A6 | Agent-native | Typed intents with dry-run plans; agents work on drafts and scenarios. |

**Readers (§0.1).** FA's five readers are the CPA auditor, the regulator, the litigation expert, the forensic investigator and the AI agent. For a timberland owner they are:
- the external auditor;
- the SEC and the IRS (Form T, REIT qualification);
- state revenue departments and Canadian ministries;
- TIMO LPs, JV partners and lenders;
- carbon registries and easement holders;
- FF's own agents.

**Judgment boundary (§0.2).** Treatment choices are made by skills and professionals who act on FA. In forestry these include IAS 41 vs cost, lump-sum recognition, depletion pools and §631(a) elections. FA records *which* rule version and *which* principal made each call.

**Anti-goals (§0.3).** No ERP, inventory workflow, tax engine, GAAP interpreter, floats, mutable balances, edits, deletes or flag-flip closes.

## 2. Architecture and vocabulary

### 2.1 Subsystems

| Codename | § | Role |
|---|---|---|
| Folio | §5 | Posting kernel and only writer: `ADMIT → RESOLVE → CANON → ABACUS → LAWS → PLAN → COMMIT → ACK → DERIVE` (a dry run is steps 1–6) |
| Abacus | §6 | Exact money: `i128` mantissas, rational intermediates, rounding, allocation, FX and lot laws |
| Almanac | §7 | Calendars, period states, selectors, close, accruals, `TimeEvidence` |
| Palimpsest | §8 | Entry classes, supersession lineage, restatement cases, holds, migration |
| Docket | §9 | Documents, provenance closure, custody, grades, attestations |
| Canon | §10 | Typed intents and the posting-rule language |
| Lantern | §11 | 71 registered forensic and audit procedures (`registries/procedures.toml`) |
| Concordat | §12 | Statements, multi-book, intercompany, consolidation, FX translation |
| Notary | §13 | MMR journal accumulator, checkpoints, `.fab` bundles, certificates, `fa-verify` |
| Steward | §14 | Capabilities with caveats, segregation of duties, profiles |
| Teller | §15 | Embedded API, the `fa` CLI, the `fad` daemon (writer lease), `fa-mcp` |

### 2.2 Data model (FA plan §4, Appendix A)

**Book.**
- One functional currency per book (`base_unit`; §0.4 decision 1).
- `gaap ∈ {USGAAP, IFRS, Tax, Statutory, Management, Custom}`.
- `mode ∈ {Full, AdjustmentLayer(of)}`.
- In a multi-entity book, `legal_entity` is a mandatory balancing dimension, and balance holds per `(unit, legal_entity)`.

**Account.**
- Types: `Asset`, `Liability`, `Equity{Contributed|RetainedEarnings|AOCI|NCI|FundBalance}`, `Revenue`/`Expense{PL|OCI}`, `Contra`, `OffBalance`, `Memo`, `Statistical`.
- Fields: `unit_policy` (`Single|AnyCurrency|AnyUnit`), `dimension_requirements`, `control_of` and `balance_limit`.
- Only leaf accounts take legs.

**Other vertices.**
- Valid-time dimension hierarchies, units, calendars and periods, parties, instruments, REA events and subledgers.
- Control objects such as `RestatementCase`, `DraftSet`, `CloseRun`, `Scenario`, `StatementIssuance` and `TimeEvidence`.
- Versioned `StatementDefinition`, `RuleVersion` and `Policy`.

**Entry (§4.2).** One vertex with inline legs and these fields: `class`, `effective_date`, `idempotency_key` (at most 64 bytes), `origin`, `proposal_digest` (which approvals bind), `evidence[{document_oid, role}]`, `supersession[]` and a BLAKE3 `entry_digest`.

**Identity (§4.9).** Identity is derived: `vid(Entry) = H(book ‖ principal_scope ‖ idempotency_key)`. A retry returns the recorded outcome, and different bytes under the same key are refused (FA-INV-09).

**Edges.**
- `SUPERSEDES{Reverses|Replaces|Reclassifies|Restates|Revises|Corrects}`.
- `DERIVED_FROM` (to an event) and `GENERATED_BY` (to a rule version).
- `EVIDENCED_BY{Source|Support|Rate|Contract|Statement|Approval|Other}`.
- Valid-time `OWNS{pct}`, `CONTROLS` and `RELATED_TO`.
- `INTERCOMPANY_WITH{pair_key}`.

**Registers (§5.3).** Registers are folds keyed `(book, branch, account, unit, period, dimension_subset_key)`, advanced off the write path. A read is register ⊕ tail, and `fa verify registers` refolds from the journal.

### 2.3 Classes, periods, admissibility (§7.3, §8)

**Posting classes:** `Original`, `Pending`, `Resolution`, `Reversal`, `Replacement`, `Reclassification`, `Adjusting`, `Closing`, `Allocation`, `Revaluation`, `Elimination`, `Migration`, `Revision`, `Restatement` and `PriorPeriodAdjustment`. There are also 15 control classes.

**Periods** run `Future → Open → SoftClosed → Closed → Locked`, with `Reopen(case)`.

**Admissibility.** `Original` is never admissible in `Closed` or `Locked`. Soft-closed and closed periods admit `Adjusting`, `Closing`, `Elimination`, `Revision`, `Restatement` and `Migration` with capability (`registries/admissibility.toml:40–52`).

**Reason codes** include `EstimateChange`, `PolicyChange`, `WrongPeriod`, `WrongAmount`, `Duplicate`, `AuditAdjustment`, `RegulatoryDirective` and `ScheduledAccrualReversal`.

**Restatement cases** run `Proposed → Determined → Rehearsed → Approved (dual control) → Posted → Disclosed → Closed` (§8.3).

For forestry, a new depletion rate is a current-period `EstimateChange`, never a `Restatement`. Restatement is reserved for errors under ASC 250 or IAS 8.

### 2.4 Bitemporality (§7.1, §7.4)

- **Known-at** is the substrate's `CommitSeq`, never user-supplied.
- **Effective** is a civil `DateDay`.
- **Selectors:** `AS KNOWN AT`, `FOR PERIOD`, `EFFECTIVE AT|BETWEEN`, `AT BRANCH`, `AS ORIGINALLY REPORTED` (the first `StatementIssuance`, else the first `Lock`), `AS CURRENTLY STATED` and `AS REPORTED IN <certificate>`.
- **Wall-clock time** enters only as journaled `TimeEvidence`.

Timber accounting is estimate-heavy, so this matters. "What the books said about Q4 when the appraisal was signed" is a selector, not a backup restore.

### 2.5 Intents and Canon (§10, Appendix B)

**Intents.** Every write is a typed intent with header `{book, branch?, idempotency_key, dry_run, confirm_plan?, evidence?}` and envelope `{outcome, entry_refs[], plan_certificate, register_deltas[], warnings[], next_actions[]}`.

`registries/verbs.toml` has 89 top-level verbs. They include `post`, `batch`, `invoice`, `bill`, `receipt`, `accrue`, `defer`, `reclass`, `reverse`, `replace`, `allocate`, `event`, `schedule`, `depreciate`, `amortize`, `dispose`, `subledger`, `consolidate`, `recon`, `fx`, `rule`, `scenario`, `draft`, `case` and `close`. `PostEntry` is "the escape hatch" (§10.2).

**Canon (§10.3)** is a total, pure rule language that maps an REA event and its inputs to legs.
- Rules are content-addressed `RuleVersion`s, activated by `PolicyControl` under dual control, and are golden-tested and backtested.
- Re-deriving a rule's output must reproduce the entry byte for byte (FA-INV-05 `rule-reproduction`, live).

**As implemented, Canon is narrow.**
- `crates/fa-canon/src/ir.rs:60–83` has only `Literal`, `Resource`, `Input`, `Slot`, `Add`, `Sub` and `Scale` by a constant rational.
- `Produces` is `Original | Adjusting` (`ir.rs:185`).
- There is no variable × variable, no division and no tables.

Canon is therefore **account determination only**. FF computes the amounts, and Canon maps them to accounts, dimensions and dates (FM §21.2). `Accrue` and `Defer` now dispatch to Adjusting rules, but `Recognize` (multi-period schedules) is still open (V09, V21).

### 2.6 Evidence (§9; `evidence_policy.toml`)

**Document kinds:** `Invoice`, `Bill`, `Receipt`, `Contract`, `BankStatement`, `Check`, `WireConfirmation`, `Remittance`, `PurchaseOrder`, `ReceivingReport`, `Rate`, `Confirmation`, `Representation`, `BoardMinutes`, `CourtOrder`, `Memo`, `Email`, `Spreadsheet`, `Image`, `Disclosure`, `Workpaper` and `Other`.

**Provenance grades:** `ThirdPartySigned`, `Connector`, `HumanUpload`, `AgentUpload` and `Generated`.

**Self-sourced entries.** An entry whose evidence is only `AgentUpload` or `Generated` is self-sourced. The Agent profile may commit it only on a draft, and promotion needs `Reviewed{against}` (§9.3).

**Attestations:** `Prepared`, `Reviewed{against}`, `Reconciled` and `RegisterEquals`.

**Rates.** `Rate` documents are evidence (§6.4) but currency-only: `crates/fa/src/fx.rs:49` refuses non-currency units.

### 2.7 Multi-book and consolidation (§12.2–§12.4)

**The plan** has one `Book` per basis. An `AdjustmentLayer(of)` book holds only reason-coded differences. `recon.book_to_book` is "the basis-difference schedule ASC 740 starts from", and a `ConsolidationRun` generates `Elimination`, NCI and CTA entries.

**At HEAD** (`crates/fa/src/consolidation.rs:1–20`):
- `fa consolidate` is a read that posts nothing. It works over one multi-entity book with a shared functional unit.
- Single-parent ownership forests with partly owned intermediates work, so tiered NCI works.
- Multi-parent ownership is refused (line 366).
- Cross-book consolidation, translation/CTA and posted eliminations "stay with fa-76hy".
- Unrealized profit in inventory is not eliminated. Goodwill and pre-acquisition retained earnings are "not modeled yet" (lines 206–209).
- FX translation exists only as review calculations (`crates/fa/src/fx_translation.rs`, `fa-q3cx`).

### 2.8 Tax posture

FA computes no tax (§0.3). It offers:
- tax books as adjustment layers;
- `TaxAuthority(jurisdiction, rule)` rounding (§6.2);
- the `Tiered` allocation law (`allocation_laws.toml` id 4);
- `Accrue`.

`BookToBookReasonCode` is a **closed Rust enum** of nine codes: six Schedule M-1/M-3 differences, plus `StatutoryReclassification` and `ManagementCostAllocation` (`crates/fa-statements/src/concordat.rs:45–64`). There is nothing for IAS 41, §631(a), §194 or depletion basis.

### 2.9 Agent surface (§14–§15, Appendix D)

- **Writer and MCP:** `fad` holds the single writer lease per book and hosts `fa-mcp`.
- **Exit codes:** 0 ok, 2 usage, 3 law refusal, 4 environment, 5 foundation, 6 conflict, 7 safety, 8 verification. Exit 1 is never used.
- **Refusals** carry `FA-REF-NNN` codes with `what_failed`, `why` and `fix`.
- **Profiles:** `Agent` (branch-confined, `requires_dry_run`, ceilings), `Preparer`, `Approver`, `Controller`, `Auditor`, `Regulator`, `Investigator`, `Receiver`, `Production` and `Witness`.
- **Capability caveats** restrict books, entities, account subtrees, periods, dimensions, amounts, daily totals and branch.

### 2.10 Crates, registries, case studies

- **Workspace:** 31 crates plus `tools/registry-check` and `tools/xtask`. About 1.18M lines of Rust and about 7,500 `#[test]` functions (my count).
- **Planned but not yet created:** `fa-types`, `fa-claim`, `fa-sim-harness`, `fa-concordat` and `fa-sim` (§20.1).
- **Beads:** 522 (120 open, 160 in progress, 242 closed).
- **Pins:** `nightly-2026-08-31`; asupersync `78b64636` (0.5.0); FrankenGraphDB `1f854205` (the plan text still says `b323bd17`).
- **Registries** are compiled, append-only data validated by `tools/registry-check`.

`docs/FORENSIC_CASE_STUDIES_PLAN.md` (3,513 lines) turns public-record cases into end-to-end tests: WorldCom, Enron, Lehman Repo 105, Madoff, XBRL restatements and merger purchase-price allocations. Its claim is "reproduces the published bridge", not "matches auditors". The purchase-price-allocation family is the nearest FA test precedent for timberland acquisition allocation (§7.4).

## 3. How a domain pack is defined

### 3.1 There is no FA mechanism; the pack belongs to the client

FM put it plainly: "FA has no plugin or domain-pack concept. The domain pack lives entirely in FrankenMining (§21.5). Registry rows are upstream asks" (FM §21.2). This still holds at HEAD.

FA's extension points fall into two groups (FM R4 §3, re-checked at HEAD).

**Journaled in-book data, which needs no FA change:**
- chart accounts (`OpenAccount`);
- dimension values, hierarchies and requirements;
- parties, instruments, legal entities, and ownership and control edges;
- Canon `RuleVersion`s;
- `StatementDefinition`s, including `Custom`;
- lot policies, asset schedules, recurring schedules, policies and capabilities.

**Compiled registries, which need an upstream change:**
- **Units:** 13 rows (`registries/units.toml`): eight currencies (including CAD), BTC, ETH, SHARE, and single-sided HOUR and EACH. `fa unit` has only `list`.
- **Laws, codes and roles:** conversion, allocation, lot, FX, rounding and tracing laws; reason codes; document kinds; account roles; relationship bases.
- **Dimension kinds:** 8 fixed (`cost_center`, `department`, `project`, `product`, `region`, `fund`, `grant`, `segment`), plus `legal_entity` and `party` (`crates/fa-model/src/ids.rs:444`).
- **REA event kinds:** 8 fixed (`Sale`, `Purchase`, `Receipt`, `Payment`, `Shipment`, `Return`, `Accrual`, `Depreciation`; `rea.rs:707`). The plan's `Custom(id)` is absent.
- **Instrument kinds:** 9 (`rea.rs:99`), with no `FixedAsset` or `Derivative`.
- **Procedures and templates:** Lantern procedures, and chart templates (`templates/charts/`: `us-gaap-smb`, `ifrs-sme`, `us-bank-call-report`).

**What a domain pack is (INFERENCE).** In FA's world, a domain pack is what the client ships and owns:
1. a chart spec and dimension map, applied by schema-control intents;
2. Canon account-determination rules and `StatementDefinition`s;
3. engines that compute every amount;
4. a bridge that turns engine output into reviewed, evidenced FA entries;
5. control procedures over certified reads;
6. upstream registry asks, each with an interim posture.

### 3.2 FM's 17-part mining pack (FM §21.5; FM R4 §8)

| # | Part | FM computes → FA records via |
|---|---|---|
| 1 | Metal and inventory subledger (ROM, stockpiles, heap WIP, doré, concentrate); survey true-ups; NRV | Quantities, costs, NRV → external summaries; `Adjusting` `EstimateChange` |
| 2 | Production cost engine (process costing, by- and co-products) | Cost pools → `Allocate`, `Reclass` |
| 3 | Deferred stripping (IFRIC 20 vs US GAAP) | Ratios → per-book `Reclass`/`PostEntry` |
| 4 | Mineral property register; units-of-production DD&A | Rates from reserves → `Adjusting` rule with amount input |
| 5 | E&E policy (IFRS 6 vs US GAAP) | Policy per project → per-book entries |
| 6 | Closure and ARO | Estimates, accretion → `Accrue`/`PostEntry` |
| 7 | Impairment (CGUs, ASC 360) | Life-of-mine cash flows → `PostEntry` after scenario rehearsal |
| 8 | Concentrate and bullion sales (QP, MTM, TC/RC) | Settlement → `RecordEvent`, `RecordInvoice`, `ApplyReceipt` |
| 9 | Streams and royalties | Contract terms → `PostEntry`/`Accrue` |
| 10 | Hedge accounting | Valuations → `PostEntry`/`Reclass` |
| 11 | Mining taxes and government royalties | Jurisdiction packs → `Accrue` |
| 12 | JV and joint arrangements | Attributable figures, billing → native subledgers |
| 13 | Capital projects (AFE, CIP, sustaining vs growth) | Classification → `project` dimension, CIP leaves |
| 14 | Non-GAAP metrics (AISC, AIC, C1) | Metric engine → certified reads, `StatementDefinition`s |
| 15 | Reserves and resources register | QP sign-off → `ImportDocument(Disclosure)` + `Attest` |
| 16 | Chart spec, dimension map, Canon rules, StatementDefinitions | Data → schema-control intents, `PolicyControl` |
| 17 | Close orchestrator and mining controls | FM §21.7 → results filed as evidence |

**The apparatus around the parts** is what FF should copy most closely:
- **Doctrine (FM §21.1):** FA is the only book; FM owns estimates; there is no second posting universe; humans judge.
- **Crate split:** `fmine-metalacct`, `fmine-acctpack`, `fmine-metrics` and `fmine-fa-bridge`, with only the bridge talking to FA.
- **Bridge mechanics:** transport, keys and the slot automaton (§21.3).
- **Acceptance suite:** FA-ACC-01…13.
- **Guards G-BULL-1…6.** For example: "FrankenMining computes or displays a balance as authoritative → Refuse; cite the FA certificate".

**What exists in code (FACT).** None of `fmine-metalacct`, `fmine-acctpack` or `fmine-fa-bridge` exists yet.
- `fmine-verify/CONTRACT.md:69` defers the FA row check until "WP-13 (`fmine-fa-bridge`) lands".
- `crates/fmine-gen/src/fa_book.rs` is a synthetic "franken_accounting-compatible" ledger in the `fa:external-subledger-detail:v1` shape. It uses SHA-256 fold digests, whereas FA uses BLAKE3.

FF inherits a design, not running bridge code.

## 4. The posting model: monthly Merkle-folded summaries, Workpapers and human review

### 4.1 FA's external-subledger form (FACT)

FA plan §5.6: an externally fed subledger "posts a summary entry that must name the detail batch digest it summarizes … an externally fed subledger's *detail* is not in the book at all". This is the seam for every high-volume FF flow. The workflow (verb `subledger`) has four steps.

1. **Build the detail.** `fa subledger detail --input batch.json` builds canonical detail bytes from `{feed, batch_key, effective_date, rows[]}`.
   - Rows are `{source_digest (unique, nonzero, 64-hex), account, side, amount ("1234.56 USD"), entity?, party?}`.
   - Every counterpart must be explicit; FA inserts no plug.
   - The kernel struct `ExternalSubledgerDetail` carries a general `dimensions: Vec<(u32, VId)>` (`crates/fa-journal/src/external_subledger.rs:46–52`). Whether the CLI JSON accepts other dimension kinds is **not confirmed**.
   - Limits: 128 rows, 32 summary legs and 8,192 bytes (lines 38–40).
2. **Retain and review.** Run `fa document add <file> --kind Workpaper --mime application/vnd.franken.subledger-detail.v1`. An independent Human then runs `fa attest review <oid>`.
3. **Post.** `fa subledger feed --document D:<oid> --date --key [--dry-run --plan-out | --draft]` derives the summary legs from the reviewed detail.
   - "Complete gross sides by account/unit/dimensions must match; no netting, implicit counterpart, FX, pending or settlement effects."
   - Each `feed/batch_key` is consumed only once.
4. **Verify.** `fa subledger verify-feed <entry>` recomputes the summary against its source and review at the original prefix. `reconcile-feed` compares all of a feed's batches with the control account.

FA-INV-12's `core` and `external-feed` clauses are now `live` in `registries/invariants.toml`; they were dormant at FM's survey. Per §20.1, "live" means registered with checkers, not qualified by a full verdict. The README notes that native reconcile does not yet validate external summary digests (`fa-03s`).

### 4.2 FM's fold, keys and slot automaton (FM §21.3.3–21.3.5)

**Fold.** Each (account, side, dimension tuple) becomes one detail row. Its `source_digest` is "the MMR root of the FrankenMining ledger slice that folds to it", so an auditor can descend from an FA leg to every daily movement. FA treats the digest as an opaque 32 bytes.

**Overflow** beyond the limits splits deterministically by `cost_center`, then by `product`.

**Granularity.** There is one summary per (site, flow family, month, book). Posting per truck, assay or shift is prohibited (G-BULL-5).

**Keys:** `fmine1:<book>:<slot_kind>:<site>:<family|step>:<period>:g<gen>`. The generation number `gen` advances only through a supersession record.

**Slot automaton.** The normal path is `Planned → Prepared{workpaper_digest} → Imported{doc_oid} → Reviewed{attestation} → Planned@FA{plan_digest} → Committed{EntryRef, cert}`. Exceptions:
- exit 3 or 7 → `Refused`, for human triage;
- exit 6 → `Replan`;
- timeout → `Indeterminate`, reconciled by key;
- drift in an open period → reversal plus replacement at `g+1`;
- drift in a closed period → `Adjusting` `EstimateChange`.

**Evidence triple.** Each summary cites:
1. the FM `Workpaper` (graded `Generated`);
2. at least one document that is not self-sourced;
3. an independent human `Reviewed{against: workpaper_digest}`.

Service principals use the `Production` or `Preparer` profile, never `Agent` on trunk.

### 4.3 Why monthly (FM §21.7, GB-28)

**Writer cost.** FM measured debug-build post latency rising from 118 ms to 439 ms over 300 posts, about 1.07 ms more per entry already in the book. That linear growth is a hypothesis. Per-truck posting is infeasible on writer cost alone.

**Reviewer cost.** The binding constraint is the human reviewer that FA-INV-12 requires. Daily site-family posting gives a site controller a review utilization of ρ ≈ 7.5, while monthly posting gives ρ ≈ 0.25. This changes only if FA admits an authenticated delegated reviewer (V19).

**Forestry (INFERENCE).** A large US timber REIT harvests tens of millions of tons a year, at roughly 25–28 tons per truck. That is over a million scale tickets a year [verify]. FF must:
- post monthly summaries per (depletion pool or mill, flow family, book);
- post individual entries only for material discrete events: acquisitions, land and easement sales, lump-sum deeds and casualties.

FA has since completed its benchmark drivers (commit `0bd203a5`), but V34 has 0 of 20 SLOs active and V38 is UNPROVEN. FF should re-run FM's FA-ACC-09 scale test at its own pin.

## 5. Verification bundles (FA plan §13)

**What a bundle proves (§13.1).** With a bundle and a trusted root, an outsider can verify:
- inclusion;
- consistency (one root extends another);
- recomputation (a register equals the fold of exactly the listed legs);
- replay (statement rows are the certified computation).

**What it cannot prove:** "that the entry reflects what actually happened", completeness without a range proof, or "that a party did not keep a second set of books". A bundle proves that FF's depletion entry is in the journal, not that the cruise was right. The cruise report, the forester's attestation and the human review cover that.

**Contents (§13.2):**
- a manifest (book, coordinate, capability, redaction, scope);
- the in-scope entries with their provenance closures;
- inclusion proofs against a signed checkpoint;
- register cells and fold proofs;
- statement rows and certificates;
- findings, and a generated `MANIFEST.md`.

Bundles are deterministic. `ProductionProfile` adds Bates ranges, privilege logs and FRE 902(13)/(14) templates.

**`fa-verify` (§13.3)** is std-only, with its own BLAKE3 and Ed25519, and runs air-gapped. The README reports:
- signed checkpoints and consistency proofs (`fa proof`);
- `fa bundle produce` with signed receipts;
- exit 8 on a one-byte tamper;
- public-fixture runs of 91/91 and 9/9 checks;
- offline replay of 16 of the 71 Lantern procedures (V16, V28).

**FF uses (DESIGN):**
- NAV and capital-account statements for TIMO LPs and separate-account clients;
- operator statements for JV partners;
- collateral and covenant schedules for lenders;
- frozen populations for auditors;
- Form T support for the IRS;
- cost and issuance ledgers for carbon verifiers.

## 6. Implemented today vs planned

The middle column is FM R4 at `53c6e953` (2026-10-28). FA's own vision rows (V01–V40) are in FA plan §20.1, lines 1557–1602.

| Capability | At FM survey | At HEAD `86f817fa` (FACT) | Forestry impact |
|---|---|---|---|
| Verdict | No full verdict | README "RED" at `46e48c36`; Tier 0 passed | Pin a revision; own acceptance suite |
| Units | 13 | Still 13; `fa unit list` only | No tons, MBF, m³, acres or tCO2e |
| Dimension and event kinds | 8 and 8, no `Custom` | Unchanged | Tight dimension map (§9) |
| Instrument kinds | 8 | 9 (adds `Deposit`); no `FixedAsset` or `Derivative` | Timber, land and roads are not instruments |
| Canon | Constant scale only | Unchanged; `Recognize` open | Account determination only |
| Asset schedules | Absent | Straight-line from one acquisition leg, with salvage, up to 1,200 periods, cannot be amended (`fa-model/src/asset_cost.rs`) | §194 and stable PP&E; not depletion or impairment |
| Lots | Relief planned | Lot policies and `fa dispose` (FIFO, LIFO, SpecificId, WeightedAverage; LIFO for US-GAAP and US-TAX only) | Needs quantity units |
| Allocation | `Tiered` and `ByUnitsThenValue` absent | All 6 laws registered; allocates an explicit total or a journal-derived balance | PPA, ASC 970, waterfalls |
| External subledger | Clauses dormant | Clauses live; feed, verify and reconcile verbs | The main seam |
| Adjustment layers | Library types only | Anchor, coded entries and bridge; closed reason enum; V27 wiring incomplete | Tax and IFRS layers, with ill-fitting codes |
| Consolidation | Single book; no tiered NCI | Single book incl. partly owned intermediates; no multi-parent, cross-book, CTA, posted eliminations, unrealized-profit elimination or goodwill | REIT→TRS profit; CAD and NZD subsidiaries |
| FX translation | Open | Review calculations only | Canadian and NZ entities |
| CloseRun | Not started | Partial: reviewed task DAG, resume, rehearsal; 16-task cap; automatic task generation open (`fa-4o0`) | FF orchestrates the close |
| SoD | Unsigned names | Partial: issued Human tokens and signatures, but keyless `--as` bypass and missing `Approval.effects_digest` (V19) | FA's SoD evidence is hypothesis-grade |
| Scale | Unproven | V34: 0 of 20 SLOs active; V38 unproven | Monthly summaries |

**FA's own scoreboard** (§19–§20.1):
- 36 of 55 gate criteria declared working (G0 13/13, G1 5/7, G2 6/10, G3 3/8, G4 0/6);
- 72 of 83 invariant clauses live;
- execution on the current tree still needs a passing test transcript.

## 7. Forestry accounting requirements and how FA would carry them

### 7.0 Legend and cross-cutting constraints

**Verdict codes:**
- **G:** a general FA mechanism carries it; FF supplies the computation, policy and evidence.
- **D:** handled by the domain pack; FA only records the results.
- **U:** a clean fit needs an upstream FA change.

**Units (U).** FA has no green tons, MBF, m³, cords, CCF, acres, hectares or tCO2e.
- Only exact conversions belong in `ConversionLaw` rows: short ton = 907.18474 kg, and international acre = 4,046.8564224 m². Older US land records may use the survey acre [verify].
- MBF↔m³ and ton↔MBF must never be laws. Log rules (Scribner, Doyle, International ¼-inch) and green-weight factors vary with diameter, species and season, and are measured per sale, like FM's wet-to-dry moisture point (FM R4 §7.4).
- *Interim (FM §21.3.6):* money-only legs, with quantities in Workpapers and in FF's volume ledger. Quantity legs start in the first open period after FA ships units, without back-posting.

**Dimensions.** There are eight kinds. Never use `fund` or `grant`: `fund` drives `FundBalance` closing semantics (FM §21.4), which makes it a tempting but wrong home for TIMO funds. The mapping is in §9.

**Rates (U).** Stumpage series (TimberMart-South, Forest2Market, state tables), log price decks and carbon prices cannot be `Rate` documents. Use `Workpaper` or `Spreadsheet` until FA admits non-currency rates (FD-FA-06).

**Document kinds (U).** Interim mapping:
- deeds and easements → `Contract`/`Disclosure`;
- cruises and appraisals → `Workpaper`/`Other`;
- scale tickets → `ReceivingReport`;
- buyer-mill scale summaries → graded `Connector` or `ThirdPartySigned`.

**Fair value (U).** There is no fair-value law; `Revaluation` is tied to FX laws (`fx_laws.toml`). IAS 41, ASC 946 and carbon marks post as `Adjusting` entries, and FF owns the valuation.

### 7.1 Timber depletion: pools, blocks, IRC §611, Form T

**Requirement.**
- **GAAP:** timber cost is capitalized by depletion pool, usually a region or working circle. It is charged as harvested at volume × (net pool carrying value ÷ merchantable volume). Rates are recomputed at least annually and revised prospectively. Pool design and the treatment of pre-merchantable timber vary by filer [verify].
- **Tax:** §611 and Reg. §1.611-3 allow cost depletion only. The unit is the block's adjusted merchantable basis ÷ the units in the block, and the deduction is units cut × unit. Pre-merchantable timber stays in a separate account until it becomes merchantable.
- **Form T** reports acquisitions (Part I), depletion (Part II), sales (Part III) and reforestation (Part IV) [verify current structure and thresholds].

**FA mechanism (D + G).**
- **Rate engine (D).** FF's timber-account register holds:
  - volumes by product class, and basis by account;
  - growth and yield, and cruise remeasurements;
  - pre-merch → merch transfers;
  - GAAP pool rates and tax block units.

  Canon cannot multiply or divide variables, so FF computes every amount.
- **Posting (G).** A monthly external-subledger summary per (pool, book): Dr depletion / cost of timber sold (`product`, `region`), Cr merchantable timber (pool leaf). The volumes ride in the Workpaper.
- **Alternative posting.** `RecordEvent` with the `Depreciation` event kind, plus a Canon rule that only determines accounts. This keeps `DERIVED_FROM` lineage but stretches that kind's meaning.
- **Asset schedules do not fit.** They are straight-line and immutable, so they cannot express units-of-production depletion.
- **Rate changes** apply going forward. If a cruise true-up adjusts an amount already booked, that adjustment uses `EstimateChange`.
- **Tax-vs-GAAP differences** (pools, §631(a) step-ups, §194) go in a tax adjustment layer. The nearest existing reason code is `M1TemporaryDepreciation`. *Ask:* registry-driven codes, such as `TimberDepletionBasis`, `Sec631aFmvStepUp`, `Sec194Amortization` and `IAS41FairValue`.
- **Form T** is an FF `Custom` `StatementDefinition` over the tax book plus FF volume schedules, citing FA certificates.

### 7.2 §631(a) and §631(b)

**Requirement.**
- **§631(a):** an owner or contract holder of timber held more than one year may elect to treat cutting as a sale.
  - Gain = FMV on the first day of the tax year − adjusted depletion basis, treated as §1231 gain.
  - That FMV becomes the cost of the timber for manufacturing.
  - This underlies capital-gain treatment in integrated and TRS harvest structures. Election mechanics after AJCA 2004 are [verify].
- **§631(b):** disposal of timber held more than one year under any form of contract is a sale.
  - After AJCA this covers lump-sum as well as pay-as-cut contracts.
  - The disposal date is generally the cut date, unless the payment-date election is made [verify].
- **REITs:** HERA 2008 treats §631(a) gain as qualifying REIT income [verify].

**FA mechanism (D + G).**
- **§631(a)** lives only in the tax layer. FF's tax pack computes the step-up and posts an `Adjusting` entry: Dr timber transferred to inventory at FMV / Cr timber basis / Cr §631(a) gain. Evidence:
  - the first-day appraisal (`ThirdPartySigned`);
  - the election statement (`Memo`/`Disclosure`);
  - a human review.
- **§631(b)** characterization is a tag on GAAP stumpage revenue and on tax disposals, carried in the `department` dimension or in chart leaves (§9).

### 7.3 §194 reforestation deduction and amortization

**Requirement.**
- Up to $10,000 of qualifying reforestation cost per qualified timber property per year is deductible ($5,000 married filing separately).
- The excess is amortized over 84 months with a half-year convention.
- Under GAAP, reforestation is typically capitalized into timber. Policies on fertilization and timber stand improvement vary [verify per filer].

**FA mechanism (G; a good fit).**
- **GAAP book:** capitalize through `PostEntry` or the monthly silviculture feed into the pre-merchantable pool leaf.
- **Tax layer:** the immediate deduction is an `Adjusting` entry.
- **Amortization:** the 84-month amortization fits FA's native asset schedule. Run `fa schedule asset` (kind Amortization) on the capitalized leg, with 84 monthly periods starting at mid-year and zero salvage, then `fa amortize`.
- **Granularity:** a schedule binds one live `Original` acquisition debit leg. The tax book must therefore post one leg per pool, where a pool is one qualified timber property for one year.

### 7.4 Acquisition basis allocation (ASC 805/805-50, ASC 360, tax)

**Requirement.**
- **Asset acquisitions.** Most timberland purchases are asset acquisitions under ASC 805-50. They pass the ASU 2017-01 screen because substantially all fair value sits in similar identifiable assets. Cost is allocated by relative fair value, transaction costs are capitalized, and no goodwill arises.
- **Business combinations.** Buying an operating company with mills or management is a business combination [verify case by case].
- **Components:** bare land; merchantable timber; pre-merchantable timber; roads, bridges and culverts; and sometimes mineral, carbon or HBU value.
- **Tax.** Tax requires a land/timber allocation (Reg. §1.611-3, and §1060 for a trade or business [verify]), reported on Form T Part I.
- **Afterwards,** land and timber sit under ASC 360 (§7.14).

**FA mechanism (G; a strong fit).**
- **Allocation.** `fa allocate` with `LargestRemainder` or `ProRataResidualToNamed`, driven by the appraisal's relative fair values, distributes the exact price across component leaves and conserves it to the cent.
- **Dimensions.** Legs carry `region` (tract) and `project` (transaction).
- **Evidence:** the purchase agreement (`Contract`), closing statement, appraisal (`ThirdPartySigned`), cruise (`Workpaper`) and title documents.
- **Tax.** A different tax allocation goes in the tax layer.
- **Gaps.**
  - FA has no business-combination machinery; goodwill is "not modeled yet" (`consolidation.rs:209`). FF computes and posts an ASC 805 combination itself.
  - Setting the opening depletion rate for the acquired pool is FF work.

### 7.5 US GAAP historical cost vs IFRS IAS 41 fair value (IFRS 13 Level 3 DCF)

**Requirement.**
- **IAS 41.** Standing timber is a consumable biological asset; under the 2014 amendment it is not a bearer plant.
  - It is measured at fair value less costs to sell (FVLCS), with changes in profit or loss.
  - Land is separate (IAS 16 or IAS 40).
  - Harvested logs are measured at FVLCS at harvest, which becomes their IAS 2 cost.
- **Fair value** is typically IFRS 13 Level 3: a DCF over harvest schedules, prices, costs, growth and discount rates. Disclosures cover unobservable inputs and sensitivities (IFRS 13.93), and the IAS 41.50 reconciliation.
- **US GAAP** has no fair-value model for biological assets: cost, depletion and ASC 360 impairment.
- **Who reports which:** Nordic, New Zealand, Brazilian and Chilean owners report under IAS 41; US REITs report at cost [verify filers].

**FA mechanism (G + D + U).**
- **Topology.** An IFRS `AdjustmentLayer(of: US GAAP book)` holds only the differences: remove depletion, add fair-value changes, and remeasure harvested produce. `recon.book_to_book` then produces the GAAP-to-IFRS bridge.
  - The anchor and bridge exist, but there is no `IAS41FairValue` code, and V27 lists the layer wiring as incomplete.
  - *Interim:* two full books.
  - A pure-IFRS reporter, such as a New Zealand subsidiary, can keep IFRS as its primary book.
- **Valuation (D).** FF's growth-and-yield simulator and DCF produce the fair value, the Level 3 inputs, the sensitivities and the IAS 41.50 reconciliation.
- **Posting.** Each remeasurement is an IFRS-book `Adjusting` entry carrying the valuation Workpaper, the independent valuer's report (`ThirdPartySigned`) and a human review. The nearest reason code is `EstimateChange`.
- **Sensitivities.** `fa scenario fork|run|diff` gives certified what-ifs on discount rates and price decks.
- **Asks:** a family of fair-value remeasurement laws, and non-currency `Rate` documents.

### 7.6 Timber REIT structure: TRS, 90% distribution, built-in gains

**Requirement.**
- **Entities.** The REIT holds timberland and earns qualifying income: stumpage, §631(b) gains and, after HERA, §631(a) gains [verify].
  - TRSs hold activity that would be bad income or prohibited transactions: harvesting, log merchandising, manufacturing, and HBU or development.
  - Some REITs use an UPREIT operating partnership (OP).
- **Rules [verify details]:**
  - 75% and 95% gross-income tests;
  - TRS securities at most 20% of total assets;
  - at least 90% distribution of REIT taxable income (§857(a));
  - 100% taxes on prohibited transactions (§857(b)(6), with a timber safe harbor) and on non-arm's-length REIT–TRS dealings (§857(b)(7));
  - §1374 built-in-gains tax on former C-corporation assets over five years (Reg. §1.337(d)-7).
- **Income tax.** ASC 740 applies mainly to the TRSs.

**FA mechanism.**
- **Topology (G).**
  - One USD multi-entity book, with the REIT, TRSs and OP as `legal_entity` values.
  - Intercompany stumpage (the REIT sells standing timber to a TRS on pay-as-cut terms) uses `pair_key`/`INTERCOMPANY_WITH`. Lantern `recon.intercompany` matches the pairs.
- **Consolidation (gap).** `fa consolidate` eliminates intercompany balances, but "a sale into inventory leaves unrealized profit, which consolidation does not eliminate yet (fa-76hy)" (`consolidation.rs:206`). REIT stumpage sitting in TRS log or lumber inventory is exactly this case. *Interim:* FF computes the elimination and posts it in a consolidation adjusting layer that cites the FA certificate.
- **Compliance (G + D).**
  - One tax layer per filer.
  - FF's REIT compliance engine runs the income, asset and distribution tests, prohibited-transaction monitoring and the BIG register over certified rows.
  - Income-test classes go in `department` or chart leaves.
- **Arm's-length control.** FF compares intercompany stumpage prices with market series and files the comparison as evidence.

### 7.7 TIMO fund accounting: NCREIF appraisal marks, fees, carried interest

**Requirement.**
- **Funds.** TIMOs run closed-end LP funds and separate accounts. Funds report as investment companies (ASC 946) at fair value (ASC 820, Level 3). Independent appraisals are typically annual, with interim updates [verify].
- **NCREIF.** Managers contribute property data to the NCREIF Timberland Property Index (NTI), which reports appraisal-based income and appreciation returns.
- **Economics:**
  - management fees on committed capital, invested capital or NAV;
  - a waterfall: return of capital, preferred return, GP catch-up, then carried interest;
  - LP capital accounts, calls and distributions;
  - property-level books for separate-account (SMA) clients.

**FA mechanism.**
- **Topology (G).** One book per fund (each a legal entity with one functional currency). One book for the manager. One per SMA client whose books the TIMO keeps.
- **Marks (G + D).** Unrealized appreciation is an `Adjusting` entry, with the appraisal as `ThirdPartySigned` evidence. FF computes NCREIF-format returns from certified cash income and marks.
- **Waterfall (G, partial).** FA's `Waterfall(tiers)` law splits a distribution exactly once FF has computed the tier caps. Hurdle and IRR math stay in FF.
- **Fees.** `Accrue`, with the LPA as `Contract` evidence.
- **LP capital (U).** Native subledgers are AR/AP control leaves with a required party dimension. There is no partner-capital subledger.
  - *Interim:* equity leaves per LP class plus an FF capital-account register.
  - *Ask:* a partner-capital subledger kind.
- **Avoid two traps.** Do not use the `fund` dimension. Do not use the `investor_capital` role, which is a Liability defined for Ponzi-style analytics (`account_roles.toml:70–73`).
- **Differentiator.** Per-LP `.fab` bundles that LPs can verify offline.

### 7.8 HBU land sales and real-estate development

**Requirement.**
- **Buyers.** Higher-and-better-use (HBU) land sells to developers, recreational buyers and conservation buyers.
- **Recognition.** ASC 610-20 applies when land is not an output of ordinary activities, and ASC 606 when real-estate sales are an ordinary business. Weyerhaeuser, for example, reports a real-estate and natural-resources segment [verify name].
- **Development.** ASC 970 capitalizes project costs, allocating common costs by relative sales value [verify paragraph]. Interest is capitalized under ASC 835-20.
- **REITs.** Dealer sales risk the prohibited-transactions tax, so development sits in a TRS or within the safe harbor.

**FA mechanism (G).**
- **Closing.** Each closing is one entry (`PostEntry` or `RecordInvoice`) recording:
  - the proceeds;
  - relief of the parcel's allocated land, timber and road basis;
  - the gain or revenue.
- **Cost allocation.** ASC 970 allocation uses `fa allocate` with a relative-sales-value driver.
- **Projects** use the `project` dimension and CIP leaves. FF computes capitalized interest.
- **Rollback taxes.** Current-use rollback taxes triggered by a sale go into cost of sale (§7.18).
- **Evidence:** purchase and sale agreement, recorded deed, settlement statement, appraisal.
- **Reporting.** FF's metrics must show land-sale gains separately; FF's deep research flags them as a quality-of-earnings issue.

### 7.9 Conservation easements

**Requirement.**
- **Sale.** Selling a permanent easement, often a working-forest easement that keeps timber rights, is a partial disposal of real-property rights.
  - Basis is allocated by before/after appraised value.
  - Gain = proceeds − allocated basis, and the land keeps the reduced basis.
- **Donation.** A donated or bargain-sale easement may be a §170(h) contribution. Syndicated-easement rules apply (Notice 2017-10; SECURE 2.0 limits on pass-through deductions) [verify].
- **Tracking.** The restriction permanently limits HBU, so it must be tracked.

**FA mechanism (G).**
- `fa allocate` with the before/after appraisal as driver, then an `Original` sale entry.
- **Evidence:** the recorded easement (`Contract`/`Disclosure`), the baseline documentation report and the appraisal.
- **Restriction.** The restriction is an FF land-register attribute. Once area units exist, a `Memo` tracker can hold encumbered acres.

### 7.10 Carbon credits: inventory or intangible, and buffer-pool reversal liabilities

**Requirement.**
- **Projects.** Improved forest management, afforestation and avoided-conversion projects earn credits under Verra, ACR, CAR or California ARB programs. A buffer-pool contribution is withheld.
- **Reversals.**
  - Unintentional reversals (fire, beetle) are usually covered from the buffer.
  - Intentional reversals (overharvest) oblige the owner to replace credits [verify per program].
- **US GAAP** has no settled standard for credits held. Practice is either inventory or an ASC 350 intangible. The FASB environmental credits project issued a proposed ASU in December 2024; its final status by late 2026 is unknown to this pass [verify].
- **IFRS** has no specific standard; IAS 2 or IAS 38 applies depending on the business model.
- **Contracts and obligations.** Offtake contracts fall under ASC 606, and reversal obligations under ASC 450.
- **Harvest interaction.** IFM commitments reduce future harvest, which feeds back into depletion and fair value.

**FA mechanism (D + G + U).**
- **FF's carbon ledger** owns:
  - project cost capitalization;
  - issuance by vintage and serial block;
  - buffer contributions and reversal risk;
  - the inventory-vs-intangible policy.
- **FA records:**
  - issuances, sales and retirements as `Original` entries, evidenced by registry statements (`Connector`/`ThirdPartySigned`);
  - reversal liabilities through `Accrue`;
  - `party` = registry or offtaker, and `project` = carbon project.
- **Lots.** With a `TCO2E` unit, `SpecificId` lots could hold serial blocks and `fa dispose` could relieve their cost. Until then, quantities stay in FF.

### 7.11 Timber deeds and stumpage revenue under ASC 606 (pay-as-cut vs lump-sum)

**Requirement.**
- **Pay-as-cut:** revenue is recognized as the buyer harvests and the timber is scaled, and is billed monthly from mill scale tickets.
- **Lump-sum deeds:** the buyer pays upfront for specified timber within a cutting period. Revenue is commonly recognized at closing, when control and risk of loss pass [verify per filer], together with depletion of the deeded volume.
- **Related items:**
  - deposits and performance bonds, which are liabilities;
  - overcut and undercut settlement;
  - delivered-log sales, recognized at delivery to the mill.

**FA mechanism (G).**
- **Pay-as-cut.**
  - `RecordInvoice` per buyer per month into a native AR subledger, with `party` = buyer mill and the `product` and `region` dimensions.
  - Buyer scale summaries are the evidence.
  - Cash applies through `ApplyReceipt`, and depletion flows through the §7.1 feed.
- **Lump-sum.** One `Original` entry per deed, evidenced by the deed (`Contract`) and the cruise.
- **Spreading revenue.** If policy spreads revenue over the cutting period, `Defer` cannot express a multi-period release: it is one Adjusting entry with `auto_reverse_on`. `Recognize` is still open (V09, V21), so FF computes and posts each period's release.
- **Controls:** `cutoff.period_boundary` and `duplicates.*`.

### 7.12 Cutting rights and leases (ASC 842)

**Requirement.**
- **Scope exclusion.** ASC 842-10-15-1 excludes leases of biological assets, including timber. IFRS 16.3 excludes lessee leases of IAS 41 biological assets [verify exact text].
  - Cutting rights and stumpage purchases are therefore prepaid timber, deposits or intangibles.
- **In scope:** ground leases, mill sites, harvest and haul equipment, and offices.
- **Judgment.** Whether a land lease for growing timber is in scope is a judgment call [verify].
- **Canada.** Crown tenures are licences, not leases (§7.19).

**FA mechanism (G + D).**
- **Lease engine.** `Instrument{kind: Lease}` exists, but FA has no lease engine. FF computes ROU assets, liabilities, interest and amortization, and posts them through `PostEntry`/`Accrue`.
- **FA's own tools.** A straight-line schedule could amortize a stable ROU asset. Effective-interest math for the liability is beyond FA.
- **Prepaid cutting rights** are asset leaves, relieved into log inventory through the monthly feed.

### 7.13 Log and lumber inventory (LIFO/FIFO, NRV)

**Requirement.**
- **Items:** log yards, chips, lumber, panels and pulp.
- **ASC 330:** lower of cost and NRV under FIFO or average cost, or LCM under LIFO. Some US producers use LIFO [verify].
- **IFRS** prohibits LIFO (IAS 2.25) and allows NRV write-down reversals; US GAAP allows no reversals.
- **Harvested logs** enter inventory at FVLCS under IAS 41, and at depletion plus logging and haul cost under US GAAP.

**FA mechanism (G + U).**
- **Lots.** FA's lot laws now reach posting: `FIFO`, `LIFO` (US-GAAP and US-TAX only), `SpecificId` and `WeightedAverage`, with `fa dispose`. They need quantity units, which do not exist yet.
- *Interim:* FF's log and lumber subledger posts monthly external summaries per (mill, family, book).
- **NRV** write-downs are per-book `Adjusting` entries. The reversal policy is a per-book policy object.
- **Controls:** `aging.inventory`, `expense.capitalization`.

### 7.14 Mill PP&E and impairments

**Requirement.**
- **Assets:**
  - sawmills, panel mills and pulp mills;
  - permanent roads, as land improvements;
  - temporary roads, amortized with harvest [verify policy variation].
- **Impairment:** ASC 360 two-step (undiscounted recoverability, then fair value), or IAS 36 with reversal.
- **Closures** are depreciated on an accelerated basis.
- **Tax:** MACRS.

**FA mechanism (G, with one significant gap).**
- **What works.** Asset schedules give straight-line depreciation with salvage (`fa depreciate`), and `fa dispose` posts disposals.
- **The gap.** Schedules "cannot be amended or duplicated for the same acquisition leg". Impairment, changes in life or salvage, and closure acceleration all change the base or life going forward.
- *Interim:* FF's PP&E register owns any asset that may be impaired or re-lived, and posts computed depreciation. FA schedules are reserved for stable assets.
- *Ask:* journaled schedule supersession, which reprices the remaining periods with lineage (`EstimateChange`).
- **Impairment tests** (asset groups, cash flows, fair value) are FF's. They are rehearsed as FA scenarios, then posted as `Adjusting` entries above agent ceilings, so a human approves them.

### 7.15 ARO and reforestation obligations

**Requirement.**
- **Mill AROs** fall under ASC 410-20 or IAS 37: landfills, lagoons, and conditional asbestos AROs.
- **Canadian Crown licensees** record basic-silviculture obligations as present-valued liabilities when they harvest [verify for West Fraser and Canfor].
- **US private land.** Forest practices acts (Oregon, Washington, California) require replanting. Filers generally capitalize reforestation as incurred rather than accrue it; accrual is a policy judgment [uncertain].
- **IAS 41.** The obligation feeds the fair-value cash flows.

**FA mechanism (D + G).**
- FA has no present-value or accretion law, and `RecurringSchedule` is fixed-amount only (FM R4 §5.7).
- FF computes recognition, accretion and revisions: ASC 410 layers vs IAS 37 remeasurement.
- FF posts `Original`, `Accrue` and `Adjusting` (`EstimateChange`) entries.
- The cutblock obligation schedule is an FF register.

### 7.16 Insurance and casualty, including timber casualty-loss deductions

**Requirement.**
- **GAAP.**
  - Write off the carrying value of timber destroyed by fire, hurricane, ice or beetle.
  - Recognize insurance recoveries when probable; involuntary-conversion gains fall under ASC 610-30 [verify].
  - Salvage harvests accelerate depletion.
- **Tax.**
  - A §165 timber casualty loss is the lesser of the FMV decline and the adjusted basis of the single identifiable property, generally the depletion block (Rev. Rul. 99-56 [verify]).
  - §1033 can defer involuntary-conversion gain.
- **Insurance.** Many large owners self-insure standing timber [verify].

**FA mechanism (G + D).**
- **Estimate.** FF's disturbance module estimates the affected volume and basis from imagery and cruises.
- **Write-off.** The write-off is an `Original` entry, because it is a new event, not an estimate change. It carries the casualty Workpaper, the imagery and the cruise.
- **Recoveries** are receivables, with `party` = insurer.
- **Tax and salvage.** The tax computation lives in FF's tax pack. Salvage sales use the normal harvest feed with a salvage `product` value.

### 7.17 Severance and yield taxes by state

**Requirement.** These are state taxes on harvest value or volume, with varying bases and payers [verify all current rates]:
- California timber yield tax: a percentage of CDTFA harvest values;
- Washington forest excise tax: a percentage of DOR stumpage values;
- Oregon forest products harvest tax: a rate per MBF;
- severance taxes in Louisiana, Mississippi, Alabama and Arkansas;
- Virginia's forest products tax;
- North Carolina's primary forest product assessment.

**FA mechanism (D + G).**
- **Computation.** FF's jurisdiction packs compute these taxes, because a tax engine is an FA anti-goal.
- **Posting.** FA records monthly `Accrue` entries per state, with `party` = the revenue department. Each carries the computation Workpaper and the filed return (`Disclosure`).
- **Rates and rounding.** Progressive schedules can use the `Tiered` allocation law, and statutory rounding the `TaxAuthority` laws.

### 7.18 Ad valorem and current-use property tax programs

**Requirement.** Forest land is often assessed at use value, with recapture on conversion [verify mechanics]. Programs include:
- Washington Designated Forest Land;
- Oregon forestland special assessment;
- California TPZ;
- Georgia CUVA and FLPA;
- Texas 1-d-1;
- Wisconsin MFL, Maine Tree Growth, New York 480-a and Pennsylvania Clean and Green.

The accounting has two parts:
- property tax expense;
- a contingent recapture (ASC 450), which becomes a cost of sale on HBU conversion.

**FA mechanism (G + D).**
- **Accrual.** A monthly `Accrue` by county (`party`) and tract (`region`).
- **Recapture.** FF's parcel register tracks enrolment and recapture exposure. The exposure is disclosed through a `Memo`/`OffBalance` tracker (memo legs balance among themselves, FA plan §4.2), and recognized when triggered.

### 7.19 Canadian stumpage and Crown dues

**Requirement** [verify program specifics].
- **Charges.** Licensees on Crown land pay provincially set stumpage or dues:
  - BC's Market Pricing System, billed from scale data;
  - Alberta timber dues;
  - Ontario Crown charges, with trust components;
  - Québec's BMMB auction-based pricing.
- **Obligations.** Basic silviculture obligations become provisions (§7.15).
- **No timber asset.** Licensees do not own the land, so timber is not on the balance sheet; stumpage is a component of log cost.
- **Softwood duties.** Anti-dumping and countervailing duty deposits on softwood lumber are a material P&L and contingency item [verify practice].

**FA mechanism (G + D + gap).**
- **Books.** CAD is a registered unit, so Canadian entities get CAD-functional books.
- **Crown invoices** (`party` = the ministry; graded `ThirdPartySigned` or `Connector`) post through `RecordBill`. FF's tenure module reconciles scale data to invoices and accrues unbilled stumpage.
- **The gap.** Consolidating into a USD parent needs cross-book translation and CTA posting, which FA has only as review calculations (`fa-q3cx`).
  - *Interim:* FF computes the translated figures and cites FA certificates (FM §21.3.6).

### 7.20 JV and partnership structures

**Requirement.**
- **Forms:**
  - timberland JVs and LLCs;
  - partly owned foreign subsidiaries with NCI;
  - UPREIT OP units held by NCI;
  - TIMO co-investments;
  - undivided-interest co-tenancies.
- **Methods:** the equity method (ASC 323 / IAS 28), consolidation with NCI, and occasionally proportionate consolidation.
- **Tax:** §704(b) allocations, and §704(c) for contributed timberland with built-in gain [verify].

**FA mechanism.**
- **What works (same currency, single parent).** A multi-entity book with basis-point `OWNS` edges, and `fa consolidate`, cover NCI, including partly owned intermediates.
- **What does not work:**
  - multi-parent ownership, which is refused;
  - foreign-currency JVs, since translation is not posted;
  - the equity method. `relationship_bases.toml` has only the `significant_influence_associate` and `joint_venture` bases.
- *Interim:* FF's JV engine computes equity pick-ups from partners' `.fab` bundles or certified statements, and posts them with that evidence.
- **Operator billing** uses native AR/AP, split by participating interest with `Allocate`.
- **Tax capital accounts** are FF registers.

### 7.21 Summary matrix

| # | Requirement | Verdict | Carried by (FA) | FF pack part / upstream ask |
|---|---|---|---|---|
| 1 | Depletion (pools, §611 blocks, Form T) | D + G | Monthly feed; `Adjusting`; tax layer | Depletion register; Form T; ask: units, reason codes |
| 2 | §631(a)/(b) | D + G | Tax-layer `Adjusting`; tags | Timber tax engine; ask: reason codes |
| 3 | §194 | G | Native 84-period schedule in tax layer | Tax engine |
| 4 | Acquisition allocation | G | `fa allocate` with appraisal driver | Acquisition engine |
| 5 | IAS 41 / IFRS 13 | D + G + U | IFRS layer; `Adjusting`; scenarios | FV/DCF engine; ask: FV law, codes, non-currency rates |
| 6 | REIT / TRS | G + D + gap | Multi-entity book; `pair_key`; tax layers | REIT compliance; ask: unrealized-profit elimination |
| 7 | TIMO funds | G + D + U | Book per fund; `Waterfall`; `Accrue` | NAV engine; ask: partner-capital subledger |
| 8 | HBU / development | G | `PostEntry`; `fa allocate`; `project` | Land module |
| 9 | Conservation easements | G | `fa allocate`; `Original` | Land-register encumbrances |
| 10 | Carbon credits | D + U | `Original`/`Accrue`; later lots | Carbon ledger; ask: `TCO2E` |
| 11 | Stumpage / deeds (ASC 606) | G | `RecordInvoice` AR; `Original` | Sales engine; ask: `Recognize` |
| 12 | Leases / cutting rights | D + G | `PostEntry`; prepaid leaves | Lease module |
| 13 | Log and lumber inventory | G + U | Feed; NRV `Adjusting`; later lots | Inventory subledger; ask: units |
| 14 | Mill PP&E / impairment | G + gap | Schedules for stable assets; `Adjusting` | PP&E register; ask: schedule supersession |
| 15 | ARO / reforestation | D + G | `Accrue`/`Adjusting` | Obligation register |
| 16 | Casualty / insurance | D + G | `Original`; receivables | Disturbance module |
| 17 | Severance / yield taxes | D | `Accrue`; `TaxAuthority` rounding | State tax packs |
| 18 | Current use / ad valorem | D + G | `Accrue`; memo trackers | Parcel tax register |
| 19 | Canadian stumpage | G + D + gap | CAD book; `RecordBill` | Tenure module; ask: cross-book translation |
| 20 | JV / partnership | G + D + gap | `OWNS`; `fa consolidate`; billing | JV engine; ask: equity method, multi-parent |

## 8. Proposed FF forestry domain pack (DESIGN)

**Crates.** The names are placeholders pending FF's crate-prefix decision:
- `ffor-timberacct`: the timber, volume and inventory subledger;
- `ffor-acctpack`: the pack;
- `ffor-metrics`: metrics;
- `ffor-fa-bridge`: the **only** FA client. It talks to `fad` and `fa --json`, with a signed intent outbox as the fallback (FM §21.3.1).

**The 20 parts.** §7.21 shows how FA records each one.

| # | Part | FF computes |
|---|---|---|
| 1 | Timber-account and depletion register | Volumes, basis, GAAP rates, tax units, pre-merch → merch, cruise true-ups |
| 2 | Harvest and timber sales | Billing from scale data; pay-as-cut, lump-sum and delivered logs; deposits and bonds |
| 3 | Silviculture capitalization and §194 pools | Capitalization policy; qualified-timber-property pools |
| 4 | Acquisition and basis allocation | Relative-FV allocation; business screen; Form T Part I |
| 5 | Log, chip, lumber and panel inventory | Costing; NRV; point-of-harvest cost |
| 6 | Mill and road PP&E, impairment | Register; asset groups; tests |
| 7 | IAS 41 / IFRS 13 valuation | DCF, Level 3 inputs, sensitivities, IAS 41.50 |
| 8 | Timber tax engine | §611, §631, §194, §165, §1033, Form T |
| 9 | REIT/TRS compliance | Income and asset tests, distribution, §857(b)(6)/(7), BIG |
| 10 | Fund and NAV | ASC 946 marks, NCREIF returns, fees, waterfall caps, capital accounts |
| 11 | Land, HBU and development | Basis relief; ASC 970 allocation; interest |
| 12 | Conservation easements | Before/after allocation; encumbrances |
| 13 | Carbon and environmental credits | Costs, vintages, buffer, reversal risk |
| 14 | Obligations, casualty and insurance | PV and accretion; casualty basis; recoveries |
| 15 | Jurisdiction packs | Severance and yield, current use, Canadian stumpage and silviculture, softwood duties |
| 16 | JV, partnership and consolidation | Equity method, NCI, OP units, §704(c), interim FX translation |
| 17 | Leases and cutting rights | ROU assets and liabilities; prepaid stumpage |
| 18 | Chart spec, dimension map, Canon account-determination library, StatementDefinitions | Segments, timber roll-forward, IAS 41.50, Form T and NCREIF schedules |
| 19 | Metrics | Adjusted EBITDA, CAD/FAD, realized $/ton, harvest volume, growth-to-drain, NAV per share and per acre |
| 20 | Close orchestrator and forestry controls | §9 order, and the controls below |

**Part 20 controls.** Each runs over certified reads and files its results as evidence:
- scale ticket ↔ invoice ↔ harvest record;
- cruise-to-cut variance, which feeds back into depletion rates;
- the standing-inventory identity, opening + growth − mortality − harvest ± remeasurement = closing (from FF's deep research);
- harvest vs sustainable yield;
- intercompany stumpage price vs market;
- the parcel register vs the GL;
- REIT test drift;
- reused Lantern procedures: `expense.capitalization`, `cutoff.period_boundary`, `duplicates.*` and `aging.inventory`.

## 9. FF integration sketch (DESIGN)

**Doctrine.** FM §21.1 carries over:
- FA is the only book of record;
- FF owns physical truth and estimates;
- there is no second posting universe;
- agents prepare and humans authorize;
- every policy choice is a named, versioned FF policy object with an approver. In forestry these choices include depletion pool design, silviculture capitalization, lump-sum recognition, IAS 41 adoption, the §631(a) election, the carbon accounting model and reforestation accrual.

**Book topology.**
- One FA book per (functional-currency group × primary basis): USD US GAAP, CAD and NZD.
- Within a book, `legal_entity` is the balancing dimension (REIT, TRSs, OP). TIMOs get one book per fund.
- Layers: a tax layer per filer, an IFRS layer where IAS 41 applies, and a management layer for non-GAAP figures.
- FF's own `registries/books.toml` maps (entity, basis) to book.

**Dimension map.** The eight kinds are mapped as follows; `fund` and `grant` are never used.

| FA dimension | FF meaning |
|---|---|
| `legal_entity` | REIT, TRS, OP, fund LP, SMA client entity |
| `party` | Buyer mills, loggers, haulers, registries, offtakers, governments and Crown ministries, JV partners, LPs, insurers |
| `region` | Country > state/province > operating region > **GAAP depletion pool** > tract |
| `segment` | Reportable segment (Timberlands, Real Estate/ENR, Wood Products); asset group |
| `cost_center` | Forest operations function (harvest admin, silviculture, roads); mill departments; corporate |
| `project` | Acquisition or disposal, development, carbon project, easement, road project, AFE |
| `product` | Species × product class (pine sawtimber, chip-n-saw, pulpwood, hardwood, export logs); lumber, OSB, plywood |
| `department` | Spare; proposed for sale method / REIT income-test class |

Tax depletion blocks may differ from GAAP pools, and one `region` hierarchy cannot hold both. In the interim, use tax-book chart leaves per block. Custom dimension kinds (FD-FA-03) are the clean fix.

**Flows and keys.**
- **Monthly summaries** per (pool or mill, family, period, book), for the families `harvest`, `depletion`, `silv`, `loginv` and `carbon`.
- **Per-transaction entries** for discrete events.
- **Key format:** `ffor1:<book>:<slot_kind>:<pool|mill|txn>:<family>:<period>:g<gen>`.
- **Overflow** splits by `party`, then `product`, then `region` leaf.
- **Source digests** are BLAKE3 MMR roots, matching FA rather than FM's SHA-256 generator.

**Evidence triple.** As in FM, each summary carries three pieces of evidence:
1. an FF Workpaper;
2. a third-party document: a buyer scale summary, appraisal, recorded deed, registry statement or Crown invoice;
3. an independent human review.

Forestry has unusually rich third-party evidence.

**Close order.** There are 18 steps:
1. Bank reconciliation.
2. Scale reconciliation.
3. Billing.
4. Depletion.
5. Silviculture.
6. Inventory and NRV.
7. Depreciation.
8. Land and easements.
9. Carbon.
10. Tax accruals.
11. Obligation accretion.
12. IAS 41 and fund marks.
13. Fees and carry.
14. JV billing.
15. Intercompany matching and unrealized profit.
16. FX revaluation.
17. Consolidation.
18. Statements, metrics and REIT monitors.

That exceeds `max_close_run_tasks = 16` (`registries/limits.toml`). FF must merge steps, run two CloseRuns, or ask FA to raise the cap. FF orchestrates the close until FA's automatic task generation lands (`fa-4o0`).

**Acceptance.** Adopt FM's FA-ACC-01…13 at FF's pin, and add these tests:
- the §194 schedule reproduces the tax amortization to the cent;
- `fa allocate` conserves the purchase price;
- a REIT→TRS pair matches, and the missing native unrealized-profit elimination is flagged;
- CAD translation reproduces FF's interim figures.

## 10. Upstream asks to FA

FA's bridge freeze (§20.1) holds back new verbs, tools and procedures until truth, operability and authority hold. Registry rows are lighter asks.

**P0**
1. **Units:** short ton, metric tonne, MBF, m³, cord, CCF, acre, hectare and tCO2e, plus single-sided statistical twins. Exact conversion laws for mass and area only (extends FD-FA-01).
2. **Custom dimension kinds**, to separate tax blocks from GAAP pools and to carry the income-test class (FD-FA-03).
3. **Cross-book consolidation:** translation and CTA posting, multi-parent ownership, elimination of unrealized profit in inventory, and goodwill (FD-FA-02; `fa-76hy`, `fa-q3cx`).
4. **Authenticated segregation of duties** (V19).

**P1**
5. Registry-driven book-to-book reason codes with forestry entries (extends FD-FA-10).
6. A fair-value remeasurement law, and non-currency `Rate` documents (extends FD-FA-06).
7. Asset-schedule supersession, and a units-of-production or depletion schedule kind (extends FD-FA-09).
8. A partner-capital subledger kind.
9. `Recognize` multi-period schedules.
10. Forestry document kinds: cruise, scale ticket, appraisal, deed or easement, permit, registry statement.
11. Custom REA event kinds (FD-FA-04).
12. Canon multiplication, division and tables (FD-FA-05).
13. A decision on where the equity method lives (FD-FA-13).
14. A higher CloseRun task cap.

## 11. Risks and open questions

**Risks**
- **Maturity.** FA is RED at its last verified tip, and V34 and V38 are UNPROVEN. Mitigation: pin a revision, run FF's own acceptance suite, keep the outbox fallback, and never fork FA.
- **The judgment boundary.** Every [verify] item is a tax or GAAP claim that needs a primary source before it becomes a policy object. The likeliest to be wrong in detail are:
  - state tax rates;
  - AJCA and HERA mechanics;
  - the carbon standard's status;
  - Canadian obligation practice;
  - Rev. Rul. 99-56.
- **Dimension scarcity.** Eight kinds must carry pools, blocks, products, tracts and income-test classes. Until custom kinds land, chart-leaf encoding will multiply accounts.
- **Immutability vs estimate churn.** Cruise and appraisal revisions are frequent. FF must route them as prospective estimate changes, not restatements, so that `AS ORIGINALLY REPORTED` keeps its meaning.
- **The REIT→TRS gap.** Unrealized stumpage profit in TRS inventory is not eliminated natively, and it is a material, recurring item for integrated REITs.

**Open questions**
- Does the CLI's external-detail JSON accept dimension kinds beyond `entity` and `party`? The kernel struct does. FF must confirm this before relying on `region` and `product` in feeds.
- Can `PostBatch` carry external-subledger members (FM OPEN-B4-03, FD-FA-15)?
- Will FA admit a delegated, authenticated reviewer (FM OPEN-BULL-3)? The answer decides whether forestry posting finer than monthly is ever feasible.
