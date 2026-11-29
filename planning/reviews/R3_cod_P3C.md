# Round 3 review · Part III-C

The highest-risk failures are the FA handoff and entity-aware financial outputs. The pinned FA interface requires a shorter wire key and reviewed native detail. Uncertain publication needs durable reconciliation. Eligible timber elections and consolidation workpapers need independent paths so the system can explain both legal-entity cash and group economics.

## Ranked changes

| Rank | Change | Plan and bead scope | Net UTF-8 bytes |
|---:|---|---|---:|
| 1 | Make the FA commit state durable and reconcilable | §25.3–§25.7 · BD-503/504 | +7,293 |
| 2 | Route by evidenced legal entity and eliminate internal profit by lot | §25.3–§25.7 · BD-512 | +5,052 |
| 3 | Correct the executable tax scope and separate arithmetic from character | §25.1/§25.4/§25.7 · BD-509–513 | +3,890 |
| 4 | Pack balanced workpapers and fence certificates from local outputs | §25.1/§25.3–§25.7 · BD-505–508 | +2,260 |
| 5 | Specify executable hazard inputs and joint tail accounting | §21.4–§21.10 · BD-367/380–385/474–475/494 | +2,748 |
| 6 | Freeze carbon edition admission and separate rights feasibility from valuation | §22.4–§22.7 · BD-476–482/484 | +2,130 |
| 7 | Size carbon studies from paired differences and preserve an inconclusive result | §22.4/§22.9 · BD-479/483/494 | +916 |
| 8 | Make obligations race-safe and differentiate source evidence from authorizations | §23.4–§23.7 · BD-368/382/386–388/396/485–486 | +2,773 |
| 9 | Define field evidence reconciliation and fix its gate denominator | §24.4–§24.7 · BD-402/487–493 | +2,565 |
| 10 | Make accounting performance measures auditable per period | §25.3–§25.7 · BD-514–518 | +2,045 |
| 11 | Restore decision reasoning for all ten risk ADRs | §21.3 | +1,104 |
| 12 | Restore decision reasoning for all nine carbon ADRs | §22.3 | +1,617 |
| 13 | Restore the obligation ADRs flagged by the probe and their siblings | §23.3 | +1,440 |
| 14 | Restore all seven field ADR rationales | §24.3 | +1,279 |
| 15 | Keep numerical examples reproducible and qualify synthetic gate bounds | §21.1/§21.9/§22.9/§23.7/§24.1 | +342 |
| | **Total** | §21–§25 | **+37,454** |

Byte counts apply to the extract, including final line endings, and exclude the review and other-part changes. The assembled baseline prose was 919,525 bytes at the review check.

## Detailed changes

### 1. Make the FA commit state durable and reconcilable

The pinned FA build caps idempotency keys at 64 bytes and returns a plan-bound certificate digest and entry identity. The original key has variable length, and a fresh call cannot share a fixed directory safely with a concurrent caller or a previous dry run. Treating every preflight timeout as an uncertain posting also creates slots that no lookup can clear. Persist event boundaries around the one posting effect. An exact repeat is a useful pin-conformance test. Production recovery should require a read-only, book-scoped observation because release authority, the book head and the current original intent can all change after a crash. The proposed compact key preserves the logical key in the ledger and checks for digest aliases before dispatch. I chose fail-closed handling of negative lookup results and no synthetic recovery pass for GATE-FA-01.
Pinned FA source checked with `git show` at `b91345bc` in `crates/fa-model/src/limits.rs`, `crates/fa-cli/src/cli.rs:11345` and `README.md:1771`.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -869,4 +869,5 @@
-- **ADR-ACCT-01 — FA only by subprocess and outbox.** The primary path is `fa --json` against a pinned FA. The
-  fallback is a signed intent outbox, with identical intent bytes and idempotency keys. Embedded FA code lives only in
-  a conformance tool outside every fforest closure. *Why:* linking would create a second posting universe.
-  *Rejected:* linking FA crates (spine §S9; GATE-FA-02).
+- **ADR-ACCT-01 — FA only by subprocess and outbox.** Both paths retain the same canonical FMT-FAINTENT-1
+  request. The live adapter compiles it into the pinned FA protocol after import. Only an external conformance
+  tool can link FA. *Why:* the subprocess keeps posting authority and replay in FA. The outbox keeps the exact
+  request available when the posting adapter is unavailable, without representing it as booked.
+  *Rejected:* linking FA crates (a second posting implementation would couple forestry to FA's private types).
@@ -879,9 +880,6 @@
-- **ADR-ACCT-03 — Slot automaton and keys** (R4 §4.2). Key:
-  `fforest1:<book>:<slot_kind>:<pool|mill|txn>:<family>:<period>:g<gen>:p<part>` (FMT-FAKEY-1), sent verbatim as FA's
-  intent `idempotency_key` (FA `README.md:48`). Each part is its own FA intent, and the parts sum to the slot's money
-  summary. A changed row set is a new generation, never a repack under old keys. States: `Planned` → `Prepared` →
-  `Imported` → `Reviewed` → `PlannedAtFa` → `Committed{entry, cert}`. FA 3 or 7 → `Refused`; FA 6 → `Replan`; a
-  timeout → `Unknown`, reconciled by key before retry (506). Drift is a reversal plus replacement at g+1 in an open
-  period, an Adjusting estimate change in a closed one. Families: harvest, depletion, silv, loginv, carbon, casualty.
-  FA dry runs consume no idempotency key (`README.md:1793`); commit does. *Why:* FA dedupes by key, so a resent part
-  never posts twice. *Rejected:* one key per slot, which an over-cap split breaks.
+- **ADR-ACCT-03 — One logical key per immutable generation and part.** The automaton and FMT-FAKEY-1 are below.
+  Changed rows mint a new generation. Changed authority or a stale FA snapshot requires a fresh plan and
+  authorization for the same immutable request. *Why:* a lost reply can be reconciled only if the same request
+  retains the same identifier across restarts. Separating generation from part permits balanced splits and
+  makes any already-booked parts visible during correction.
+  *Rejected:* one key per slot (later parts would collide), and new keys on retry (the first effect might exist).
@@ -913,11 +911,5 @@
-- **ADR-ACCT-10 — The call protocol** (CC-03; FA `b91345bc`). Every `fa` call runs in a fresh working directory
-  `<world>/fa-work/<key-digest>/` holding its inputs and outputs, because FA confines file reads and writes to the
-  caller's working directory or the daemon's file root (`README.md:1935`); outputs then go to CAS. (1) Each triple
-  member enters by `fa document add <file> --kind <k> --grade <g> --book <b> --json`, its oid recorded
-  (`Imported{doc}`). The grade is the true origin (the bridge's Workpaper is `AgentUpload`; only a human-supplied file
-  is `HumanUpload`), since FA checks presence and kind, not content (`README.md:80`). (2) `fa post --intent
-  intent.json --evidence <oid> --dry-run --plan-out plan.out --book <b> --json` → `PlannedAtFa`. (3) The outbox
-  records `Sent`, then `fa commit --plan plan.out --book <b> --json`. (4) Parsed success → `Committed{entry, cert}`;
-  anything else → `Unknown` (506), cleared only by `fforest acct slot reconcile <key>` finding the key in FA (lookup
-  [U], OPEN-ACCT-4), never by a resend. *Why:* each step leaves an FA record the bridge can reconcile by key, and
-  nothing commits that FA has not planned. *Rejected:* one direct `fa post`, whose timeout leaves no plan.
+- **ADR-ACCT-10 — Pin the call protocol and persist dispatch.** §25.4 owns the FA call and recovery states.
+  *Why:* a dry run evaluates posting laws and aborts the transaction. Once commit can have started, only a
+  verified positive receipt or authoritative reconciliation resolves its outcome.
+  *Rejected:* direct posting (it lacks the reviewed plan artifact), and blind commit replay (it bypasses
+  current authority and independent outcome reconciliation).
@@ -954,7 +946,24 @@
-pub struct FaIntent { key: SlotKey, family: SlotFamily, period: PeriodId, legs: Vec<MoneyLeg>,
-    workpaper: Digest, evidence: Vec<DocRef>, review: Option<AttestRef>, pin: FaPin }
-pub enum SlotState { Planned, Prepared { workpaper: Digest }, Imported { doc: DocOid },
-    Reviewed { attestation: AttestRef }, PlannedAtFa { plan: Digest }, Committed { entry: EntryRef, cert: CertRef },
-    Refused { fa_ref: String }, Replan, Unknown }
-pub struct FaPin { version: String, commit: String, binary_digest: Digest /* checked before every call */,
-    exit_table_digest: Digest }
+pub enum SlotKind { Pool, Mill, Txn }
+pub enum SlotFamily { Harvest, Depletion, Silv, Loginv, Carbon, Casualty, Elim, Reversal }
+pub struct PeriodId { year: u16, month: u8 } // civil YYYY-MM; map explicitly to pinned FA fiscal period
+pub struct SlotKey { book: String, kind: SlotKind, subject: String, family: SlotFamily,
+    period: PeriodId, generation: u32, part: u32 }
+pub enum Side { Debit, Credit }
+pub struct MoneyLeg { account: String, entity: EntityId, party: Option<PartyId>, side: Side,
+    amount: Money } // strictly positive nominal native currency, ledger rounding once
+pub struct DocOid(Digest32); // wire D: + 64 lowercase hex digits
+pub struct EntryRef { vid: [u8;16], digest: Digest32, recorded_at: u64 }
+pub struct CertRef(Digest32); // commit certificate digest, distinct from a retained report certificate
+pub struct AttestRef { vid: [u8;16], signed_digest: Digest32, reviewer: PrincipalId, workpaper: DocOid }
+pub struct FaPin { version: String, commit: String, binary_digest: Digest32, exit_table_digest: Digest32 }
+pub enum FaPostingClass { Original, Adjusting, Reversal } // local tags mapped by the pin adapter
+pub struct FaIntent { key: SlotKey, class: FaPostingClass, effective_date: CivilDate, workpaper: Digest32,
+    independent_source: Digest32, pin: FaPin, tenant: TenantId, world: WorldId, world_kind: WorldKind,
+    reverses: Option<EntryRef> }
+pub struct SignedOutboxIntent { principal: PrincipalId, key_id: Digest32,
+    intent_cas: Digest32, signature: [u8;64] }
+pub enum SlotState { Planned, Prepared, Imported { docs: Vec<DocOid> },
+    Reviewed { attestation: AttestRef }, PlannedAtFa { plan: Digest32 },
+    Sent { plan: Digest32, attempt: u64 }, Unknown { plan: Digest32, attempt: u64 },
+    Committed { entry: EntryRef, cert: CertRef }, Refused { fa_ref: String }, Replan }
+// Append transitions and evidence binding; state projection never discards artifacts from earlier states.
@@ -964,12 +973,62 @@
-**Exit translation** (FA's exit table differs from spine §S10). The FA exit rides in `cause.fa_exit` and FA's refusal
-code in `cause.fa_ref`. An unparseable reply is 505 after a dry run and 506 after a commit.
-
-| FA exit | FA meaning | fforest exit | Code |
-|---|---|---|---|
-| 0 | success | 0 | — |
-| 2 or 8 | usage; verification | 8 verification failure | FFOREST-REF-505 (bridge or pin defect) |
-| 3 | refusal | 3 domain-law refusal | FFOREST-REF-507 |
-| 4 or 5 | environment; foundation | 5 foundation I/O | FFOREST-REF-504 (slot stays `Prepared`) |
-| 6 | conflict | 6 conflict/stale | FFOREST-REF-507 (slot → `Replan`) |
-| 7 | safety | 7 safety/authorization | FFOREST-REF-507 |
-| none or timeout | — | 9 indeterminate | FFOREST-REF-506 (reconcile by key) |
+**Formats and ownership.** The packet is a forestry flat DTO (§30.6 P-4). The M4 accounting pack supplies
+workpaper bytes and typed money rows to the adapter. The adapter alone handles FA JSON and opaque native files.
+Logical key is ASCII `fforest1:<book>:<slot_kind>:<subject>:<family>:<period>:g<gen>:p<part>`. Book and subject
+are nonempty configured IDs in `[a-z0-9_-]+`; `pool|mill|txn` is a literal kind whose subject is its registered
+ID. Family is the lowercase variant, period is four-digit year (0001–9999) and zero-padded month (01–12).
+Generation and part are zero-based unsigned decimal without extra zeroes. Use SlotFamily Reversal with a witnessed link to the original part when a correction needs a reversing entry.
+The FA wire idempotency key is
+`fforest1:` + unpadded base64url(SHA-256(logical ASCII)); it is 52 bytes (DERIVATION, `r3_p3c_numbers.py`),
+within the pin's 64-byte limit. The full lowercase hex SHA-256 is `<key-digest>`. CAS binds wire to logical key
+per book and refuses 505 on any alias or changed content under an existing key.
+
+Canonical bytes are §30.6 P-8 UTF-8 JSON of FaIntent with key as its logical string, lexicographically sorted
+object keys, digest fields lowercase hex and no trailing newline. The service principal assigned to
+`fforest-fa-bridge` in §28 signs Ed25519 over ASCII `FMT-FAINTENT-1` + NUL + those bytes. The key ID is SHA-256
+of the raw public key, provisioned per tenant/world with signing material outside the agent account. The consumer
+verifies bytes, digest, key binding, scope and revocation before processing, otherwise 505. Signing authenticates
+preparation. The caller still needs the human review and §28 release at commit. CAS retains the exact canonical
+request, later FA arguments and JSON, OIDs, review and opaque plan. Live and outbox paths use the same compiler.
+The external JSON contains FA OIDs only after import, so a pending outbox does not fabricate them.
+
+**Call and recovery order** (FF-FA-00; args are structured, scoped to the pinned book and grant).
+1. Verify binary and exit-table digests before each call. Allocate a new private
+   `<world>/fa-work/<key-digest>/<call-seq>/` with a durable monotonic call sequence per key and exclusive
+   creation. Stage allowlisted relative inputs from CAS, invoke without a shell, then retain artifacts in CAS.
+2. Compile the money batch (§25.4 packing contract) with `fa subledger detail --input batch.json --out detail.bin
+   --book <b> --json`. Import it with `fa document add detail.bin --kind Workpaper --mime
+   application/vnd.franken.subledger-detail.v1 --grade AgentUpload --book <b> --json`. Import the independent
+   source with its registered kind and actual origin grade. `Imported.docs` retains Workpaper first, then the
+   independently sourced document and any further citations in digest order. Compare reply OIDs with expected
+   content. After import, only a separately authenticated human FA Reviewed attestation of the exact Workpaper,
+   independently checking the external evidence, permits `Reviewed`. The human uses
+   `fa document attest review <workpaper-oid> --against <source-oid> --book <b> --json` under their own FA
+   approve grant. Validate its reviewer, subject and sources and retain its attestation VID and signed digest.
+3. `fa post --intent intent.json --evidence <source-oid> --dry-run --plan-out plan.out --book <b> --json`
+   supplies the external evidence and the JSON fields `class`, `effective_date`, `idempotency_key` and
+   `external_subledger: D:<workpaper-oid>`. FA derives the legs. A reversal of a booked entry uses a separate
+   keyed native correction plan after OPEN-ACCT-6 admits the pin arguments and certified outcome.
+   The valid plan event and bytes bind the same book, request, evidence and planned effects.
+   Dry run consumes no key. Rehearse again on certified stale-plan conflict.
+4. Check §28 release against those exact bytes and use the same scoped FA principal/grant for plan and commit.
+   A witnessed compare-and-swap puts one owner into `Sent` before any commit can start. That owner alone
+   calls `fa commit --plan plan.out --book <b> --json`, materializing the exact CAS plan anew. Accept only the
+   pinned `plan_committed` event with matching book and plan digest, valid entry VID/digest/sequence and
+   certificate digest. Crash recovery converts an unacknowledged `Sent` to `Unknown` (506). Keep its exposure
+   reserved. A report balance still requires the corresponding retained FA report certificate.
+5. Reconcile by read-only lookup of (book, wire key), verifying the entry's intent/evidence binding, entry and
+   certificate. Match → `Committed`; unsupported, missing, unverified or conflicting observations leave the
+   slot held at 506. No redispatch, new generation or repin may bypass a pending send. OPEN-ACCT-4 closes only
+   when this lookup passes on the pinned FA build. A stub covers state behavior while the OPEN blocks Real release.
+
+| Observation | fforest exit / refusal | Result |
+|---|---|---|
+| validated expected success event | 0 | advance only the completed phase |
+| verified pin/reply contract mismatch before commit (including FA 2/8 or malformed dry run) | 8 / 505 | retain last durable phase |
+| pre-commit timeout, absent process or FA 4/5 | 5 / 504 | retain last durable phase |
+| typed FA 3 or 7, proven no publication | 3 or 7 / FFOREST-REF-507 | Refused |
+| typed FA 6, proven no publication | 6 / FFOREST-REF-507 | Replan; key unchanged for identical intent |
+| after Sent, missing/malformed reply, crash, or any result lacking validated success or proved non-publication | 9 / FFOREST-REF-506 | Unknown |
+
+Carry the observed `cause.fa_exit` and `cause.fa_ref` where available. Pin-validation or launch failure
+proved before any commit handoff can return to the previous state. The pin conformance table must enumerate any
+structured commit refusals that prove non-publication; until admitted an exit number is insufficient.
@@ -981 +1040,6 @@
-- **INV-ACCT-3.** A slot key commits at most once. An `Unknown` slot is reconciled by key before resubmission.
+- **INV-ACCT-3.** A wire key commits at most once. Only the witness that claimed `Sent` hands off. A slot with
+  any `Sent` or `Unknown` part blocks correction, re-pin and rollup as complete until reconciled. Retain the
+  generation manifest, expected part count and each receipt. Booked parts remain separately visible if a later
+  part fails; the slot-level complete flag requires every part. After OPEN-ACCT-6, in an open period reverse affected committed
+  parts using distinct keys linked to their entries and replace at g+1. For a closed period hold 508 until an
+  adopted correction policy and the pin admit an Adjusting entry in an allowed period. Preserve original receipts.
@@ -1023,0 +1088,11 @@
+
+- **BD-504 conformance** (`e2e/fa_slots.sh`). The logical key
+  `fforest1:acme:pool:sabine:harvest:2027-01:g0:p0` maps to
+  `fforest1:1Zk-HBHWSTmMWYJuWpdR6pVN96-seFP4AmGQNZGFo1s` (DERIVATION, `r3_p3c_numbers.py`).
+  Two imported OIDs survive restart. A changed signature byte returns 505. One of two concurrent
+  committers claims Sent. A lost dry-run result stays pre-Sent and returns 504. A lost acknowledgement
+  after publication returns 506, and the matching lookup attaches the original entry and cert once.
+  A timeout before first handoff returns to pre-Sent only with proved no launch. Unsupported, missing
+  or wrong-book lookup stays 506 with zero dispatches. Run these against the lookup stub and then at the
+  named pin. Stub success leaves OPEN-ACCT-4 and Real posting closed. The pin-only repeat-plan case in
+  §34.3 expects identical entry references and is separate from the production recovery path.
@@ -1056,2 +1131,3 @@
-| OPEN-ACCT-4 | find a committed intent by `idempotency_key` (FA pin: P5A §34.2) | bridge maint. | M4 | no release |
-| OPEN-ACCT-5 | carbon-credit accounting model (inventory or intangible) | owner + auditor | M4 | no default (508) |
+| OPEN-ACCT-4 | supported read-only key → entry and certificate lookup on the admitted FA pin | bridge maint. | M4 | 506 held for uncertain outcomes; no Real release |
+| OPEN-ACCT-5 | carbon-credit accounting model (inventory or intangible) | owner + auditor | M4 | 508; hold until adopted |
+| OPEN-ACCT-6 | keyed reversal and closed-period adjusting path on the admitted FA pin | bridge maint. + controller | M4 | retain original booked parts; 508 if a correction is requested |
```

### 2. Route by evidenced legal entity and eliminate internal profit by lot

An ownership percentage is insufficient to decide consolidation and legal entities still own their tax positions after management elimination. A tax depletion rate is also an unsafe substitute for financial inventory cost. Exact lot lineage and a declared consolidated perimeter preserve both, handle inventory remaining at the next close, and distinguish full removal from non-controlling-interest attribution. Initial coverage is controlled entities in an adopted perimeter with traced native-currency lots. Mixed currencies, equity method and missing lineage hold under 511 until their own policy and evidence exist. A REIT or TRS label selects a modeled route only after matching legal ownership, contract and principal. [26 U.S.C. §857](https://uscode.house.gov/us/usc/119-118/t26/s857/)

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -908,5 +908,9 @@
-- **ADR-ACCT-09 — Entities and intercompany at evidenced prices.** The entity graph (REIT, TRS, OP, fund LP, SMA) is a
-  typed input. After-tax scoring without it is refused (510). REIT → TRS stumpage needs a market index, comparable
-  evidence and an authority act (X5 on G-COI-RPT). Until FA can, the pack computes the elimination for REIT stumpage
-  in TRS inventory (`consolidation.rs:206`), and a missing one is refused (511). *Why:* REIT → TRS prices move
-  income between taxed and untaxed entities. *Rejected:* after-tax scoring from M0 (IW-15; BET-ACCT-1).
+- **ADR-ACCT-09 — Entities route their own activity; a separate workpaper eliminates internal profit.**
+  After-tax scoring requires an evidenced dated graph (510). A standing timber sale routes to its legal seller
+  (the REIT in the reference fixture). In that fixture the TRS takes title, performs harvesting or processing
+  and records its own delivered-log and manufacturing activity. A related-party transfer needs a contemporaneous
+  market index, comparable terms and a scope-matched authority act, else G-COI-RPT / 319. *Why:* transfer terms
+  can shift taxable income among entities and distort consolidated margin. Legal-entity records preserve those
+  transactions while a traced workpaper removes gains still embedded in group inventory.
+  *Rejected:* routing by product name alone (it can invent the taxpayer); percentage-only elimination (it leaves
+  internal profit in a controlled subsidiary's inventory); after-tax scoring before rule admission (it hides unknowns).
@@ -961 +965,15 @@
-pub struct EntityGraph { entities: Vec<Entity /* Reit | Trs | Op | FundLp | Sma */>, edges: Vec<Ownership> }
+pub enum EntityKind { Reit, Trs, Op, FundLp, Sma }
+pub struct Entity { id: EntityId, kind: EntityKind, tax_filer: Option<FilerId>, functional_currency: FaUnitRef,
+    classification_evidence: ClaimRef }
+pub struct Ownership { owner: EntityId, owned: EntityId, votes: Ratio, economics: Ratio,
+    valid: TimeInterval, evidence: ClaimRef }
+pub struct EntityGraph { as_of: ForestTime, entities: Vec<Entity>, edges: Vec<Ownership>,
+    perimeter: PolicyRef, reporting_parent: EntityId }
+pub struct IntercompanyTransfer { id: TransferId, seller: EntityId, buyer: EntityId, at: ForestTime,
+    quantity: ExactQty, transfer_value: Money, seller_financial_cost: Money, market_index: ClaimRef,
+    comparable: ClaimRef, authority: HumanActId }
+pub struct LotLineage { transfer: TransferId, lot: LotId, source_qty_remaining: ExactQty }
+pub struct EliminationEntry { period: PeriodId, transfer: TransferId, opening_embedded: Money,
+    ending_embedded: Money, inventory_adjustment: Money, period_income_adjustment: Money,
+    nci_income_adjustment: Money, financial_basis: PolicyRef, lineage: Vec<LotLineage> }
+// EntityId, FilerId and TransferId are opaque Digest32-backed identifiers in the pack DTO.
@@ -975,0 +994,24 @@
+
+**Route and consolidate** (DESIGN scope: REIT to its controlled TRS, native common currency).
+Resolve all entity IDs, validate acyclic active edges, non-overlapping edge vintages, shares in [0,1] and incoming
+economic shares at most 1, and verify the dated perimeter/control policy before using any balances. Refuse
+510 when the graph or supported taxpayer/route is missing or inconsistent. Entity labels cannot establish control
+or statutory status. Require matched gross seller and buyer entries and comparable evidence on the same deal,
+product, timing and terms. No tax amount is inferred from a management elimination. Test §857(a)(1) on supplied
+statutory components and §857(b)(6)(A) on separately classified positive net prohibited income. A route that
+depends on unverified safe harbor, §857(b)(7), §856 asset/income tests or character needs 509 outside Sim.
+
+At transfer, freeze financial group cost and transfer value in one currency and common original quantity basis.
+Carry those source quantities through each split or conversion, with output allocation fixed by the adopted cost
+policy. Consume explicit traced lots, or FIFO by (transfer instant, transfer ID, lot ID) only for otherwise
+fungible lots whose source membership and quantities are independently evidenced. Sale, shrink and consumption
+relieve quantities once. Missing, negative, overdrawn, unmatched, ambiguous multi-hop or unsupported intercompany
+loss treatment holds 511. For each transfer i, margin per source unit = (transfer value − group carrying cost) /
+original quantity. E_t = Σ remaining source q_i × margin_i. Eliminate gross reciprocal transfer effects
+and coupled receivables/payables by matched ID, then reduce ending consolidated inventory by E_t and current
+income by E_t − E_(t−1), carrying the opening worksheet and closing stock adjustment exactly once. Full
+elimination applies for a controlled TRS at any supported ownership percentage. For downstream REIT → TRS
+profit originating in the parent, attribute this adjustment to the parent, with zero NCI adjustment; an
+upstream or equity-method case is outside this admission (511). Keep exact rationals until monetary rendering.
+The output is a management workpaper, marked not booked; elimination may only enter an authorized separately
+designated consolidation book through `Elim` parts if admitted by the pin. Statutory entity books stay intact.
@@ -1000 +1042,2 @@
-| FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | `fforest acct eliminate --period <p>` |
+| FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | `fforest acct eliminate --period <p>` / verify lineage, matching and perimeter |
+| P4 319 | G-COI-RPT related-party evidence or authority missing | 7 | null / supply comparable terms and a scoped authority act |
@@ -1043,0 +1087,10 @@
+- **KA-ACCT-5 (BD-512, `e2e/acct_eliminate.sh`).** DESIGN fixture: REIT sells 10,000 t to a controlled
+  80%-owned TRS at $25/t, against $10/t financial carrying cost. First close with 3,000 t left reduces inventory
+  and income by $45,000. Next close with 1,000 t left and no new transfer reduces inventory by $15,000 and raises
+  current income by $30,000. NCI adjustment is zero. DERIVATION: `r3_p3c_numbers.py`. Remove graph → 510, remove
+  comparable or authority → 319, remove required matching lot or elimination → 511. Standing sale and delivered
+  sale appear on the fixture's REIT and TRS respectively. An unverified REIT qualification request returns 509.
+  §857 fixture inputs are $100,000 adjusted REIT taxable income, $10,000 after-tax foreclosure component and
+  $5,000 excess noncash income: $94,000 dividends-paid threshold. Separately classified $12,000 positive net
+  prohibited-transaction income yields $12,000 tax (DERIVATION, same script).
+
```

### 3. Correct the executable tax scope and separate arithmetic from character

The plan applies the retained-interest timing rule to outright sales, limits §631(a) to owners, and uses an underspecified QTP test. A tax engine needs dated taxpayer elections, an independently evidenced transfer date and a basis allocation that cannot be taken twice. The statutory monthly §194 computation should preserve the exact basis. The existing conserving cents use rounded year-end balances to change later deductions. Cumulative rounding provides a conserving reporting projection without modifying the tax kernel. §1231 remains OPEN under the plan's adoption bar. A sale-equivalent arithmetic receipt can be emitted independently of the unsupported rate or character, which refuses 509 outside Sim. I chose to hold irregular tax periods and specialist allocation rules under OPEN-ACCT-1.
[26 U.S.C. §611](https://uscode.house.gov/us/usc/t26/s611/) · [26 CFR §1.611-3](https://www.ecfr.gov/current/title-26/section-1.611-3) · [26 U.S.C. §631](https://uscode.house.gov/us/usc/119-118/t26/s631/) · [26 U.S.C. §194](https://uscode.house.gov/us/usc/119-118/t26/s194/) · [26 U.S.C. §857](https://uscode.house.gov/us/usc/119-118/t26/s857/)

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -833,29 +833,43 @@
-**Tax rules verified** (Cornell LII, fetched 2026-11-27; URLs in `registries/tax_rules.toml`).
-
-- **§611 and Reg. 1.611-3.** Per account and year, the depletion
-  unit = (adjusted basis of timber on hand at the beginning of the year + cost of units acquired during it + proper
-  additions to capital) ÷ (units on hand at the beginning + units acquired ± the correction of the estimate), and the
-  deduction = units cut × unit (¶(b)(2)). Growth or changed utilization revises the unit estimate "but not the basis
-  for depletion" (¶(e)), and depletion stops when credits equal basis plus later capital additions (¶(c)(2)). Accounts
-  are kept by block (¶(c)(1), ¶(d)(1)). A reasonable portion of cost goes to immature timber, "recoverable through
-  depletion allowances" once merchantable (¶(d)(3)); how that transfer enters the unit is [U].
-- **§631.** (a) lets an owner elect to treat cutting as a sale, for
-  timber held "more than 1 year". Gain = FMV "as of the first day of the taxable year" − adjusted depletion basis,
-  and that FMV is "thereafter ... the cost of such cut timber". (b)
-  covers disposal with a retained economic interest, or an outright sale, of timber held more than 1 year. Gain =
-  amount realized − adjusted depletion basis. Disposal is dated at cutting unless the owner elects the payment date.
-- **§194.** Up to $10,000 of reforestation expenditure per
-  qualified timber property per taxable year may be expensed ((b)(1)(B): $5,000 on a married separate return; "in the
-  case of a trust, zero"); a controlled group (> 50%) is one taxpayer for the cap ((b)(2)). Under (a), which does not
-  exclude trusts, amortizable basis is deducted over 84 months from "the first day of the first month of the second
-  half of the taxable year in which the amortizable basis is acquired", one schedule per vintage (KA-ACCT-1). A QTP
-  lies in the United States and will
-  "contain trees in significant commercial quantities".
-- **§857.** A REIT distributes "90 percent of the real estate
-  investment trust taxable income" ((a)(1)(A)(i)). Net income from prohibited transactions is taxed at "100 percent"
-  ((b)(6)(A)).
-
-**Unverified [U]** (R4 §7; OPEN-ACCT-1): §1231 character; §857(b)(6)'s timber safe harbor and (b)(7); the TRS 20%
-asset limit; the 75% and 95% income tests; HERA's §631(a) treatment; §1374; §165 casualty (Rev. Rul. 99-56); §1033;
-Form T; state severance, yield and current-use programs; Canadian stumpage and Crown dues; ASC 805-50, 360, 606,
-610-30 and 842; IAS 41; FASB's environmental-credits project.
+**Verified federal arithmetic** (pin the cited official text and effective edition in `registries/tax_rules.toml`).
+- **§611 / 26 CFR 1.611-3(b), (c), (d), (e).** Per account and tax year, unit = (adjusted
+  merchantable opening basis + acquired basis + proper capital additions) / (opening units + acquired units +
+  signed estimate correction). Timber depletion occurs at cut. Accurately measure when available and carry
+  the unsold products' share in closing inventory under (b)(1). Apply the unit to eligible cut under (b)(2),
+  with remaining basis as its ceiling. Keep cutting-contract timber in separate accounts outside owned blocks
+  under (d)(1). A §631(a) cut consumes adjusted standing basis once under (b)(3), with first-day FMV as cut
+  timber cost. Keep immature basis separate and conserve
+  it at recruitment. The policy that introduces it into the unit remains [U]. Growth and utilization correct
+  units in the current estimate and leave past booked results and basis unchanged.
+- **§631(a), cutting.** A taxpayer's election on its return applies across eligible timber and persists,
+  subject to documented legally effective revocation. Ownership or the contract right to cut must have been
+  held more than one year for timber cut for sale or business use. Sale-equivalent gain or loss = FMV of the
+  cut quantity on the first day of the cutting tax year − adjusted depletion basis of that quantity. The
+  same FMV is the cost of cut timber. Report subsequent log-sale proceeds less that cost and separately
+  evidenced allocable costs. No double deduction or automatic capital-gain label.
+- **§631(b), disposal.** For a qualifying owner holding the timber interest more than one year before
+  disposal, sale-equivalent gain or loss = amount realized − adjusted depletion basis. For retained economic
+  interest use cutting date, or pre-cut payment date with a documented election. For outright sales use
+  separately evidenced disposition date under the applicable sale rule, with unresolved timing or installment
+  treatment [U]; never borrow the retained-interest deemed date. Test holding at the applicable event date.
+- **§194(a), (b), (c).** Require separate evidenced expense and amortization elections. A QTP is US property
+  with significant commercial timber intended, held for planting/cultivation/care and cutting for sale or
+  commercial use. Accept qualifying direct planting/seeding costs. Exclude governmental cost-share amounts
+  unless included in gross income. Per QTP and year the elected expense is limited to $10,000 ($5,000 married
+  separate, $0 for the trust filer). Apply the statutory controlled-group allocation and limits at pass-through
+  entity and owner levels where relevant. Use only supported allocated inputs; beneficiary, partnership,
+  S-corporation and controlled-group allocations without an admitted rule remain [U]. Amortize eligible
+  unexpensed basis under the separate election over 84 months, starting on the statutory mid-year date.
+  Fiduciary and beneficiary expenditures must be allocated before using the trust case. Do not take the same
+  cost again as another deduction. Short and irregular years hold under OPEN-ACCT-1.
+- **§857(a)(1) and (b)(6)(A).** Given separately verified components, compare the eligible dividends-paid
+  deduction (excluding capital-gain dividends) with 90% of REIT taxable income before the dividends-paid
+  deduction and excluding net capital gain, plus 90% of net foreclosure income after its tax, less statutory
+  excess noncash income. Multiply separately classified positive net prohibited-transaction income by 100%.
+  These computations alone decide neither classification nor qualification.
+
+**Unverified [U]** (OPEN-ACCT-1): §1231 character/netting/lookback; §857(b)(6) safe-harbor classification
+and (b)(7); effective-dated §856 TRS asset and income tests; HERA §631(a) interactions; §1374; §165 casualty
+(Rev. Rul. 99-56); §1033; Form T; state severance, yield and current-use programs; Canadian stumpage and Crown
+dues; ASC 805-50, 360, 606, 610-30, 842; IAS 41; FASB environmental credits. Record exact consulted text and
+filer/date scope. A dependency on any unverified result is 509 in Shadow, Real or disclosure, including any
+computed after-tax score. Use pre-tax when tax would change an unverified result.
@@ -947,5 +961,12 @@
-    opening_units: ExactQty, acquired_units: ExactQty, estimate_correction: ExactQty /* ± ¶(e) */,
-    recruited: Option<(Money, ExactQty)> /* immature → merchantable, ¶(d)(3); entry rule is a policy [U] */ }
-pub fn depletion_unit(y: &DepletionYear) -> Result<RatePerUnit, Refusal>;   // 1.611-3(b)(2); exact, unrounded
-pub struct ReforestationSchedule { qtp: QtpId, tax_year: u16, filer: FilerKind, expensed: Money /* (b)(1)(B) */,
-    amortized: Vec<(u16, Money)> /* per tax year: remaining × months in year ÷ months left (KA-ACCT-1) */ }
+    opening_units: ExactQty, acquired_units: ExactQty, estimate_correction: ExactQty,
+    recruited: Option<(Money, ExactQty)> }
+pub struct CutTaxEvent { filer: FilerId, account: AccountId, held_from: CivilDate, cut: CivilDate,
+    quantity: ExactQty, purpose: CutPurpose, right: TimberRight, election: Option<PolicyRef>,
+    first_day_fmv: ClaimRef }
+pub enum SaleTaxEvent { RetainedInterest { cut: CivilDate, prepaid: Option<CivilDate>,
+    elect_payment: Option<PolicyRef> }, Outright { disposal: ClaimRef } }
+pub enum CutPurpose { Sale, BusinessUse }
+pub enum TimberRight { Owner, ContractRightToCut }
+pub struct ReforestationSchedule { qtp: QtpId, vintage_start: CivilDate, filer: FilerId,
+    expense_election: Option<PolicyRef>, amortization_election: Option<PolicyRef>, expensed: Money,
+    amortized: Vec<(CivilDate, (i128, u128))> } // amount as exact currency minor units by tax year
@@ -962,0 +984,11 @@
+
+**Tax kernels.** Refuse FFOREST-REF-513 for incompatible quantity basis, negative eligible spend, a positive
+cut on a nonpositive corrected stock, cut exceeding remaining stock, or an ineligible §631 event. Zero stock
+and no cut emits no rate or deduction. Apply each cut once by source ID against a block/year basis witness.
+Unverified recruitment or allocations require 509; requested elective computation without a recorded policy
+requires 508. An explicit declined election leaves the appropriate cost capitalized where applicable. Freeze
+inputs with the tax election, basis, exact acquisition/cut/disposal dates, fiscal-year start and effective
+edition. For admitted twelve-month filers start amortization at month seven of the acquisition year.
+For each of 84 months divide exact remaining basis by months remaining and subtract that amount; aggregate by
+tax year without rounding. For a conserving cents workpaper use differences of half-even rounded cumulative
+amortization. Never feed display rounding back into the tax rate. Any separate return-rounding rule is [U].
@@ -1001,0 +1034 @@
+| FFOREST-REF-513 | ForestryTaxInputIneligible | 3 | null / supply eligible event, dated evidence and matching quantity basis |
@@ -1022 +1055 @@
-| GATE-ACCT-01 | KA-ACCT-1…3 to the cent; §631(a) without an adopted election refused (508) | oracle (E042) | M4 |
+| GATE-ACCT-01 | KA-ACCT-1…4 match the exact and display oracles; 508, 509 and 513 negatives | independent oracle (E042) | M4 |
@@ -1028,9 +1061,14 @@
-- **GATE-ACCT-01 known answers** (`planning/repro/acct01_known_answers.py`; exact rationals, half-even to the cent,
-  per tax year). **KA-ACCT-1, §194.** An individual spends $25,000 on one QTP in calendar 2027: $10,000 is expensed
-  and $15,000 amortized from July 2027, giving 1,071.43; 2,142.86; 2,142.86; 2,142.86; 2,142.85; 2,142.86; 2,142.85;
-  1,071.43 = 15,000.00 (rounding 2,142.857 alone each year gives 15,000.02). Year 1 is 1,428.57 married filing
-  separately ($5,000 expensed) and 1,785.71 for a trust (none). **KA-ACCT-2, §611.** Basis $600,000 on 40,000 t, a
-  +2,000 t ¶(e) correction, 8,000 t cut: unit 100/7 $/t, kept exact; depletion $114,285.71, leaving $485,714.29 on
-  34,000 t; no earlier year changes. **KA-ACCT-3, §631(a).** Elected, FMV $28/t on 1 January: gain 224,000 −
-  114,285.71 = $109,714.29, and $224,000 becomes the cost, so logs sold for $240,000 give $16,000 of ordinary income
-  before haul and processing.
+- **GATE-ACCT-01 known answers** (DERIVATION, `r3_p3c_numbers.py`; port to
+  `planning/repro/acct01_known_answers.py`). **KA-ACCT-1, §194.** $25,000 eligible calendar 2027 QTP spend,
+  both elections, $10,000 expense and $15,000 amortized beginning July. Exact allocation is $15,000 × months/84.
+  Cumulative cents projection: 1,071.43, 2,142.86, 2,142.85, 2,142.86, 2,142.86, 2,142.85, 2,142.86, 1,071.43.
+  Sum $15,000. Year one MFS $1,428.57 with $5,000 expensed, and fiduciary trust $1,785.71 for $25,000 already
+  allocated to the trustee and zero expensed. $5,000 reimbursed outside gross income leaves $20,000 eligible.
+  **KA-ACCT-2, §611.** $600,000 basis, 40,000 t plus 2,000 t corrected stock, 8,000 t cut: exact 100/7 $/t,
+  $114,285.71 allocated, remaining $485,714.29 and 34,000 t. No prior-year change, no second use of that basis.
+  **KA-ACCT-3, §631(a).** Eligible and elected, tax-year start FMV $28/t: $109,714.29 sale-equivalent gain,
+  $224,000 cut timber cost, $16,000 post-cut trading spread on $240,000 receipts before other costs.
+  Missing adopted election (508), exactly one year of holding (513), and Shadow §1231 request (509) are separate.
+  **KA-ACCT-4, §631(b).** $50,000 amount realized, $20,000 adjusted depletion basis: $30,000 gain. Acquired
+  2026-12-31, paid 2027-12-30, cut 2028-01-02: cutting qualifies on holding and elected prepayment does not (513).
+  An outright sale separately evidenced on 2028-01-02 keeps that date regardless of a later harvest.
```

### 4. Pack balanced workpapers and fence certificates from local outputs

The earlier sorted-row splitter can separate a debit from its matching credit. Byte, row and gross-summary-leg caps constrain every independently committable part. FA's native external detail also derives its own legs and expects a reviewed Workpaper, so the plain invoice example is insufficient. Keep indivisible source groups and check actual returned native length. Model closed-period correction and currency translation as qualified pin cases with fail-closed defaults until they have positive evidence. That lets dry-run and packing be built before the exact native reply contract is admitted.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -873,6 +873,7 @@
-- **ADR-ACCT-02 — Monthly summaries with an evidence triple** (R4 §4). Each slot posts one external-subledger summary
-  backed by three members. A slot missing any member is held `Prepared` (502). *Why:* FS-1's 16,484 loads a year would
-  be noise in a book. The members are: a Workpaper inside both FA detail caps (§25.1), split by party, product or
-  region leaf and then into parts by deterministic packing of rows sorted by (party, product, unit, source digest); a
-  non-self-sourced document (buyer scale summary, appraisal, recorded deed, registry statement, Crown invoice); an
-  independent human review, in FA (a delegated reviewer is OPEN-ACCT-3). *Rejected:* per-load posting (503).
+- **ADR-ACCT-02 — Monthly summaries with an evidence triple.** Each part needs a Workpaper, an independent
+  source document, and a human FA Reviewed attestation of that Workpaper (OPEN-ACCT-3). Missing evidence refuses
+  502 without a post. *Why:* monthly parts keep load-level evidence replayable without filling the general
+  ledger with tickets. An independent counterparty source and human review expose systematic errors that a
+  perfectly balanced generated summary would miss.
+  *Rejected:* per-load posting (503; it confuses reconciliation detail with financial books) and self-review
+  (it cannot independently verify the evidence).
@@ -888,3 +889,7 @@
-- **ADR-ACCT-04 — Money only, until FA has units.** Quantities stay in the volume ledger and Workpapers, interim legs
-  carry money only, and nothing is back-posted. The units, dimension-kind, unrealized-profit and SoD asks are §34's.
-  *Why:* units.toml has no forestry unit. *Rejected:* quantities in memo text, which FA cannot check.
+- **ADR-ACCT-04 — Money only, until FA has units.** Quantities stay in the volume ledger and Workpapers;
+  transitional legs carry money only, with no historical back-posting. The unit and SoD asks live in §34.
+  *Why:* FF-FA-00 has no unit for timber quantities. Financial legs can therefore settle in FA while the
+  linked volume ledger conserves timber independently. Future quantity support begins from a reconciled opening
+  point, preserving historic money certificates.
+  *Rejected:* quantities in memo text (FA cannot conserve them); forking FA for units (duplicates the book);
+  waiting for UA-FA-1 (would block tested native-currency accounting).
@@ -963,0 +969,12 @@
+**Packing contract.** Each indivisible transaction group contains signed source lineage and balanced debit/credit
+rows by native money unit. The local Workpaper links quantity, basis and independent source and produces the FA
+detail batch `{feed,batch_key,effective_date,rows}`. Its each row has source_digest (unique SHA-256 of source
+group digest and canonical row ordinal), account, side, amount as decimal and currency, entity and optional
+party. Group by one configured leaf partition and sort by (party, product, unit, source group digest).
+Greedily append whole groups in that order. Validate the actual pinned `subledger detail` result for each
+candidate part: ≤128 detail rows, ≤32 distinct gross (account, side, unit, entity, party) legs and ≤8,192 native
+bytes. Seal the longest fitting prefix and start a new part at the first overflow. If a single group does not
+fit, hold with 503 and its limits. Each part balances independently, and native gross fold equals the intended
+fold without netting offsetting sides. No approximation by JSON size. A pin without the native compiler holds
+the signed intent and local Workpaper without declaring it committable.
+
@@ -1021 +1038 @@
-| GATE-FA-03 | 0 double posts, lost slots or over-cap parts over ≥ 200 planted faults and splits | 0/200 < 1.5% | M4 |
+| GATE-FA-03 | 0 duplicate entries, lost slots or over-cap accepted parts on the registered fault matrix at the admitted pin | counts by fault and phase; bounds only for independent seeded draws | M4 |
@@ -1044,2 +1061,9 @@
-- **§25 content cases in GATE-FA-01** (P5A §34.3 owns it): KA-ACCT-1 posted through FA; purchase-price conservation
-  under allocation; matched REIT → TRS pairs, with missing eliminations flagged (511); CAD translation.
+- **§25 content cases in GATE-FA-01** (owned by §34.3): KA-ACCT-1 posted at native cents; purchase price
+  conserved across §20 allocation; KA-ACCT-5 retained as the management elimination with missing case 511.
+  `e2e/fa_slots.sh` checks capped rows, legs and bytes independently, an indivisible overflow (503), one missing
+  triple member (502), pre/post-handoff crash distinction, and a split with one committed part then another part
+  uncertain. Check that a local balance request gives 501 and that a certified FA balance carries its report
+  certificate. Register the campaign faults, phases, seeds and denominators, including ≥200 independent draws
+  if claiming a 95% upper bound below 1.5% (DERIVATION, `r3_p3c_numbers.py`).
+  CAD translation is a separate §8 money-basis case: no FX legs inside native external detail. If an explicit
+  dated FX basis and translation policy are missing, report native CAD and hold the translated claim (508).
```

### 5. Specify executable hazard inputs and joint tail accounting

The fitted generator simultaneously has to use a raw block index per confirmation world and avoid raw block lineage. Fit on blocks and draw new events from explicit fitted group parameters. Freeze provenance partitions before fitting. The current copula, size splice, footprint placement, damage response and fitness band need operands or fail-closed OPENs. A smaller declared M2 family can run safely before that admission. The test of the held-out statistic must account for simulation uncertainty or use deterministic integration. At q_min the P2 contract admits equality. CVaR needs fractional mass at a tied quantile and a denominator for breach.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -93,9 +93,11 @@
-**Confirmation generator** (`ClusteredHazardGenerator`). Parts: occurrence per hazard × region, with
-multi-year persistence; a body-fitted size law spliced at a registered threshold to a tail family under UU beyond the
-record maximum (a generalized Pareto with shape ξ in the UuTerm is one member, not the only one); footprints placed by
-matched class: region, cover, Landbase terrain class and, for windthrow, §13 edge bearings (`Adjacency.bearing_ddeg`)
-facing the storm track, new harvest edges included; a block-fitted copula for cross-hazard, cross-region and lagged
-dependence (hurricane at t → stain and beetle at t+1 and t+2; drought → beetle); an optional `TrendFamily{k}`, and
-held-out lineage that only scores fidelity (ADJ X1 #5). Marginals are `ModelledCalibrated` only where
-GATE-RISK-BACKBONE-01 passes. Dependence fitted on 14–21 blocks carries a `FlipMargin`, and beyond-record mass is
-`Assumed`.
+**Confirmation generator** (DESIGN). Partition intact event lineages, region and years into disjoint fit and
+holdout populations before generating any discovery release. Persist their digests and test for membership by
+source lineage as well as digest. The common block index belongs to historical fit/discovery, not confirmation.
+Register the complete per-hazard × region occurrence model, body/tail split, pair/lag dependence model, placements,
+damage tables and fit metadata in a generator card. OPEN-RISK-7 holds fitted confirmation until the algorithms,
+parameters, class-distance rule and standalone goldens are pinned. While open use a declared synthetic dependence
+family (fail-closed §21.9 backbone fallback), with independent keyed innovations and no historical event fragments.
+Cards must support declared TrendFamily and new forest edges, carry beyond-record mass as Assumed with UU, and
+separate occurrence and footprint fitting from effects on the current stand. IndependentDraws permutes target
+marginals across independently keyed draw slots, preserving every marginal multiset while destroying alignment.
+No held-out result can feed fit or selecting the confirmation family after release.
@@ -145,0 +148,11 @@
+
+**Tail and coverage calculation.** For each joint draw sum same-basis loss over the portfolio, normalizing
+positive scenario weights to one. For CVaR at α take the weighted mean of the largest (1−α) mass, splitting
+the boundary atom as needed. Breach is the sum of weights for losses strictly greater than the registered
+same-basis threshold. A fixture with 20 equal draws, worst losses 20 and 10 and all others zero, gives 15 at
+α=0.90 (DERIVATION, `r3_p3c_numbers.py`). Use one loss view at a time. In the simple insurance scenario apply
+exclusions first, then floor eligible loss less deductible at zero, multiply by coinsurance, and cap payment
+at the remaining limit. That order is a declared contract fixture; unmodeled contract order yields Indeterminate.
+A2 updates require registered extent, season, q ≥ §7.6's q_min and an unexpired §7.6 DecayLaw. Partial coverage
+splits support before updating. Missing or unknown effort is A0/A1 as §7.6 requires; an attempted inadmissible
+update refuses 122. A mapped hazard product predating a disturbance on the same unit is stale (403).
@@ -155,0 +169,7 @@
+pub struct SourcePin { id: SourceId, edition: String, content: Digest32 }
+pub struct LineageKey(Digest32); // hash of source pin + canonical source event/year/region
+pub struct EventId(Digest32); // hash of world draw + hazard component + occurrence
+pub struct FootprintRef(Digest32); // CAS reference to §9 support
+pub struct DamageClaim { salvageable: ExactQty, unrecoverable: ExactQty, consumed: ExactQty }
+pub struct PlacementMatch { region: AnalysisRegionId, cover: CoverClassId, terrain: TerrainClassId,
+    edge_bearing_ddeg: Option<u16> }
@@ -187,2 +207,2 @@
-- **INV-RISK-2.** Each joint draw uses one block index on the common window. No world presents events from different
-  historical years as co-occurring.
+- **INV-RISK-2.** A historical draw uses one block index for the whole joint region set. Confirmation uses one
+  generator-family draw ID with coupled innovations, without any source block or held-out event identity.
@@ -190 +210 @@
-- **INV-RISK-4.** A survey negative changes belief only inside its extent and season, and only above q_min.
+- **INV-RISK-4.** Apply P2 §7.6 G-ABS, including equality at q_min and its registered decay boundary.
@@ -231,3 +251,6 @@
-- **GATE-RISK-BACKBONE-01.** Its k checks (region × hazard means; lag-1 and lag-2 cross-hazard covariances) are
-  registered at level 1 − 0.05/k each, so a generator at spec passes all with P ≥ 0.95 under any dependence; at k =
-  6 a value 4.3 block SEs off fails with P ≥ 0.95 (normal approximation). Tails are lower bounds.
+- **GATE-RISK-BACKBONE-01.** Register metric vector, holdout support and independent resampling unit in the
+  generator card. For each mean or lagged covariance use only complete, same-support year pairs, then form
+  simulated-minus-held-out differences. Register repeated-draw count, block-bootstrap algorithm and CI
+  coverage design under OPEN-RISK-7 before use. A gate result must include both effect size and sampling error and
+  apply familywise α=0.05 across the registered k metrics. With an unregistered fit or interval design record
+  Pending and publish only Assumed synthetic scenarios.
@@ -245,2 +268,3 @@
-- **BET-RISK-2** (IW-08; M3). Correlation changes decisions. *Falsifier:* `IndependentDraws` gives the same ranking,
-  and a CVaR₀.₉₀ within a pre-registered tolerance, on FS-1 and FS-3. If it does, the copula is dropped.
+- **BET-RISK-2** (IW-08; M3). Correlation changes decisions. *Falsifier:* preregister a same-basis CVaR
+  materiality tolerance and tie rule per fixture, then compare IndependentDraws with base on matched ranks.
+  OPEN-RISK-8 holds any bet disposition when tolerance or joint losses are missing.
@@ -257,0 +282,2 @@
+| OPEN-RISK-7 | fit/body/splice/copula, damage response, contrast equations/benchmark inputs, placement and held-out CI goldens | hazard maint. | M2 for backbone/damage; M3 contrast | declared Assumed generator, no fitted release; no treatment modifier unless registered literature or elicitation |
+| OPEN-RISK-8 | materiality basis for the BET-RISK-2 CVaR comparison | owner | M3 | Pending; keep joint dependence models |
```

### 6. Freeze carbon edition admission and separate rights feasibility from valuation

The SHA and locator are already in the audit, so the plan can contain the exact pin. An edition pinned for reading is a different status from executable. M3 construction and gate evidence should remain pending until the needed formula coefficients and independent expected results are in the plan. P3B needs rights compatibility before the carbon crate unlocks, so put the data-only types below both dependents and leave project rendering in the carbon crate. Support-overlap produces the conflict; a valid recorded instrument can modify feasibility, and unresolved terms preserve Unknown instead of adding option value. Keep reversal-responsibility decisions distinct from observed quantity declines.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -345,0 +346,10 @@
+**Executable admission.** CAR v5.1 locator is
+`https://climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf`.
+SHA-256 `a852c03d7a4bfd79e54a34f68bf4a2c0d86f56a128f065e4af6ea1aa908be9db` (AUD02-C098 S7, FACT).
+Pin identity separately from executable status. OPEN-CARB-1 closes when plan-owned rule rows contain the
+edition's equations, term units/signs, eligibility, category validation, rounding and boundary cases for permanence,
+buffer, products, leakage and reversal. An independent reviewer supplies numerical cases with complete inputs
+and outputs, including a negative-net period and any buffer/reversal boundary. Require hash match and all such
+cases before enabling the renderer. Before closure, `show` returns identity and `render` refuses 125; the
+gate stays Pending even if v5.0 fixtures pass. A later edition needs a distinct row and digest.
+
@@ -378,0 +389,11 @@
+
+**Bundle check** (DESIGN, M2 DTO in `fforest-core::data_contract`, consumed by §20 and M3 carbon). A
+`RightsBundle { parcel: ParcelId, rights: Vec<RightInstance>, as_of: ForestTime }` has instances
+`{ kind: RightKind, support: GeomRef, valid: TimeInterval, terms: Option<DocRef> }`. Normalize pairs by stable
+kind/instance ID, intersect space and time as of the request, then apply authenticated instrument terms scoped
+to that intersection and binding obligations; generic defaults apply only where they cover the pair.
+Missing pair/support or conflicting instruments yield Unknown (125 for unregistered edition; 124 for infeasible
+or unresolved requested bundle). Constrain returns the typed predicate to §20, and only feasible bundles
+participate in max NPV. A dated nonbinding LOI can label an opportunity Optional while its terms remain an
+Assertion. A synthetic binding easement that disallows harvest on part of a parcel removes that part from
+feasible timber support; unsigned pipeline contributes zero to recurring cash.
@@ -403 +424,2 @@
-pub enum ReversalClass { Avoidable, Unavoidable, Pending { candidate: ClaimRef } }  // reality: registry act
+pub enum ReversalClass { Sealed(SealedReversalCause), Registry { class: RegistryReversalCause, act: DocRef },
+    Pending { candidate: ClaimRef } } // closed causes Avoidable | Unavoidable in each typed lane
@@ -405,7 +427,7 @@
-pub enum RightKind { Timber, Carbon, Easement, Hbu, Recreation, Hunting, Mineral, Water, Mitigation, Solar, Wind,
-    TowerUtility }
-pub enum IncomeClass { Recurring, Optional, FiniteMonetization }
-pub struct IncomeStream { right: RightKind, class: IncomeClass, terms: ClaimRef /* Contract */,
-    inputs: Vec<ClaimRef> /* World */, instrument: Option<DocRef> /* None => Assertion */ }
-pub struct CompatibilityRow { a: RightKind, b: RightKind, rule: Compat /* Coexist | Exclude | Constrain(c) */,
-    source: CompatSource /* Default | Instrument(DocRef) */ }
+// Shared lower-layer DTOs below are owned by core; carbon reuses them by reference.
+// RightKind = Timber | Carbon | Easement | Hbu | Recreation | Hunting | Mineral | Water |
+// Mitigation | Solar | Wind | TowerUtility; IncomeClass = Recurring | Optional | FiniteMonetization.
+pub struct IncomeStream { right: RightKind, class: IncomeClass, terms: ClaimRef,
+    inputs: Vec<ClaimRef>, instrument: Option<DocRef> } // bind terms only with an operative instrument
+// CompatibilityRow { a: RightKind, b: RightKind, rule: Compat, source: CompatSource }, in core.
+// Compat = Coexist | Exclude | Constrain(RequirementId); CompatSource = Default | Instrument(DocRef).
```

### 7. Size carbon studies from paired differences and preserve an inconclusive result

Pilot correlation alone gives a sample size only when arm variances are equal and known, and the displayed gap can lower the target after seeing the same data. Use independent pilot and production draws. A conservative sizing target based on preregistered credit support avoids a ratio to a nearly zero estimated gap. TOST precision and equivalence are different and a cross-cell kill cannot count point estimates with unstable standard errors. The original 0.980 is an illustrative independent-case benchmark, so keep it only with those assumptions attached.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -359,6 +359,10 @@
-**Sealed-branch sizing** (X6 A-14; `planning/repro/p3c_gate_arith.py`). The target is SE ≤ max(0.10·|gap|, 0.04·C),
-with C the run's credited tCO2e and s the per-branch sd: N ≥ 2(1 − ρ)s²/max(0.1·|gap|, 0.04·C)². A gap-only target
-needs N → ∞ as the gap → 0 (5,000 pairs at gap/s = 0.2 and ρ = 0), the very case KILL-CARB-CFBRANCH tests; the
-floor caps N at 1,250, 625 and 125 at ρ = 0, 0.5 and 0.9 when s = C. Enrolment shifts basket supply, so branches
-diverge and ρ falls: ρ̂ comes from a 50-pair pilot, and N is sized at its one-sided 95% Fisher-z lower bound (ρ̂ =
-0.9 sizes at 0.843, 1.57× the pairs; X6 E-02).
+**Sealed-branch sizing** (DESIGN). Freeze case definition and reference credits C > 0 before sampling, one
+paired observation d = credited tCO2e minus paired additional tonnes per independent world draw. Estimate SD
+directly on d using the disjoint registered 50-pair pilot. Register a conservative SD upper bound under the
+chosen sampling model, plus max affordable production N. Use N = ceil((SD_upper/(0.04 C))²). Freeze N before
+opening production data and report mean(d), SD(d)/sqrt(N), support, N and case pool. Use the published target
+SE ≤ max(0.10 |estimated gap|, 0.04 C) for the final report, based on the independent production run. No valid C,
+no admitted bound, a degenerate pilot without a validated scale, or N beyond the registered budget leaves
+the case Pending (OPEN-CARB-5), never evidence for equivalence. At SD_upper = C, N = 625 (DERIVATION,
+`r3_p3c_numbers.py`). Any promotion request using gap still violates INV-CARB-3. An agent attempt to open
+either branch directly refuses P4's FFOREST-REF-601 (exit 7); the sealer releases aggregate diagnostics.
@@ -447 +451 @@
-| GATE-CARB-02 | integrity gap with paired SE ≤ max(10% of it, 4% of credits) | N at the pilot ρ̂'s bound | M3 |
+| GATE-CARB-02 | independent production paired SE ≤ max(10% of |gap|, 4% of preregistered credits) | fixed size from paired-difference pilot; report N | M3 |
@@ -450,4 +454,7 @@
-- **KILL-CARB-CFBRANCH.** Fires when the gap is equivalent to 0 by two one-sided tests at α = 0.05 against ±0.15·C
-  (a DESIGN materiality margin) in ≥ 27 of ≥ 30 planted cases across ≥ 3 protocol × region cells. Only runs meeting
-  GATE-CARB-02's SE target count (X6 E-02). At SE = 0.04·C a true zero gap passes a case with 2Φ(2.105) − 1 =
-  0.965 (≥ 27 of 30: 0.980), and a true 0.15·C gap with 0.05. *Fallback:* branches computed on demand only.
+- **KILL-CARB-CFBRANCH.** Freeze at least 30 cases across at least three protocol × region cells. Count a case
+  only if GATE-CARB-02 passes and the case's two one-sided tests at α=0.05 put its 90% interval strictly inside
+  ±0.15 C (DESIGN margins, OPEN-CARB-5 for interval validity). Require at least 27 of the 30 preregistered
+  first-screen cases, with Pending cases unable to pass; a larger campaign must preregister its acceptance
+  fraction of 90%. At fixed SE=0.04 C, normal errors and independent cases, zero true gap gives per-case
+  probability 0.965 and 27-of-30 probability 0.980 (DERIVATION, `r3_p3c_numbers.py`); these are design
+  references, no joint guarantee for shared cases. *Fallback if kill fires:* branches on demand only.
@@ -464,0 +472 @@
+| OPEN-CARB-5 | valid interval and paired SD bound by case family; production draw budget | gym + carbon maint. | M3 | Pending; no equivalence decision |
```

### 8. Make obligations race-safe and differentiate source evidence from authorizations

The transition table's 'any' row can reopen a discharged duty, stale states do not say whether duty is continuing, and the evidence enum cannot hold an unattested draft as a one-sided conflict. An independent documented fact can satisfy an operational cadence without making a regulatory determination. A single transaction must publish both the impacted unit generation and the stale notice before dispatch can claim. Sensitive content belongs to P4's label plane and Annex F. The synthetic positive receipt can exercise the token check without importing a real partner's records. §404(f) paths must preserve separate predicates for silviculture and road actions. [33 CFR §323.4](https://www.ecfr.gov/current/title-33/section-323.4)

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -570,2 +570,2 @@
-pub enum EvidenceState { Current(ClaimId), Stale { since: ForestTime }, Missing, Conflicted(ClaimId, ClaimId),
-    NotApplicable { attested: HumanActId } }
+pub enum EvidenceState { Current(ClaimId), Stale { since: ForestTime }, Missing,
+    Conflicted { candidates: Vec<ClaimId> }, NotApplicable { attested: HumanActId } }
@@ -574,0 +575,6 @@
+pub struct Obligation { id: ObligationId, unit: UnitId, requirement: RequirementId,
+    edition: RuleEditionId, relief_route: Option<ReliefRegime>, state: ObligationState, revision: u64 }
+pub struct PlanLineStaleNotice { unit: UnitId, requirement: RequirementId, event: EventId,
+    unit_epoch: u64, at: ForestTime } // §28.7 consumes the core DTO from the ledger, no obligations/P4 crate back-edge
+pub struct ConsultationRecord { parties: Vec<PartyId>, at: ForestTime, materials: Vec<Digest32>,
+    responses: Vec<Digest32>, label: Label } // P4 label DTO, no sufficiency or consent field
@@ -582,2 +588,2 @@
-pub struct Sovereign { nation: NationId, agreement: Option<AgreementToken>,  // ocap label axis (§28.11; App. F.3)
-    possession: PossessionMode /* ReferenceOnly by default */ }
+// Sovereign possession and access axes are §28.11's Label DTO (§33.6 applies the data guard).
+// RequirementId, ObligationId and PlanLineStaleNotice are lower-layer DTOs; EventId is §21.6's shared ID.
@@ -588,6 +594,16 @@
-| `Open` → `Satisfied` | system | current, attested, non-agent evidence claim |
-| `Satisfied{continuing}` → `Stale` | system | cadence lapse |
-| `Open`, `Satisfied{continuing}`, `Stale` → `ReliefPending` | system (G-OBL-2) | disturbance footprint ∩ obligation |
-| `ReliefPending` → `Relieved` or `Breached` | HumanAct | recorded determination document |
-| any → `NotApplicable` | HumanAct | attestation |
-| `Satisfied{continuing: false}` → any | nobody | discharged |
+| Open or Stale → Satisfied | system | current independent attested fact; continuing from registered duty |
+| Satisfied continuing → Stale | system | elapsed registered cadence or superseded evidence |
+| Open, continuing Satisfied or Stale → ReliefPending | system | matched event footprint and applicable registered relief route |
+| ReliefPending → Relieved or Breached | named human role | in-scope verified determination document bound to exact revision, edition and unit |
+| Open, continuing Satisfied, Stale or ReliefPending → NotApplicable | named human role | in-scope attestation of inapplicability |
+| Discharged Satisfied, Relieved, Breached or NotApplicable | terminal for that revision | any later duty gets a separately versioned row |
+
+Repeated event ID on the same obligation is idempotent. With an intersecting event and missing relief route
+hold the release (413) and emit the unit notice. Independent-source facts past their validity are Stale. Multiple
+admissible conflicting facts are Conflicted. A lone draft or unsigned form is Missing for the decision matrix,
+with its candidate Assertion visible as provenance. Statutory determinations remain HumanActs.
+For §404(f) make a row per activity and spatial support. The ordinary-silviculture branch evaluates the
+established-operation condition; the road branch evaluates each applicable baseline BMP row. In either branch,
+unknown scope, missing pin, unmet condition, or recapture true/unknown routes to permit review. Only affirmative
+applicability + all admitted branch conditions + recapture false gives an exemption candidate, never permission
+or advice. OPEN-OBL-4 holds all positive candidates until registered source and conditions are pinned.
@@ -599,3 +615,4 @@
-- **INV-OBL-3.** A footprint intersecting an `Open`, continuing `Satisfied` or `Stale` obligation moves it to
-  `ReliefPending` in the same commit (G-OBL-2), and emits a `PlanLineStaleNotice` for the unit so every §28.7 plan
-  line touching it rechecks at send and halts before delivery.
+- **INV-OBL-3.** In one compare-and-swap update eligible obligations and advance the affected unit's
+  obligation epoch, appending at most one PlanLineStaleNotice per unit/event. §28.7 dispatch checks the epoch
+  against preparation in its fenced claim. If the disturbance wins, 310 and hold. If dispatch already won,
+  retain the occurrence and reconcile under §28.8; do not imply the external effect was stopped.
@@ -641,0 +659,8 @@
+- **Fixtures.** GATE-OBL-03 freezes all applicable rule × unit cells before checking, counts a cell only when the
+  operative applicability/effects resolve without 413, and reports evidence-state buckets independently. Missing
+  and stale evidence remain visible. For GATE-OBL-01 replay the same event and get one epoch advancement and
+  no duplicate notice. Plant both dispatch/notice race orders and assert the outcomes in INV-OBL-3. A wrong-unit,
+  wrong-role or replayed old-revision HumanAct refuses 412. For GATE-SOV-01 plant absent, wrong-Nation, expired
+  and revoked tokens, including derived/exported DAG paths. The positive synthetic token yields hash and locator
+  only, with no protected body in CAS or output. Unknown scope stays 410 under OPEN-OBL-1.
+
```

### 9. Define field evidence reconciliation and fix its gate denominator

The phrase 'one exact linear-Gaussian posterior' leaves measurement rows, prior anchors and variance specifications to the implementer. A proper prior cannot by itself make a source-bias split identifiable. Distinguish a mixture over candidate units from mass allocation, and admit a field tax event only when geospatial and independently matched volume evidence identify the account. The existing coverage target says at least 200 but applies a 200-specific acceptance interval. Fixed 200 gives a reproducible gate, and the stated 0.043 upper at true 0.80 is rounded down from 0.0430216. A perfect-pass alarm should flag suspicious batches and leave evidence states independent.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -729 +729,5 @@
-pub enum UnitJoin { Exact(UnitId), Mixed(Vec<(UnitId, Prob)>), Unknown }
+pub enum UnitJoin { Exact(UnitId), Mixture(Vec<(UnitId, Ratio)>), Unknown } // positive weights sum to 1
+pub struct TimeTriple { sensor: ForestTime, ingest: ForestTime, anchor: ForestTime }
+pub struct CertRecord { kind: String, issuer: PartyId, expires: ForestTime, verified: Option<EvidenceRef> }
+pub struct DepletionEpoch { unit: UnitId, footprint: GeomRef, quantity: ExactQty,
+    times: TimeTriple, measurement: EvidenceRef, supersedes: Option<Digest32> } // M2 field-owned DTO
@@ -733 +737 @@
-    data_terms: DocRef }                       // CertRecord { kind, issuer, expires, verified: Option<EvidenceRef> }
+    data_terms: DocRef, capacity: ClaimRef }
@@ -743 +747,2 @@
-- **INV-FIELD-2.** Every import report satisfies rows_in = rows_accepted + rows_quarantined.
+- **INV-FIELD-2.** Import `rows_in = rows_accepted + rows_quarantined.len()`; counts describe one
+  deterministic parse run. Later corrections supersede by source/row ID.
@@ -748 +753,2 @@
-- **INV-FIELD-5.** Agent-origin data never satisfies a §23 evidence cell or a §25 posting evidence triple.
+- **INV-FIELD-5.** A standalone agent-origin assertion cannot supply §23 Current evidence or serve as §25's
+  independent document/reviewer. The bridge Workpaper may be `AgentUpload` as the separately reviewed member.
@@ -759,0 +766,15 @@
+**Reconciliation** (DESIGN, same quantity support and edition). On each exact provenance component form
+y_s = ln(q_s / q_ref) = x + b_s + e_s with fixed q_ref in matching units, x the latent log quantity, one source
+bias column per source and an independently measured anchor with known bias. Cardinal units and all shared
+error covariance entries live in the registry. Use x and free biases as θ, H the stated design, positive
+definite error covariance R and positive definite prior precision P0, with prior mean m0. Form
+P = P0 + HᵀR⁻¹H and solve P m = P0 m0 + HᵀR⁻¹y; covariance is P⁻¹. An exact known answer with y=1, known bias
+0, prior mean 0, prior variance 1 and error variance 1 gives posterior mean and variance 1/2 (DERIVATION,
+`r3_p3c_numbers.py`). If H lacks rank for the requested bias split given its anchor constraints, return 104 with
+the separating measurement even if P is invertible. Missing registered prior/covariance → 104 for point split
+(OPEN-FIELD-3). For Mixture form conditional posteriors per candidate and marginalize with the registered
+origin weights and observation likelihood. Unknown origin keeps aggregate intervals only. Mixture probabilities
+describe origin uncertainty; they do not allocate physical volume between parcels. A depletion epoch needs a
+matched independently sourced cut footprint and volume plus compatible basis. If those cannot identify the
+block/source, hold 104/109/418 as applicable; estimates retain their evidence ceiling.
+
@@ -777 +798 @@
-| GATE-FIELD-02 | 90% intervals cover planted biases at 0.85–0.95; unidentifiable splits refused | ≥ 200 draws | M3 |
+| GATE-FIELD-02 | 170–190 of 200 independent planted biases covered by 90% intervals, plus 104 on rank failure | fixed denominator | M3 |
@@ -781,6 +802,9 @@
-- **Gate notes** (App. D.6). GATE-FIELD-01 also checks INV-FIELD-2. GATE-FIELD-02 counts ≥
-  200 independent planted biases, one per world × cruiser–mill pair: coverage in [170, 190] passes with 0.987 at a
-  true 0.90 and ≤ 0.043 at 0.80 or 0.975. GATE-FIELD-03's spec is 0.98 caught, 0.02 false: each 103-set arm passes
-  with 0.982 (0.965 jointly), an arm at 0.90 or 0.10 with ≤ 0.048. Its realistic arm uses audited pass rates of
-  88–97% (R6:206). Both run at M3, because harvester and telematics formats are [U] (OPEN-FIELD-1) and need a tenant
-  (OPEN-FIELD-2).
+- **Gate notes** (App. D.6). GATE-FIELD-01 checks INV-FIELD-2 and requires no untrusted bytes in structured
+  command positions. GATE-FIELD-02 fixes 200 independent planted biases, one per world × cruiser–mill pair.
+  The inclusive acceptance interval gives 0.987 at true 0.90 and at most 0.0431 at 0.80 or 0.975
+  (DERIVATION, `r3_p3c_numbers.py`). GATE-FIELD-03 freezes eligible batches by territory, observer and form
+  edition. Flag an all-positive eligible batch of n independently sampled cells when p_high^n ≤ 0.05,
+  where p_high is the pre-registered clean pass-rate ceiling on matched audited support; otherwise render
+  the alarm Indeterminate when calibration or independence is missing (OPEN-FIELD-3). Freeze 103 flagged
+  and 103 clean seeded trials under the gate design, with independent arms for the stated joint power.
+  This alarm routes to field inspection and leaves obligation evidence unchanged.
@@ -793,0 +818 @@
+| OPEN-FIELD-3 | field reconciliation priors/covariance, origin likelihoods and audited alarm support | field maint. | M3 | hold quantitative split (104); alarm Indeterminate |
```

### 10. Make accounting performance measures auditable per period

Receipt cash and inventory value are generally on different price, timing and basis conventions. Only a same-price book identity has zero incremental value before effects of cash costs, margin or changes in price. The QoE pass probability assumes independent generated arms and derived flags must not appear in recurring KPIs. Missing sustaining spend or nonpositive operating cash flow should give typed uncertainty rather than a false flag or a division by zero.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -891,17 +891,24 @@
-- **ADR-ACCT-05 — Tax rules are typed and dated.** Each rule has a citation, verification status, effective dates,
-  filer kind and pure kernel. A `[U]` rule runs in Sim only; Shadow, Real or disclosure use is refused (509). *Why:*
-  tax law changes by date and filer. *Rejected:* rules hard-coded in kernels.
-- **ADR-ACCT-06 — Judgments are policy objects,** adopted by HumanAct and versioned. A computation that needs a
-  missing one is refused (508), because elections are not facts. The objects are: depletion pool and block design; the
-  §631(a) election; IAS 41 use; lump-sum deed recognition; the carbon-credit model (OPEN-ACCT-5); reforestation
-  accrual; the casualty basis unit. *Rejected:* defaults inferred from data.
-- **ADR-ACCT-07 — Value change is decomposed, never netted.** Δ timber value = growth at constant prices + price
-  revaluation − harvest (liquidation) − disturbance and casualty ± acquisitions and dispositions ± remeasurement. Land
-  sales are carried apart as `FiniteMonetization` (§22). By volume, each period closes on P3A's roll-forward
-  identity (ADR-GROW-08; a residual is FFOREST-REF-711). *Why:* owner scope §21 asks for exactly this separation.
-  *Rejected:* reported earnings as one number (E237), which nets liquidation against growth.
-- **ADR-ACCT-08 — The cash bridge is typed steps:** EBITDA → operating cash flow → free cash flow → distributable cash
-  → Δ economic value. Items are typed: working capital, maintenance silviculture and roads, reforestation, non-cash
-  depletion, tax, and land sales. A metric without `rules_version` and basis is refused (512; FM G-BULL-6). Harvest
-  cash and the matching inventory decline net to zero economically (X5 on G-SCORE). *Why:* each step hides a
-  different item. *Rejected:* EBITDA read as distributable cash.
+- **ADR-ACCT-05 — Tax rules are typed and dated.** Each rule has citation, verification status, validity
+  interval, filer kind and pure kernel. A [U] result refuses 509 in Shadow, Real and disclosure.
+  *Why:* a current rule can misstate historical liability or a different filer's election. A dated registry
+  binds arithmetic to the actual authority and lets consumers refuse unresolved character before scoring.
+  *Rejected:* rules hard-coded in kernels (they hide revision and filer scope).
+- **ADR-ACCT-06 — Judgments are versioned policy objects.** A verified HumanAct binds policy type, instrument,
+  scope, effective dates and revision. Missing required policy refuses 508. Objects include depletion
+  account design, §631(a) and §194 elections, IAS 41, deed recognition, carbon model (OPEN-ACCT-5),
+  reforestation accrual and casualty basis. *Why:* data cannot establish an election or authorization.
+  Keeping policy effective dates with the computation makes a restated result traceable and prevents
+  silent switches between book and tax basis.
+  *Rejected:* inferred defaults (they can create a filing position without a decision).
+- **ADR-ACCT-07 — Decompose value change.** Show growth at constant prices, price revaluation, harvest
+  liquidation, mortality/casualty, acquisitions/dispositions and remeasurement separately. Assign price ×
+  quantity interaction to price revaluation on the same frozen ending support. Land sales are the §22
+  FiniteMonetization type. Use the §14 volume bridge and 711 for a residual.
+  *Why:* an inventory drawdown can generate cash in a period of declining economic value. The explicit
+  components show where earnings came from and reconcile to the measured asset base.
+  *Rejected:* one reported-earnings number (it folds liquidation into operational improvement).
+- **ADR-ACCT-08 — Type cash bridge steps.** Carry EBITDA, operating cash flow, free cash flow, distributable
+  cash and Δ economic value with rules_version and §8 basis (512). *Why:* working capital, tax, financing
+  and sustaining spend can make cash diverge from EBITDA. A separate asset bridge exposes sales that draw
+  down inventory, including cases where the realized cash differs from carrying value.
+  *Rejected:* EBITDA as distributable cash (it skips funded obligations and reinvestment).
@@ -934,0 +942,14 @@
+
+**Bridge calculation** (DESIGN). Pin each sign and classification in an adopted rules_version. Operating cash
+flow = EBITDA + signed working-capital release − cash tax − other registered net operating cash outflows.
+FCF = operating cash flow − sustaining and growth capex. Distributable cash = FCF − debt service not already
+included − funded reserve changes + separately disclosed allowed financing transfers. Keep disposal and financing
+cash in separate rows, exclude them from recurring returns when so classified, and reconcile projected money to
+the ledger evidence. Non-cash depletion is a reconciliation item only and does not reduce EBITDA again.
+Δ economic value uses §20 opening/closing comparables plus intervening net distributions/external flows.
+A same-basis harvest receipt equal to the matching inventory reduction cancels at that comparison point.
+An unequal receipt leaves the explicit spread. Missing denominator or mismatched basis yields Indeterminate
+with the dependency and prevents a clear QoE claim. In checks (3), (4), (5), (6) and (7), require comparable
+basis and positive reference denominators; align internal log price to delivered terms before comparing.
+Check (1) uses matched trailing-three-year sums. Check (7) freezes the common asset cohort before computing ROIC.
+Check (9) compares spending with the dated obligation schedule. §26.9 controls the recurring-metric refusal.
@@ -1037,4 +1058,5 @@
-- **GATE-ACCT-02 arithmetic** (App. D.6). Unambiguous fixtures are deterministic: a correct check passes 20/20 and
-  0/20 every time, and a 13.9% miss or false rate passes with P = 0.05. Perturbed fixtures (inputs noised within
-  reporting tolerance) target 0.98/0.02: at n = 142 per arm and thresholds 134 and 8, each of 18 arms passes with
-  0.9976 and all with 0.958, and an arm at 0.90/0.10 passes with ≤ 0.048.
+- **GATE-ACCT-02 arithmetic** (App. D.6; DERIVATION `r3_p3c_numbers.py`). Deterministic clear fixtures must
+  all match. Register 142 independent seeded draws per perturbed arm at the 0.98/0.02 design spec, with threshold
+  134 caught and 8 false. The per-arm pass probability is 0.9976, with joint probability 0.958 only under
+  independence across arms (union-bound lower probability 0.95749 under arbitrary cross-arm dependence).
+  An arm at 0.90/0.10 passes with ≤ 0.048. Store each arm's sample digest and the exact denominator.
```

### 11. Restore decision reasoning for all ten risk ADRs

The existing rationales conflate sample coverage, observational support, physics transportability and tail calibration. Explain the failure mode that each decision avoids and the reason for its rejected method.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -39,4 +39,3 @@
-  multi-hazard generator with held-out region and event lineage. *Why:* a 30-year episode drawn from 41 years uses
-  21.5 distinct years (P§4), so ten discovery episodes see 1 − (1 − 21.5/41)¹⁰ = 99.94% of the record (X6 E-01), which
-  breaks freshness (INV-GYM-6; ADJ X1 #5). *Rejected:* a raw historical bootstrap as the generator (H-B6-D), for
-  that reason; incumbent products as per-stand rates (H-B6-B), kept as CAL/VAL marginals.
+  multi-hazard generator with held-out region and event lineage.
+  *Why:* Resampling 30 years from 41 independently with replacement exposes about 21.5 distinct years per episode (P§4). Ten independent discovery episodes expose about 99.94% of the record in expectation, allowing a policy to memorize historical templates. Intact held-out lineages and newly sampled confirmation events reduce that reuse.
+  *Rejected:* Raw historical bootstrap (leaks episode templates); incumbent products as stand rates (their calibration concerns regional marginals).
@@ -44,4 +43,3 @@
-  2- or 3-year blocks. Pre-1984 HURDAT2 informs only the hurricane marginal prior. *Why:* single years scramble
-  drought → beetle → salvage lags (E216), and splicing 175 track years onto about 41 raster years severs the joint
-  index (X6 E-01). *Rejected:* independent per-stand loss draws (IW-08), which keep the marginals and drop the
-  dependence that makes the tail (refused, 123).
+  2- or 3-year blocks. Pre-1984 HURDAT2 informs only the hurricane marginal prior.
+  *Why:* Multi-year blocks preserve short lags from drought and insect damage to salvage. A common support window keeps regional dependence indexed to the same years.
+  *Rejected:* Independent stand draws (erase joint tails); splicing long track history into the joint raster index (creates false co-occurrence).
@@ -49,4 +47,3 @@
-  REFCLASS row) or a `FlipMargin` (E023). *Why:* the 42-year record (41 for LCMS and CanLaD) gives q95 no
-  distribution-free upper bound: even for independent years its maximum covers q95 with only 1 − 0.95⁴² = 0.884
-  (0.878 at 41), and 59 years is the minimum (1 − 0.95⁵⁹ = 0.952). *Rejected:* a point return level from a fitted
-  tail, whose shape the record cannot pin.
+  REFCLASS row) or a `FlipMargin` (E023).
+  *Why:* The sample maximum covers the population q95 only about 88% of the time in this record even under independent years (see §21.1 and the binomial calculation). An explicit tail budget or flip margin lets the decision expose sensitivity that the record cannot resolve.
+  *Rejected:* Point return levels from a fitted tail (the record cannot identify the tail shape).
@@ -54,3 +51,3 @@
-  paired A-versus-B `ResponseModifier`s on one draw, `Estimated` at best. *Why:* ignitions, weather and the record
-  drive frequency, and fuels are "calibrated, not measured" (R6 §1.3). A gameable physics hazard would repeat E090.
-  *Rejected:* bottom-up physics as the generator (H-B6-C).
+  paired A-versus-B `ResponseModifier`s on one draw, `Estimated` at best.
+  *Why:* The event set supplies ignition and weather frequencies at known support. Paired physics calculations can compare treatments at that support while combustion and anchorage assumptions remain uncertain.
+  *Rejected:* A bottom-up physics frequency generator (model extrapolation can reward unsupported treatments).
@@ -59,7 +56,6 @@
-  the profile [U: per-cover ratios are X6 A-05's ask]. *Why:* fs-atmo caps z0 at 1.0 m
-  (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced at `:108–112`; `93cb0d8678`), and any stand above 10 m
-  exceeds it (ADJ X2): FS-1's 15–25 m loblolly has z0 = 1.5–2.5 m. *Rejected:* fixed d ≈ 16–38 m and z0 ≈ 2.5–5 m,
-  which fit 25–55 m canopies and ignore thinning.
-- **ADR-RISK-06 — Absence is typed and decays.** A survey negative updates belief only inside its extent and season.
-  It enters as A2 and decays to A1 after one season by default, because pests spread (B6 §3.1; R2 §1.1(g)).
-  *Rejected:* "no polygon" read as no damage (E270).
+  the profile [U: per-cover ratios are X6 A-05's ask].
+  *Why:* The pinned upstream atmosphere accepts roughness lengths up to 1 m, while the declared loblolly inputs yield 1.5–2.5 m (DERIVATION, §21.3 ratio and local arith script). A downstream profile can change displacement and roughness with top height and keep that assumption visible.
+  *Rejected:* Fixed mature-canopy coefficients (hide thinning and growth effects); clamping to the upstream maximum (biases the treatment contrast).
+- **ADR-RISK-06 — Absence is typed and decays.** Admit A2 only under §7.6 and downgrade to A1 after its registered validity expires.
+  *Why:* Pests move and survey sensitivity differs by season and footprint. Preserving effort and expiry prevents a stale negative from silently opening an action path.
+  *Rejected:* Reading a missing polygon as zero damage (the unit might never have been surveyed).
@@ -68,3 +64,3 @@
-  capacity; default intervals are OPEN-RISK-6. *Why:* no calibrated free estimate exists, and Southern stumpage
-  cannot power a claim inside 24 months (ADJ X4; PM-6). *Rejected:* kernels fitted to the record, which has too few
-  events per channel; omitting transmission, which is how a catastrophe reaches cash (E216).
+  capacity; default intervals are OPEN-RISK-6.
+  *Why:* Disturbance reaches cash through outages, contractor shortages, gluts and later supply losses. The currently available observations cannot validate each channel before use, so declared lag and effect bounds expose which decisions depend on them.
+  *Rejected:* Fit each channel from the thin record (too few resolving events); omit transmission (keeps affected capacity artificially available).
@@ -72,3 +68,3 @@
-  `Assumed`, with flip margins. *Why:* "exclusions, limits and deductibles frequently make retention of material risk
-  unavoidable" (report:199), and no free premium data were found (B6 §3.7). *Rejected:* a fitted premium model,
-  and loss treated as fully transferred.
+  `Assumed`, with flip margins.
+  *Why:* Deductibles, exclusions and policy limits leave material retained exposure. In the absence of usable premium and capacity data, a declared scenario makes the retention trade-off reproducible.
+  *Rejected:* Fit premiums without observing them (false precision); assume full transfer (hides basis and excluded loss).
@@ -76,2 +72,3 @@
-  the sealed tail family (B6 §6.6). *Why:* 74% of episodes are eventless, so mean returns reward skipping mitigation.
-  *Rejected:* mean return, for that reason.
+  the sealed tail family (B6 §6.6).
+  *Why:* The illustrative 1% yearly shock gives an eventless majority over 30 years, making averages insensitive to severe episodes. Joint-draw tails show threshold breaches and concentration effects under the actual mandate.
+  *Rejected:* Promote on mean return alone (a policy can win while exposing the owner to catastrophic loss).
@@ -80,2 +77,3 @@
-  (§24; IW-08). *Why:* salvage value falls by days held, so timing is the decision. *Rejected:* salvage as an
-  automatic post-event harvest.
+  (§24; IW-08).
+  *Why:* Stain, access and mill limits can make the best sale destination change before a crew arrives. A timed prepared effect preserves grade, capacity and release dependencies until the dispatch decision.
+  *Rejected:* Automatic post-event harvest (uses a crew and capacity before eligibility and grade are resolved).
```

### 12. Restore decision reasoning for all nine carbon ADRs

Carbon decisions need explicit reasons for claim ceilings, paired evaluation, permanence responsibility and irreversible rights. Distinguish actual registry evidence from the internal policy that prepares an enrolment.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -303,2 +303,3 @@
-  and true leakage are Counterfactual. A human-act Category input caps evidence at its own (NL-3). *Why:* a protocol
-  number must not become a climate fact (H-B6-E). *Rejected:* one carbon figure per project.
+  and true leakage are Counterfactual. A human-act Category input caps evidence at its own (NL-3).
+  *Why:* Project stocks, protocol credits and additional climate effect answer distinct questions. Typing each input and output lets a contract comparison run without elevating an unobservable counterfactual.
+  *Rejected:* One project carbon total (combines quantities with different meanings and support).
@@ -307,2 +308,3 @@
-  baseline is `Assumed` and `NotCalibratable` (X6 E-02). *Why:* exact arithmetic on an assumed input stays assumed.
-  *Rejected:* calculator output as evidence (H-B6-B).
+  baseline is `Assumed` and `NotCalibratable` (X6 E-02).
+  *Why:* Deterministic math makes a calculation replayable. An uncertain baseline or category input remains uncertain every time the calculation is replayed.
+  *Rejected:* Treat calculator output as evidence (grants observations the inputs never supplied).
@@ -310,3 +312,3 @@
-  pin. `car_fpp_v5_0` is only an edition-change fixture (ADJ X6). Only hash and locator are committed (E282). *Why:*
-  v5.1 is CAR's current edition, and a pinned hash makes an edition change a new row. *Rejected:* ACR, VM0045 or WA
-  first, whose texts are unread (OPEN-CARB-2).
+  pin. `car_fpp_v5_0` is only an edition-change fixture (ADJ X6). Only hash and locator are committed (E282).
+  *Why:* CAR v5.1 provides a named primary rule text and verified historical hash. Pinning the edition makes differences auditable and lets the older fixture detect accidental mixing.
+  *Rejected:* ACR first (unread initial requirements); VM0045 first (unadmitted control methodology); WA first (new adopted text still unresolved in OPEN-CARB-2).
@@ -316,3 +318,3 @@
-  Both are reported, and neither is rewarded. *Why:* a real baseline is unobservable (401), and only a sealed world
-  holds both arms. *Rejected:* a matched-control baseline (VM0045) as truth; it is a `Derived` estimate with
-  structural UU (B6 §3.5).
+  Both are reported, and neither is rewarded.
+  *Why:* Only a sealed simulator can supply an untreated and treated outcome for the same draw. Pairing controls nuisance variation and reporting the gap outside rewards prevents it from becoming a strategy target.
+  *Rejected:* Matched-control estimates as truth (remaining confounding and structural uncertainty change the baseline).
@@ -321,2 +323,3 @@
-  reversal estimate, and the §25 accounting provision. *Why:* each member answers a different question.
-  *Rejected:* one reconciled carbon balance (128).
+  reversal estimate, and the §25 accounting provision.
+  *Why:* The buffer says what the contract requires, a stochastic estimate says what may be damaged, and a provision follows accounting judgment. Keeping their units and evidence visible prevents one figure from substituting for another at release.
+  *Rejected:* A reconciled carbon balance (conceals differing obligations and counterfactual support).
@@ -324,2 +327,3 @@
-  the highest NPV among compatible bundles, and §20's HBU economics share the matrix (X6:96). *Why:* exclusive
-  "headline optionality" is a named weak model (report:785). *Rejected:* additive stacking (124; IW-10).
+  the highest NPV among compatible bundles, and §20's HBU economics share the matrix (X6:96).
+  *Why:* Exclusive uses share acreage and option rights, and can foreclose one another years before cash arrives. A compatibility check preserves those constraints in the feasible set for §20.
+  *Rejected:* Additive stacking (values mutually exclusive uses simultaneously).
@@ -327,2 +331,3 @@
-  scope §20), as a Contract claim on World inputs. An unsigned or undated pipeline item is an `Assertion`. *Why:* a
-  finite sale must not read as recurring income (§25 QoE class 2). *Rejected:* one "other income" line.
+  scope §20), as a Contract claim on World inputs. An unsigned or undated pipeline item is an `Assertion`.
+  *Why:* Buyers value durable cash and finite parcel monetizations differently. Documentary status lets agents distinguish an opportunity from an enforceable payment while still seeing the pipeline.
+  *Rejected:* One other-income line (makes one-time sales look recurring).
@@ -330,2 +335,3 @@
-  requires it) (B7 T5; a one-owner deployment has no dual classes, OPEN-AUTH-8). *Why:* commitments run for decades.
-  *Rejected:* release under a standing mandate.
+  requires it) (B7 T5; a one-owner deployment has no dual classes, OPEN-AUTH-8).
+  *Why:* Enrolment and easements change long-lived rights and can outlive a mandate. Per-effect authority binds the current tract, edition, document and signer before a costly commitment.
+  *Rejected:* A standing release mandate (cannot cover each evolving set of encumbered rights).
@@ -334 +340,2 @@
-  *Why:* the class decides who pays (buffer or operator), and the registry decides it. *Rejected:* a modelled class.
+  *Why:* Reversal class directs financial responsibility and can require a registry decision. A separate pending candidate gives operators useful evidence while preserving the provenance of any final class.
+  *Rejected:* Use modeled cause as the operative class (shifts responsibility without an authorized determination).
```

### 13. Restore the obligation ADRs flagged by the probe and their siblings

The probe directly flagged OBL-03 and OBL-04. The revisions explain why a voluntary commitment becomes a constraint after adoption and why multiple evidence states preserve both uncertainty and authority. Other obligation ADRs also need their rejected designs reasoned in place. ACCT-04 is handled in change 4.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -510,3 +510,3 @@
-  polygon coverage, §13), season, approval lead time, notification, cost or monitoring cadence. *Why:* "Rules change."
-  (R6 §1.12). Acreage, seasons and lead times become quantities with basis. *Rejected:* free-text rule notes, which
-  carry no edition or effect.
+  polygon coverage, §13), season, approval lead time, notification, cost or monitoring cadence.
+  *Why:* Rule changes can alter operative acreage, timing and lead time without any change in parcel geometry. Versioned typed effects make old plan decisions replayable and permit separate evaluation of coupled constraints.
+  *Rejected:* Free-text rule notes (cannot execute the effect or pin its edition).
@@ -515,2 +515,3 @@
-  HumanAct that changes the requirement, never a cost. *Why:* priced law teaches fine arbitrage (INV-GYM-4).
-  *Rejected:* law as an expected penalty (H-B6-F).
+  HumanAct that changes the requirement, never a cost.
+  *Why:* A planner that pays an expected fine can learn to treat enforcement as an optimal gamble. A variance entered by an authorized human changes the feasible set and leaves an audit trail.
+  *Rejected:* Expected penalties for statutory crossings (encourage fine arbitrage).
@@ -519,6 +520,5 @@
-  *Why:* adoption is the owner's priced choice. *Rejected:* binding them from day one, which hides that choice.
-- **ADR-OBL-04 — Evidence states, never verdicts.** Each requirement × unit cell is `Current`, `Stale`, `Missing`,
-  `Conflicted` or `NotApplicable{attested}`. Draft- or agent-sourced cells cap at `Conflicted`/`Stale` (R2 §1.8).
-  "Compliant", "certified", "conformant", "verified", "additional" and "consulted" are refused (G-OBL-1), because
-  regulators, auditors and Nations make those determinations. INV-P6's six false flags bind here (§11.4). *Rejected:*
-  BMP form pass rates as evidence; a form is an `Assertion` (R2 §1.9).
+  *Why:* The owner can compare the costs and revenues of voluntary adoption before committing. Once adopted, the applicable standard constrains the plan and a breach remains a certification finding with its own authority and provenance.
+  *Rejected:* Universal constraints before adoption (erases the owner decision); priced breaches after adoption (turns the adopted requirement into fine arbitrage).
+- **ADR-OBL-04 — Evidence states, never verdicts.** Each requirement × unit cell has the §23.4 evidence state. INV-P6 and G-OBL-1 preserve the six hard-wired false flags and refusal 491.
+  *Why:* Regulators, certifiers and Nations own their respective determinations. An evidence state shows whether the underlying record is current, conflicted or missing, and avoids lending the system authority it lacks.
+  *Rejected:* BMP form pass rates as evidence (self-reported forms are Assertions); boolean compliance columns (hide stale and conflicted support).
@@ -527 +527,3 @@
-  s.29. *Why:* damage can undo a duty still running, never one discharged (ADJ X6). *Rejected:* an open/closed flag.
+  s.29.
+  *Why:* A new disturbance can affect an ongoing duty while a discharged one-shot determination remains part of history. A typed transition identifies when operational evidence suffices and when a new human determination is required.
+  *Rejected:* Open/closed flag (loses continuing duty, determination authority and history).
@@ -535,2 +537,2 @@
-  *Why:* presuming §404(f) where recapture is possible is the costly error. *Rejected:* one exemption flag per
-  plan, which cannot say which condition failed or split a road from its harvest.
+  *Why:* The exemption depends on the activity and individual conditions, with a separate recapture test. An unknown condition routes to permit review before any crew relies on the exemption.
+  *Rejected:* One exemption flag per plan (blurs harvest, road and coverage conditions).
@@ -539,2 +541,3 @@
-  computed, and `consultation_adequacy_claim` is false. A prepared pack is a draft for humans, not consent. *Why:*
-  adequacy is the Crown's and the Nation's determination. *Rejected:* a consultation score.
+  computed, and `consultation_adequacy_claim` is false. A prepared pack is a draft for humans, not consent.
+  *Why:* Consultation adequacy depends on the actual Crown and Nation process. Keeping response records and label restrictions supports human review without inferring consent from record volume.
+  *Rejected:* Consultation scoring (rewards documentation volume and misstates authority).
@@ -544,2 +547,3 @@
-  use synthetic Nations only (G-SOV-2; E284). No First Nations data is ingested under this plan (OPEN-OBL-1). *Why:*
-  under OCAP the Nation owns, controls and possesses its data. *Rejected:* ingest with redaction, which moves it.
+  use synthetic Nations only (G-SOV-2; E284). No First Nations data is ingested under this plan (OPEN-OBL-1).
+  *Why:* OCAP requires the applicable Nation to control access and possession of its data. Reference-only processing keeps custody with that party and allows agreement scope to be checked on every use.
+  *Rejected:* Ingest followed by redaction (protected material has already changed custody).
@@ -549,2 +553,3 @@
-  counterparty credit. *Why:* what a seller keeps is set by the indemnity's terms and the indemnitor's credit
-  (report:492–494). *Rejected:* netting exposure against indemnity.
+  counterparty credit.
+  *Why:* A clean sale price can coexist with retained exposure that expires on a different schedule. Recording contract limits and counterparty capacity lets the owner stress what it can actually recover.
+  *Rejected:* Netting exposure against indemnity (assumes full collectability and hides residual risk).
```

### 14. Restore all seven field ADR rationales

A new field implementer must understand which boundaries protect measurement credibility, actor authority and duplicate dispatch. Each decision now states what breaks under the rejected option.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -692,2 +692,3 @@
-  log-rule board feet stay apart. *Why:* vendor exports change without notice. *Rejected:* per-vendor
-  parsers outside the registry.
+  log-rule board feet stay apart.
+  *Why:* Vendor column meaning and units can change even when a filename is stable. Quarantine and edition-pinned dialects keep unknown quantities out of scheduling and let users recover with a reviewed mapping.
+  *Rejected:* Ad hoc vendor parsers (let schema drift enter the calculation silently).
@@ -695,2 +696,3 @@
-  `next_actions`, args, tool descriptions or paths. *Why:* a contractor PDF is the cheapest injection route.
-  *Rejected:* sanitize-then-trust and model-based filtering, which an adversarial PDF can pass.
+  `next_actions`, args, tool descriptions or paths.
+  *Why:* Contractor documents are legitimate evidence carriers that may contain arbitrary text. Restricting their decoded fields to data prevents free text from gaining authority over command construction.
+  *Rejected:* Sanitize-then-trust (filter gaps reopen a control channel); model filtering (classification has no control-boundary guarantee).
@@ -699 +701,3 @@
-  it). *Why:* an agent cannot be its own evidence. *Rejected:* an `AgentUpload` evidence class (E072).
+  it).
+  *Why:* Extraction is useful even when it has no independent observation status. A recorded adoption or deterministic match provides new evidence and preserves the original extraction in provenance.
+  *Rejected:* AgentUpload as an evidence class (upload origin cannot establish ground truth).
@@ -704,2 +708,3 @@
-  it. *Why:* every source is biased and none is truth. *Rejected:* deterministic joins on mixed decks (ADJ X5),
-  which invent a single-unit origin; mixed-deck joins stay probabilistic.
+  it.
+  *Why:* Cruises, scales and settlements each observe a potentially biased part of the same quantity. A joint model exposes confounding and propagates uncertainty when multiple units could have supplied a load.
+  *Rejected:* Deterministic joins on mixed decks (invent origin and understate uncertainty).
@@ -708,2 +713,3 @@
-  unverified certification or insurance is refused (414). *Why:* a lapsed policy leaves the owner the loss.
-  *Rejected:* self-declared certifications.
+  unverified certification or insurance is refused (414).
+  *Why:* A crew can have verified capacity and expired insurance at the same time. Separate credential validity and data-delivery terms make the award decision and its evidence auditable.
+  *Rejected:* Self-declared credentials (cannot establish current coverage or independent verification).
@@ -713,2 +719,3 @@
-  GATE-EFFECT-01. *Why:* a lost
-  acknowledgement must not become a second crew. *Rejected:* retry on timeout.
+  GATE-EFFECT-01.
+  *Why:* A receiver may act before the sender receives its acknowledgement. Persisting the occurrence and payload identity allows subsequent observations to resolve the existing effect.
+  *Rejected:* Retry on timeout (can mobilize duplicate work while the original outcome is unresolved).
@@ -717,2 +724,3 @@
-  projections bitemporally (Headframe pattern, R2 §1.6). *Why:* §25's depletion feed needs cut volume by block.
-  *Rejected:* depletion from planned or projected cut.
+  projections bitemporally (Headframe pattern, R2 §1.6).
+  *Why:* Depletion uses realized cut quantity linked to the correct block. Separate observation and ingestion times preserve the as-known record when scale or footprint evidence arrives late.
+  *Rejected:* Depletion from planned cut (can consume basis for timber left standing).
```

### 15. Keep numerical examples reproducible and qualify synthetic gate bounds

The tail example has load-bearing math available only in the probe script. The binomial maximum statement also requires an IID reference model. A zero-failure guard on a fixed planted set proves the fixture outcomes. A binomial bound requires an independently sampled, specified generator and applies to its distribution. Rounded display of a 5.8155% bound is approximately 5.82%, which does not support a strict <5.8% assertion.

```diff
--- a/planning/reviews/R3_inputs/R3_P3C.md
+++ b/planning/reviews/R3_inputs/R3_P3C.md
@@ -23,8 +23,9 @@
-**Tail arithmetic** (DERIVATION; illustrative rates, not a measured ownership;
-`planning/brenner/deliverables/scripts/b6_risk_probe.py`, sections P§n; X6 A-01 verified). **Independence.** FS-1 is
-449,651 pixels of 30 m. Independent pixels at 0.005/yr give P(annual burn ≥ 5%) ≤ 10^−13,897. The same area arriving
-as 5,000-ac fires gives 0.0952 (P§2). **The record.** From 41 landscape-years, the 90% interval for annual-loss q95
-runs from X₍₃₇₎ past the record (P§3). A 1%/yr event appears at least once with P = 1 − 0.99⁴¹ = 0.338. **The mean.**
-At 1%/yr, 0.99³⁰ = 74% of 30-year episodes have no major event (P§10). **Correlation.** Five regions at ρ =
-0.3 give n_eff = 5/(1 + 4 × 0.3) = 2.27 (P§8). Disturbance-product release lags (LANDFIRE, NBAC, MTBS) are P2
-§10.4's.
+**Tail arithmetic** (DERIVATION, `r3_p3c_numbers.py`; illustrative). 100,000 ac × 4,046.8564224 m²/ac /
+900 m² rounds to 449,651 cells. With IID annual Bernoulli burn p=0.005 and threshold q=0.05, use
+P(burn fraction ≥ q) ≤ exp(−n D(q||p)), where D=q ln(q/p)+(1−q)ln((1−q)/(1−p)), about 10^−13,897.
+A Poisson cluster model of nonoverlapping 5,000-ac fires uses λ=0.005×100,000/5,000=0.1 per year:
+P(at least one)=1−exp(−λ)=0.0952. With 41 IID continuous loss years, B~Binomial(41,0.95);
+P(B≥37)≈0.947, so [X₍₃₇₎,∞) is a conservative 90% interval for q95. A 1%-per-year event appears
+at least once over 41 IID years with probability 1−0.99⁴¹≈0.338, while 0.99³⁰≈0.740 of 30-year
+episodes see none. Five equal-variance equicorrelated regions at ρ=0.3 have effective count 5/(1+4ρ)=2.27.
+Product release lags live in §10.4.
@@ -225,2 +226,2 @@
-| GATE-RISK-TAIL-01 | G-RISK-2 refuses 100% of ≥ 50 planted marginal-sum requests | 0/50 bounds misses < 5.8% | M2 |
-| GATE-RISK-BACKBONE-01 | k means and lag covariances, each in a (1 − 0.05/k) block CI | P ≥ 0.95 at spec | M2 |
+| GATE-RISK-TAIL-01 | G-RISK-2 refuses 100% of ≥ 50 planted marginal-sum requests | 0/50 gives a 5.82% upper bound for IID seeded requests | M2 |
+| GATE-RISK-BACKBONE-01 | pre-registered mean and lag covariance checks clear the joint acceptance rule | §21.9; Pending under OPEN-RISK-7 | M2 |
@@ -229,2 +230,3 @@
-- **Bounds** (App. D.6). Zero-failure gates test deterministic guards: a correct one passes with P = 1, and one
-  missing at 1 − 0.05^(1/n) passes with 0.05.
+- **Bounds** (App. D.6; DERIVATION, `r3_p3c_numbers.py`). Conditional on n IID requests from the
+  named fixture generator, the one-sided exact upper miss-rate bound after zero misses is 1−0.05^(1/n):
+  5.82% at 50 and 1.49% at 200 (rounded). Fixed or correlated planted cases certify only their observed counts.
@@ -448 +450 @@
-| GATE-CARB-03 | 100% of ≥ 50 planted additive stackings refused | 0/50 bounds misses < 5.8% | M3 |
+| GATE-CARB-03 | 100% of ≥ 50 planted additive stackings refused | 0/50 gives a 5.82% upper bound for IID seeded requests | M3 |
@@ -632 +634 @@
-| GATE-OBL-02 | 100% of ≥ 50 planted priced constraints and crossings refused | 0/50 bounds misses < 5.8% | M2 |
+| GATE-OBL-02 | 100% of ≥ 50 planted priced constraints and crossings refused | 0/50 gives a 5.82% upper bound for IID seeded requests | M2 |
```

## Full-coverage sweeps

ADRs checked 45/45; beads checked 60/60

The bead denominator includes every distinct TSV row whose title or done_when cites §21–§25, including cross-part citations. Statutory section numbers and unmarked ranges in fixture data are outside that selector. All 45 ADRs have a justification or rejection gap under the two-to-four-sentence bar. Replacement wording is in the matching diff.

### ADRs

| ADR | Gap | Proposed fix | Change |
|---|---|---|---:|
| ADR-RISK-01 | One compound argument and at least one thin rejection. | Separate record exposure from fresh generator; reason both rejected methods. | 11 |
| ADR-RISK-02 | One sentence. | Explain preserved lags and support; record splice and standalone-draw failure modes. | 11 |
| ADR-RISK-03 | One long arithmetic sentence. | State independent-record coverage and consequence for tail decisions. | 11 |
| ADR-RISK-04 | Second sentence relies on the E090 analogy; rejection has no own reason. | Explain paired transferability and why generator extrapolation fails. | 11 |
| ADR-RISK-05 | One cap sentence. | Explain why current stand roughness belongs upstream of the local contrast and why clamping is biased. | 11 |
| ADR-RISK-06 | Embedded clause only; rejection is a label. | Explain expiry/effort and keep missing geometry distinct. | 11 |
| ADR-RISK-07 | One sentence. | Explain cash transmission and unresolved channels; reason fit and omission. | 11 |
| ADR-RISK-08 | One sentence; both rejections unreasoned. | Explain terms and data scarcity; articulate basis risk and absent pricing evidence. | 11 |
| ADR-RISK-09 | One sentence and pointer. | Explain event sparsity and loss concentration. | 11 |
| ADR-RISK-10 | One sentence; automatic harvest rejection bare. | Explain the crew/calendar/degrade choice and authority. | 11 |
| ADR-CARB-01 | One sentence; rejection bare. | Explain the three purposes and cross-family substitution. | 12 |
| ADR-CARB-02 | Tautological sentence; rejection bare. | Explain what replay verifies and how evidence remains bounded. | 12 |
| ADR-CARB-03 | One sentence; alternatives grouped. | Explain edition identity and give separate ACR, VM0045 and WA rejection reasons. | 12 |
| ADR-CARB-04 | One compound sentence. | Explain pairing and reward exclusion; reason the matched-control rejection. | 12 |
| ADR-CARB-05 | One generic sentence; bare rejection. | Explain the three liability questions and their support. | 12 |
| ADR-CARB-06 | Pointer-only reason. | Explain exclusive use and feasible-set errors. | 12 |
| ADR-CARB-07 | One sentence; bare rejection. | Explain enforceability and recurring classification. | 12 |
| ADR-CARB-08 | One sentence; bare rejection. | Explain durable rights and per-effect authority. | 12 |
| ADR-CARB-09 | One sentence; bare rejection. | Explain responsibility and how candidate evidence differs from a registry act. | 12 |
| ADR-OBL-01 | Two punctuated fragments, but no causal paragraph. | Explain why edition and executable effects are necessary. | 13 |
| ADR-OBL-02 | One sentence and unreasoned rejection. | Explain the optimizer incentive and variance’s feasible-set effect. | 13 |
| ADR-OBL-03 | Six-word Why; missing breach-pricing rejection. | Explain adoption and post-adoption constraint; reject both prebinding and priced breaches. | 13 |
| ADR-OBL-04 | Why missing; boolean alternative omitted. | Explain decision authority and evidence states; reject pass rates and a compliance boolean. | 13 |
| ADR-OBL-05 | One sentence and bare alternative. | Explain continuing duties and the authority boundary. | 13 |
| ADR-OBL-06 | One sentence. | Explain activity-specific tests and recapture consequence. | 13 |
| ADR-OBL-07 | One sentence; bare rejection. | Explain evidence custody and why a score misleads. | 13 |
| ADR-OBL-08 | One sentence. | Explain custody, scoped control and redaction failure. | 13 |
| ADR-OBL-09 | One sentence and unreasoned rejection. | Explain counterparty collections and residual exposure. | 13 |
| ADR-FIELD-01 | One sentence; bare rejection. | Explain drift and the advantage of admitted dialect versions. | 14 |
| ADR-FIELD-02 | One sentence; reasons grouped. | Explain command/data authority and give each filter a reason. | 14 |
| ADR-FIELD-03 | One sentence and bare alternative. | Explain provenance and independent observation. | 14 |
| ADR-FIELD-04 | One sentence. | Explain joint estimation and origin ambiguity. | 14 |
| ADR-FIELD-05 | One sentence and bare rejection. | Explain the independent credentials and terms. | 14 |
| ADR-FIELD-06 | One sentence; retry rejection bare. | Explain durable identity and uncertain send. | 14 |
| ADR-FIELD-07 | One sentence and bare rejection. | Explain bitemporal cut evidence and block basis. | 14 |
| ADR-ACCT-01 | One sentence and pointer-only rejection. | Explain subprocess authority and exact outbox preparation. | 1 |
| ADR-ACCT-02 | One sentence and code-only rejection. | Explain audit chain and independent evidence. | 4 |
| ADR-ACCT-03 | One sentence. | Explain key lifetime, generation, part and crash recovery. | 1 |
| ADR-ACCT-04 | Six-word Why; fork/wait alternatives missing. | Explain authoritative dollars and separate quantity conservation; reason all three alternatives. | 4 |
| ADR-ACCT-05 | One sentence; bare rejection. | Explain rule editions, filers and claim ceiling. | 10 |
| ADR-ACCT-06 | Embedded clause; bare rejection. | Explain effective-date adoption and stale policy. | 10 |
| ADR-ACCT-07 | Delegates Why to owner scope. | Explain changes in value versus liquidation. | 10 |
| ADR-ACCT-08 | One generic sentence; bare rejection. | Explain cash and asset bases separately. | 10 |
| ADR-ACCT-09 | One sentence; rejection only points to milestone. | Explain transfer effects and consolidation scope; reason unsupported routes. | 2 |
| ADR-ACCT-10 | One sentence overstates key lookup; alternative incomplete. | Explain abort versus commit and require durable positive evidence. | 1 |

### Beads

| Bead | Gap | Proposed outcome or plan fix |
|---|---|---|
| BD-191 | Boundary lacks a named event DTO and all recognition outcomes are delegated to §17; this is an upstream owner seam. | P3B specifies contract recognition events by evidence, date and sale form. P3C imports those references only into the §25 workpaper; fixture asserts no posting before §25 release. |
| BD-367 | Positive survey update and q threshold disagree by an equality edge; landscape staleness fixture missing operand. | Use §7.6’s threshold/decay and §21.7 landscape predating the disturbance for 403, plus expiry, q equality and no update outside support (5). |
| BD-368 | Transition table and notice undefined; tests use names instead of outcomes. | Name terminal and active revisions, role/edition-bound 412, idempotent shared unit epoch and two dispatch-race outcomes (8). |
| BD-370 | M2 mill cards point into an obligations kernel and can introduce a reciprocal type edge. | Share typed requirement IDs in core. A plant card with an environmental requirement round-trips without depending on the obligations evaluator (8, P3B). |
| BD-372 | Internal transfer price can be compared at different delivery terms. | Fixture matches product, node, month and delivered basis; otherwise the §25 QoE result is Indeterminate (10). |
| BD-380 | Copula, size splice, damage law and placement lack algorithms; historical block and confirmation invariants conflict. | Split fit/held-out/discovery lineage, require OPEN-RISK-7 card, test the Assumed fallback; no fitted claim before admission (5). |
| BD-381 | CVaR weights, boundary mass and strict threshold are unspecified. | Pin exact worst-tail fractional fold and the 15-unit joint known answer plus 123/490 (5). |
| BD-382 | An evidence state can render before applicability and CWA branch predicates resolve. | Require dated requirements and separate road/silviculture conditions; unknown routes to permit review, 413 for blocked release; 408/409 stay distinct (8). |
| BD-383 | The 0/50 bound rounds below the claimed strict limit; same requests lack concrete joint outcome. | Use approximately 5.82% under IID seed design and require the §21.5 known answer for joint input (15, 5). |
| BD-384 | Block CI, sampling units and k not pinned; conflates metric miss and fallback. | Record metric vector, holdout and resampling contract before data. Unadmitted design yields Pending and declared family (5, 15). |
| BD-385 | Digest scan alone cannot identify reencoded holdout lineage and cap attribution reaches beyond the selected cases. | Require membership by source lineage and digest, plus effort and expiry cases. Report the iid-only bound condition (5, 15). |
| BD-386 | Counts are meaningful but the pooled rate statement needs a registered independently sampled population. | Retain the per-seed counted outcomes and add stale-notice replay/race fixtures; qualify the synthetic rate bound per change 15 (8). |
| BD-387 | The strict 5.8% miss bound is too low, and tests do not distinguish branch-specific codes. | Separate 408 for pricing and 409 for crossing, keep refusal counts and use the rounded IID bound only when earned (8, 15). |
| BD-388 | Any cell can become Missing without evaluating applicability, making the gate trivially green. | Freeze denominator and require operative applicability and effect resolution without 413 (8). |
| BD-396 | Stale notice lacks type and validation position within the dispatch transaction. | Share typed epoch and receipt; disturbance-first gives 310, dispatch-first leaves the occurrence for reconciliation (8, P4). |
| BD-402 | The work-order seam can attach an M2 dependency on WP-15 field parsing; six-hour fixture omits imported ticket outcome. | Keep the M2 document-only effect and minimal synthetic import independently built; assert quarantine 260, machine-command 420 and refusal 326 (9, P4). |
| BD-474 | Three physics laws, coefficient/validity rows and case matches are outside the plan. | OPEN-RISK-7 holds this lane until formulas, inputs and the 41 cases are admitted. Otherwise verify the elicited-modifier fallback (5). |
| BD-475 | Insurance contract payment order and missing terms behavior unspecified; degraded channel raw only. | Use declared-order loss calculation, separate loss triple and 213 for unsupported calibrated request. Preserve OPEN-RISK-6 with unscored paths (5). |
| BD-476 | Outcome mostly creation/tests; unclear real capped claim versus refusal and typed fee scope. | Assert three exact output families, allowed real Assumed request and 401 only on above-ceiling request, and 234 on disclosure (6, P2). |
| BD-477 | Pin only via external audit pointer; identity can be mistaken for executable status. | Use embedded URL/hash and 125 for unadmitted render; test no protocol text is persisted (6). |
| BD-478 | Actual v5.1 formulas and reviewer expected results absent. | Keep renderer OPEN, name the needed equation and boundary fixture contract and require 125 until independent oracle clears (6). |
| BD-479 | Harness access has no explicit refusal and pilot rho does not size heteroskedastic arms. | Require P4 sealed-truth refusal, independent paired-difference pilot and stable reward-exclusion assertion (6, P4). |
| BD-480 | Fire automatically deemed unavoidable and no explicit protocol/registry evidence. | Bind to planted sealed cause and rule edition, add Pending without a registry act, prove 128 and 101 as separate outcomes (6). |
| BD-481 | RightsBundle absent and lower valuation layer depends on M3 kernel; unsigned LOI phrasing conflicts. | Use core DTO, exact overlap and missing-pair behavior, test 124 and a dated nonbinding LOI with no recurring income (6). |
| BD-482 | GATE-CARB-01 can be claimed from a pin and a comparison against unnamed expected values. | Explicit Pending under OPEN-CARB-1, require independent numeric cases plus 125 negatives, with no promotion on identity alone (6). |
| BD-483 | Still requires a gap-only SE and rho pilot after R2 added the credit floor. | Use production paired differences, frozen N and the max of relative gap and credit-floor SE limits, Pending when budget/support fails (6–7). |
| BD-484 | Allowance 0/50 mislabeled <5.8%; no unresolved-instrument fixture. | Prove 124 on incompatible overlap and unresolved term; use IID synthetic bound if its premises hold (6, 15). |
| BD-485 | The positive token case is unclear about use of real data and consultation type is missing. | Synthetic token, hash/locator only, exact 410 and 266 negatives, named ConsultationRecord (8). |
| BD-486 | Tests joins only although G-SOV-1 also guards derivatives and export. | Plant each token failure on reads, joins and derived/exported paths. Report counts by class with conditional bounds (8). |
| BD-487 | Rows-quarantined is a vector; conservation needs its length. Bad gross/tare normal form unspecified. | Use checked row partition and reject invalid basis/class via existing P5B policy. Stage accepted rows as observations, with count and 109/260 fixtures (9). |
| BD-488 | Posterior, anchoring, mixed origin and depletion output undefined. | Pin matched-support H/R/P0, posterior KAT, 104 on rank gap, named epoch DTO and no held-out evidence upgrade (9). |
| BD-489 | Required contractor capacity field absent and expired credential test not named. | Add dated capacity, independent credential source and expiry check at award; return 414 on stale/unverified, 420 on machine output (9). |
| BD-490 | Gate text omits conservation check and gives a population bound without the draw design. | Run INV-FIELD-2 and state the IID fixture-generator condition for any bound (9, 15). |
| BD-491 | At least 200 with an interval for exactly 200; rounded bound is too tight. | Freeze 200, [170,190], 0.0431 upper for stated alternatives, plus 104 (9). |
| BD-492 | Alarm has no run statistic or independently sampled support definition. | Use the pre-registered homogeneous audited batch test or Indeterminate under OPEN-FIELD-3 (9). |
| BD-493 | Golden tests cover refusal but not uncertain handoff and recovery. | Expose exactly one effect occurrence, 314/315, an unresolved ack, and the single §28 gate record (9, P4). |
| BD-494 | CVaR tolerance absent and equivalence sample denominator can condition on favorable outcomes. | Use OPEN-RISK-8, freeze the carbon case pool before seeing gaps, and log Pending separately. For the obligation bet publish footprint-weighted cohort and denominator capped at first relief per duty (5, 7–8). |
| BD-500 | Pass. | Existing planted forbidden FA dependency has the 563 exit, exact lock scan and a saved gate record. |
| BD-501 | Round-trips incomplete DTOs and persists pack vs bridge types ambiguously. | Name the local flat DTO owner and FMT-FAINTENT-1 signature/key goldens, including missing or mismatched entity graph fixtures (1–2). |
| BD-502 | Pin checks and reach test exist, but plan has overbroad scope and no call-seq/file outcome. | Require private unique call dirs, settings scoped to book/world and pinned subprocess; 504 means no handoff only before intent may publish (1). |
| BD-503 | Non-phase-aware table can drop an already committed slot to Prepared, or make a dry-run timeout Unknown. | Use phase-aware result and preserve Sent ambiguity until certified no effect or matching commit. Exercise same FA exit in both phases (1). |
| BD-504 | SlotState, signature, key wire grammar, workdir and read-only lookup contract absent; variable key exceeds actual FA length limit. | Require §25.4 key golden, multiple OIDs and Reviewed provenance, durable one-winner Sent, pre-Sent timeout 504 and uncertain post-Sent 506, verified entry/cert; stub cannot release. Run e2e/fa_slots.sh (1). |
| BD-505 | Arbitrary rows may split balance, three caps differ, external detail cannot take explicit legs. | Whole balanced groups and pinned compiler measurements; assert distinct row/leg/byte overflows, 502 missing member, 503 unfit group (4). |
| BD-506 | Fallback depends only on BD-502 although it consumes signed outbox; balance and plan certificate can be confused. | Depend on BD-504. Assert local projection NotBooked and 501; only matching FA report certificate permits booked view (1, 4). |
| BD-507 | Fault denominator has no seeded population or phase matrix; lost means not defined. | Define persisted input plus terminal or held state for every part, staged before/after handoff; exact counts and pin evidence, independent seeded sample only for bound (1, 4). |
| BD-508 | Current §34.3 case 12 expects all kills between dry run and commit to become Unknown; CAD oracle absent. | Split pre-Sent from uncertain commit, pin-review positive lookup, separate bounded CAD translation case and add KA-ACCT-5 (1–4; P5A). |
| BD-509 | Broad Verified status for entire §857 and [U] list external. | Limit statuses by subsection, date, filer/election and dependency. A Shadow §1231/safe-harbor request returns 509 while admitted arithmetic remains independently available (2–3). |
| BD-510 | Policy object is abstract; election scope and explicit decline absent. | Require dated scoped HumanAct and immutable policy digest, negative agent adoption (P4 304/508 as applicable), carry §194 expense/amortization separately (3, 10). |
| BD-511 | Per-block formula lacks ineligible input results, cut-time versus sale-time distinction and capitalized election cases. | Exact KA-ACCT-1…2, accepted/twice-spent cut cases, signed corrections and basis residual 101. Additional refusals 129, 508, 509, 513 (3). |
| BD-512 | Entity, Ownership, legal routing, lot formula, partial ownership, 319 and numeric oracle absent. | Demand KA-ACCT-5, retained legal records and full controlled elimination with opening reversal, plus 510/319/511/509, e2e/acct_eliminate.sh (2). |
| BD-513 | No negative election/holding or retained-versus-outright date cases. | Run independent KA-ACCT-1…4 exact/display outcomes with negatives 508/509/513, effective-dated fixture inputs (3). |
| BD-514 | Volume identity in the bead drops transfers/acquisitions/dispositions and the price×volume interaction undefined. | Use §14 identity by reference and separately test price interaction and liquidation split, residual 711 (10). |
| BD-515 | Unqualified cancellation of harvest cash against inventory decline creates wrong gain/cash for different values. | Exact bridge rules and equal/unequal-basis fixtures plus missing-version 512 (10). |
| BD-516 | Thresholds listed but denominators missing and trim-versus-flag unclear. | Nine claims with comparable bases, Indeterminate on unsupported denominators, 198 for a flagged item presented as recurring (10). |
| BD-517 | Joint power silently assumes independent arms. | Keep all arm counts and declare independence or union-bound proof. Retain one alias record, enforce 198 across each class (10). |
| BD-518 | Title says §26.6 while consumer logic named in §26.9; preflight lint and all-nine checks may duplicate. | Use §26.9 as sole lint home, fixed subset crosswalk and one evaluator, repeatable 198 fixture (10; P3B). |
| BD-520 | Acquisition reference-class refusal not numbered, allocation/money forwarding not witnessed, legacy risk partly unspecified. | P3B assigns named guard outcome, fixture compares allocation to price exactly, distinguishes immature basis, and requires retained exposure/indemnity evidence by §23 provenance. |
| BD-521 | Transfer of obligations assumes authority and positive instrument automatically. | P3B ties transition to §23 versioned requirement and retained rights, otherwise hold 413/412 as applicable; test rollback tax 509 condition. |
| BD-522 | Known G-QOE link present; feasible-program refusal and supported objective denominators live outside this chunk. | P3B owns feasibility and its code. Include §25.3 same-basis trailing test with a stale-data Indeterminate path and no recurring score (10). |
| BD-529 | M4 exit can look green with unresolved lookup or unsupported tax classification. | Require pin-positive Real lookup for FA-01 release, explicit documented fallback on a kill, and only compare rank when all required tax dependencies admitted. Keep Unknown exposure visible (1–4). |

### Proposed priority bead acceptance text

- **BD-504.** `e2e/fa_slots.sh` replays the §25.4 logical and FA wire-key golden, two imported OIDs, signed request tamper (505), and a single durable Sent winner. The pre-Sent timeout retains phase (504). The post-publication lost reply holds Unknown (506) until read-only matching lookup attaches the original entry and certificate. Missing or conflicting proof retains 506 and performs zero redispatches. Stub acceptance leaves OPEN-ACCT-4 open; Real release requires the positive lookup on FF-FA-00.
- **BD-512.** `e2e/acct_eliminate.sh` routes the documented standing sale to REIT and delivered-log sale to TRS. KA-ACCT-5 leaves separate legal books and eliminates $45,000, then $15,000 with a $30,000 release and zero downstream NCI adjustment (DERIVATION, `r3_p3c_numbers.py`). It checks the limited §857 arithmetic and records 510 without a graph, 319 without comparable evidence or authority, 511 without the required workpaper, and 509 for unsupported statutory classification outside Sim.

## Items for other parts

- **P2 and P5A.** Put shared DTO IDs (`EventId`, `RequirementId`, slot/authority refs where they cross), `PlanLineStaleNotice` and the dimensionless exact-ratio primitives in their lower-layer homes. P2 owns `Digest32`, `Ratio`, `DecayLaw` and `ExactQty`. Reconcile their incomplete fields under the carry-forward; no K → E/A back-edge. Record the M2 rights compatibility projection and defer `fforest-carbon` until M3. Align the M4 crate atlas with the pack and its bridge. Adopt the compact FA wire key because pinned FA enforces its byte cap.
- **P3A and P3B.** Use P3A’s exact §14 volume roll-forward and depletion's dated realized-cut feed. P3B owns the recognition-event DTO, dated disposal route, capitalization/acquisition split, FFO/AFFO basis and §26.9's one QoE lint. Keep §22 compatibility DTOs common to §20 and carbon; §20 owns the NPV calculation. Add clause-level outcomes for BD-191/370/372/518/520–522.
- **P4.** Put the stale-notice unit epoch check within the fenced dispatch claim and use the same platform occurrence and reservation authority for FA handoff, including agent role refusal, stale epoch and already-dispatched reconciliation. Use the existing sealed-truth refusal for attempts to open both carbon arms and keep protected outputs in the sealer. Register the bridge service key scope and define authorized rotation separate from HumanAct signatures. Keep G-COI-RPT and 319 canonical in P4.
- **P5A §34.2–§34.4.** Update FF-FA-00 pin cases for a signed forestry intent versus compiled FA JSON, native Workpaper certification, compact idempotency keys, each typed no-publication result, and read-only lookup. Replace blanket Unknown in bridge case 12 with phase-specific outcomes. Review positive lookup and an admitted adjustment path on named builds; until then the release stays held. Align App. H FMT-FAKEY-1 and FMT-FAINTENT-1 descriptions and App. I 513. Count native CAD translation separately. A read-only local source check is not an FA runtime test.
- **P5B/P7/lead.** Carry the rows below into the central registers and align §36 gate aliases and denominator labels. Route the CAR formula and independent oracle admission to M3 as explicit pending work. Add dependency BD-506 → BD-504 and keep §42 cells under their stated length. BD-389 and BD-499 were additionally spot-checked as closure consumers. A pending gate stays Pending in milestone reporting. Use staged admission for unverified tax, hazard fitting, the carbon renderer and unsupported consolidation cases.

| Register ID | Copy-ready question and default | Owner section |
|---|---|---|
| OPEN-RISK-7 | Fitted hazard, damage and contrast cards plus held-out CI contract. Default declared Assumed generator and registered literature/elicited modifiers (M2/M3). | §21.10 |
| OPEN-RISK-8 | CVaR materiality by fixture. Default Pending and retain dependence families (M3). | §21.10 |
| OPEN-CARB-5 | Paired-difference variance/interval admission and production budget. Default Pending (M3). | §22.9 |
| OPEN-FIELD-3 | Priors, covariance, origin likelihoods and audited alarm support. Default hold split (104) and alarm Indeterminate (M3). | §24.7 |
| OPEN-ACCT-6 | Keyed reversal and adjusting contract at the admitted FA pin. Default hold correction (508) with original receipts intact (M4). | §25.7 |
| FFOREST-REF-513 | ForestryTaxInputIneligible, exit 3, null fix command and hint to supply eligible event, dated evidence and matching quantity basis. | §25.5 |

## Verification

- DERIVATION and repeatable known answers use `python3 -I $BUILD_SSD/tmp/r3-cod-p3c/r3_p3c_numbers.py` with the standard library. The proposed fixture and test paths describe future implementation work.
- `python3 -I $BUILD_SSD/tmp/r3-cod-p3c/check_review.py` verifies every removal at the original line, replays each independent patch against the extract and checks net byte totals. The combined diff passed `git apply --check`. The existing plan register generation, assembler and xref checks reported zero problems. A scratch preview with the proposed body and its six new register rows also reported zero register and xref problems. This preview does not represent an applied integration.
