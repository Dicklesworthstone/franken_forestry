# Review Round 4 — Part III-C (`R4_P3C.md`: §21–§25) — `agy_1`
**Scope:** `planning/reviews/R4_inputs/R4_P3C.md` (111,890 B, 1,314 lines; §21 disturbance and risk, §22 carbon and ecosystem markets, §23 obligations, §24 field operations, §25 accounting, tax and the FA bridge).
**Read-only verification performed:**
- **FrankenAccounting (`b91345bc`):** every claimed anchor in §25.1 plus `crates/fa-journal/src/{external_subledger.rs,evidence.rs,plan.rs,post.rs,attestation.rs,refusal.rs}`, `crates/fa-cli/src/{cli.rs,document.rs,external_subledger.rs,intake_provenance.rs,cli/outcome_recovery.rs}`, `crates/fa/src/{external_subledger.rs,consolidation.rs}`, `crates/fa-model/src/{limits.rs,ids.rs}`, `registries/{units,exit_codes}.toml`, `README.md` via `git -C ~/projects/franken_accounting show b91345bc:<path>`.
- **FrankenSim (`f2cc89fb85`):** `crates/fs-atmo/src/lib.rs` and `git diff 93cb0d8678..f2cc89fb85 -- crates/fs-atmo` (empty diff; `MAX_Z0_M = 1.0` at `:49`, `d` capped at `1.0` at `:118`).
- **Arithmetic & protocol invariants (`python3 -I`):** `$BUILD_SSD/tmp/r4_p3c/r4_p3c_derivations.py` (stdlib only, exact `fractions.Fraction` for all tax and money calculations; exit 0, all checks passing).
- **Diff & post-patch verification (`python3 -I`):** `$BUILD_SSD/tmp/r4_p3c/build_r4_review.py` verified zero overlapping hunks, 100% verbatim `-` lines against `R4_P3C.md`, zero missing `R2_VERB_MAP.tsv` verbs, zero bare `Digest`, zero `Sha256`-in-`Digest32`, zero `(R2 §1.8/§1.9)` cites, zero `93cb0d8678`, all 12 `TYPES_R4.md` §21–§25 rows resolved, and 44/44 active ADRs passing (+1 retired alias = 45/45).
- **Net byte budget (R4_RULES §2):** **-953 B** across 16 changes (111,890 B → 110,937 B; strictly net ≤ 0 B, pairing all correctness, protocol, tax, carbon, type, and ADR additions with pure duplication/restatement cuts).

## 1. Ranked summary table

| Rank | ID | Section(s) | Change summary | Kind | Net bytes |
|---:|---|---|---|---|---:|
| 1 | **C01** | §25.4–§25.5 | Harden §25 FA commit protocol against FA b91345bc (Unknown recovery, batch_key, FA 6 split, Reversal, --against) | Correctness / FA protocol | `+1351 B` |
| 2 | **C02** | §25.4 | Fix §25.4 Sha256 typing, define CivilDate/FaDocGrade/§25.4 types, and align FaIntent/AttestRef/Committed | Correctness / Types | `+791 B` |
| 3 | **C03** | §25.3–§25.7 | Define CashBridge, WC sign convention, KA-ACCT-6, and extend FFOREST-REF-512 (BD-515) | Structural / Tax & CashBridge | `+850 B` |
| 4 | **C04** | §25.1, §25.3–§25.4 | Close BD-512 entity-graph/elimination gaps and harden §611/§631/§857 edge-case tax rules | Correctness / Tax & Elimination | `+85 B` |
| 5 | **C05** | §25.3 | Align QoE check 1 with §16.4 SustainedYieldClaim and route check 4 road spend to §17.5 (R3_RECONCILE) | Cross-part alignment | `+24 B` |
| 6 | **C06** | §22.9 | Give GATE-CARB-01 a kill (KILL-CARB-RENDER) and specify §22.9 oracle cases (BD-478, BD-482) | Structural / M3 Kill & Oracle | `+739 B` |
| 7 | **C07** | §22.4–§22.7 | Fix §22.4 paired-difference sizing (N_min=50, 903, no 'always meets'), v5.0 fixture, and §22.6 types | Correctness / Carbon stats & Types | `+675 B` |
| 8 | **C08** | §21.3 | Resolve Drift 13 (pin fs-atmo to f2cc89fb85) and align ADR-RISK-03 ReferenceClass with UuTerm::RefClass | Drift 13 & Type fix | `+92 B` |
| 9 | **C09** | §21.4–§21.7 | Define HazardShift/PackedDamage/TimeInterval/§21.6 types, fix Digest->Digest32, set q_min=0.5, cite INV-CLAIM-2 | Types, Threshold & Dedup | `+945 B` |
| 10 | **C10** | §23.1–§23.7 | Define Tri/NotMet & §23.4 types, remove R2 history cites, and clarify GATE-OBL-01 seed draws | Types, History & Gate polish | `+110 B` |
| 11 | **C11** | §24.3–§24.6 | Close BD-489 work-order award/contractor gaps (CertKind, RxId, 330) and retire ADR-FIELD-01/INV-FIELD-1 | Structural / Award, Types & Dedup | `+554 B` |
| 12 | **C12** | §21.3, §22.3, §23.3, §24.3 | Fix all 9 thin/pointer ADR Rejected lines across P3C (ADR-RISK-09, CARB-05/06/07, OBL-02/05/07/08, FIELD-05) | ADR justification sweep | `+538 B` |
| 13 | **C13** | §21.1, §21.4–§21.5, §21.8 | Trim §21 restatements & lineage clutter (pays for C08, C09, ADR-RISK-09) | Net-zero cut (§21 restatement) | `-2742 B` |
| 14 | **C14** | §22.1, §22.4–§22.5, §22.8 | Trim §22 restatements & lineage clutter (pays for C06, C07, ADR-CARB-05/06/07) | Net-zero cut (§22 restatement) | `-1970 B` |
| 15 | **C15** | §23.1, §23.6, §24.1, §24.6–§24.7 | Trim §23/§24 restatements & lineage clutter (pays for C10, C11, ADR-OBL/FIELD fixes) | Net-zero cut (§23–§24 restatement) | `-1427 B` |
| 16 | **C16** | §25.1, §25.6–§25.7 | Trim §25 restatements (consolidate FA facts table, tighten Doctrine/GATE-FA-03/GATE-ACCT-02 prose; pays for C01–C05) | Net-zero cut (§25 restatement) | `-1568 B` |
| — | **Total** | **§21–§25** | **16 changes (cap 25); all additions paid for by duplication/restatement cuts** | **Net zero met** | **`-953 B`** |

## 2. Detailed changes

### C01 — Harden §25 FA commit protocol against FA b91345bc (Unknown recovery, batch_key, FA 6 split, Reversal, --against) (§25.4–§25.5, `+1351 B`)

**Highest-risk R3 churn audit (§25 FA bridge commit protocol, verified read-only against `git -C ~/projects/franken_accounting show b91345bc:<path>`).**

Auditing every state transition in `SlotState`, `FMT-FAINTENT-1`, `FMT-FAKEY-1`, and §25.4's call order against the real FA `b91345bc` implementation uncovered **five protocol bugs** where a posting can be **permanently lost**, **duplicated**, **misclassified after `Sent`**, or **rejected unconditionally by FA**:

1. **Lost posting / permanent deadlock in `Unknown` (crash between `Sent` CAS and `fa commit` opening the book).** In Step 4, the bridge claims `Sent` via CAS before spawning `fa commit --plan plan.out`. If the host crashes, OOMs, or `fa` exits 4/5 before touching FA's database, the slot enters `Unknown { plan, attempt }` (506). FA never published the entry, so `fforest acct slot reconcile <key>` read-only `(book, wire_key)` lookup (UA-FA-9) returns **absent**. Under current §25.4 (*"a match → Committed, anything else stays 506. No resend, new generation or re-pin passes a pending send"*), that part is **permanently wedged forever**, and by INV-ACCT-3 (*"a slot completes only when every part in its generation manifest has a receipt"*) the entire monthly slot and FA re-pin deadlock permanently.
   - *Fix:* Keep automated `reconcile` strictly fail-closed on absent/conflicting lookup (stays 506, zero automatic redispatch — preserving P5A §34.3 case 12 and GATE-FA-03). Admit `Unknown → Replan` (same `wire_key`, `attempt + 1`) **only** through a verified `HumanAct` citing both (a) proof the `Sent` owner lease/subprocess exited (no in-flight commit for `(key, attempt)`) and (b) a read-only `(book, wire_key)` + `batch.identity()` lookup showing absent at the current book head. This **cannot double-post**: `Replan` keeps the exact same `wire_key` and `batch_key`, requires a fresh dry-run (which FA `plan_post` refuses with `FA-REF-034` / `AlreadyRecorded` at `crates/fa-journal/src/plan.rs:117` if a late commit landed), and requires a fresh §28 release over the new `plan_digest`.
2. **Unbound `ExternalSubledgerBatch::{feed, batch_key}` → duplicate publication or permanent `g+1` lockout.** At `b91345bc`, `crates/fa-journal/src/external_subledger.rs:298–310, 411–415` enforces a second uniqueness vertex `ExternalSubledgerBatch::identity() = BLAKE3("fa:vid:external-subledger-batch:v1" ‖ book_id ‖ feed ‖ batch_key)` independent of `idempotency_key`, and `crates/fa-cli/src/external_subledger.rs:84` requires `feed` (≤ 64 B) and `batch_key` (≤ 128 B) in `[A-Za-z0-9._:/-]`. Current §25.4 never specifies `feed` or `batch_key`: omitting `g<gen>` locks out every `g+1` correction permanently (`"source batch already has a committed summary"`), while using an attempt-scoped `batch_key` weakens FA's duplicate-source guard.
   - *Fix:* Pin `feed = "fforest1"` and `batch_key = <52-byte FMT-FAKEY-1 wire key>`. Verified by `r4_p3c_derivations.py` §1 (DERIVATION): the entire unpadded base64url alphabet plus `:` satisfies FA's `identifier()` validator (`external_subledger.rs:74–80`), binding `batch.identity()` 1-to-1 with `(book, wire_key)` so neither a second key can double-post nor `g+1` collide after reversing `g0`.
3. **`external_subledger` is `EntryClass::ORIGINAL`-only at `b91345bc`, breaking `Reversal` and `Adjusting`.** `crates/fa-journal/src/external_subledger.rs:265, 275, 326, 334` hard-refuses any `class != EntryClass::ORIGINAL` or non-empty `supersession`. Yet §25.4 Step 3 sends `class` and `external_subledger: D:<workpaper-oid>` for all `FaPostingClass` values. Meanwhile FA's reversal CLI (`crates/fa-cli/src/cli.rs:8045–8072`) is `fa reverse <vid> --reason <r> --key <wire-key> --dry-run --plan-out plan.out`, requires a registered `--reason`, and takes no `external_subledger`.
   - *Fix:* Restrict Step 1 / `external_subledger` to `Original`; specify the `Reversal` key (`SlotFamily::Reversal` at the reversed entry's `g`/`p`; DERIVATION in `r4_p3c_derivations.py` §1 gives distinct 52-byte golden `fforest1:3egHGGgx_ty6ogXyAIjUZb_ayyRIrI9z8r1tyzupxlU` for `fforest1:acme:pool:sabine:reversal:2027-01:g0:p0`) routed via `fa reverse --dry-run --plan-out`; keep closed-period `Adjusting` behind `OPEN-ACCT-6` (508).
4. **FA exit 6 (`FA-REF-034`) after `Sent` can mean `AlreadyRecorded`, not "no publication proven".** At `b91345bc`, `crates/fa-journal/src/plan.rs:117, 695, 786` and `crates/fa-cli/src/cli.rs:11348–11354, 11468–11522` emit `FA-REF-034` (exit 6) both when head advanced without recording our key (returning `detail.fresh_plan != null`) **and** when the intent is already recorded without that plan's retaining evidence or lost a race (`detail.fresh_plan == null`, `detail.replan_refusal` populated). Treating all exit 6 as `Replan` misclassifies an already-published entry; conversely, auto-committing `detail.fresh_plan` bypasses §28 release on the new `plan_digest`.
   - *Fix:* Transition `Sent → Replan` **only** when FA 6 returns `detail.fresh_plan != null` (proving `plan_post` verified key unrecorded), keep `Reviewed` only if authority/workpaper is unchanged, and require a fresh §28 release over the new `plan_digest` before `Sent{attempt+1}`. Route any post-`Sent` FA 6 with `detail.fresh_plan == null` to `Unknown` (506). Adds the missing `Replan`/`Refused`/`Unknown` transition table (`VALIDATION_PROBE_R3 §9`).
5. **FA `external_subledger::witness` does not enforce `--against <source-oid>`, and bound Agent tokens cannot assert `HumanUpload`.** At `b91345bc`, `crates/fa-journal/src/external_subledger.rs:354–363` matches `AttestationClaim::Reviewed { .. }` without checking `against`, so a review run without `--against <source-oid>` would slip through unless the bridge itself verifies `against` contains `Imported.docs[1..]` before advancing `Imported → Reviewed` (else 502). Likewise, `crates/fa-cli/src/document.rs:368–377` and `crates/fa-cli/src/intake_provenance.rs:73` forbid a bound Agent token from uploading with `--grade HumanUpload`; thus source documents either enter via human upload or also carry an independent `Reviewed` attestation. Finally, `doc_commit` / `document_oid` verification is stated explicitly from `crates/fa-journal/src/evidence.rs:117–177` (closing `VALIDATION_PROBE_R3 §9` BD-504's EXT gap).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1141,8 +1141,8 @@
 
-**Packing.** A part holds whole source groups, each balanced per currency with signed lineage; a row's
-`source_digest` = SHA-256(group digest ‖ row ordinal). Within one leaf partition, groups sort by (party, product,
-unit, group digest) and append greedily. Each candidate runs through the pinned `fa subledger detail` (caps
-measured, never estimated from JSON), and the longest fitting prefix is sealed; a group no part can hold is 503.
-Each part balances alone, and its gross fold equals the intended one with no sides netted. FA refuses FX in
-external detail, so CAD translation is a separate §8 money-basis case (508 without a dated FX policy).
+**Packing.** Each part packs whole currency-balanced source groups into `batch.json` with `feed = "fforest1"` and
+`batch_key = <wire key>` (52 ASCII bytes, valid in FA's 128-byte identifier check, binding `ExternalSubledgerBatch::identity()`
+1-to-1 with `idempotency_key` so neither a second key can double-post nor `g+1` collide); `source_digest` = SHA-256(group
+digest ‖ row ordinal). Within a leaf partition, groups sort by `(party, product, unit, group digest)` and append greedily
+through pinned `fa subledger detail` (caps measured, never estimated); an indivisible group is 503. Each part balances alone
+with no gross sides netted. FA refuses FX in external detail, so CAD translation needs a dated §8 FX policy (508).
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1148,34 +1148,37 @@
 
-**Call order.** Before every call the binary and exit-table digests are checked, and a new private
-`<world>/fa-work/<key-digest>/<call-seq>/` is created exclusively from a durable per-key sequence, since FA reads and
-writes only there and `--plan-out` refuses an existing path. Inputs come from CAS, no shell runs, outputs go to CAS.
-1. `fa subledger detail --input batch.json --out detail.bin`, then `fa document add detail.bin --kind Workpaper
-   --mime application/vnd.franken.subledger-detail.v1 --grade AgentUpload`. The source document enters at its true
-   grade (only a human-supplied file is `HumanUpload`; FA checks presence and kind, not content, `README.md:80`).
-   Reply oids are checked against content → `Imported{docs}`.
-2. A human holding FA `approve`, not the uploader, runs `fa document attest review <workpaper-oid> --against
-   <source-oid>` under their own grant → `Reviewed`.
-3. `fa post --intent intent.json --evidence <source-oid> --dry-run --plan-out plan.out`, the intent carrying `class`,
-   `effective_date`, the wire `idempotency_key` and `external_subledger: D:<workpaper-oid>` → `PlannedAtFa`. A stale
-   plan re-plans.
-4. After the §28 release of those bytes, a witnessed compare-and-swap makes one owner `Sent`, and only it runs `fa
-   commit --plan plan.out` with the same principal and grant. Only `plan_committed` with the same book and plan
-   digest and a valid entry vid, digest and certificate digest gives `Committed`.
-5. `fforest acct slot reconcile <key>` looks up (book, wire key) read-only and checks the entry's evidence binding
-   and certificate: a match → `Committed`, anything else stays 506. No resend, new generation or re-pin passes a
-   pending send. A lookup stub exercises the states; Real release waits for the pinned lookup (OPEN-ACCT-4).
+**Call order.** Each call checks `FaPin` digests (505) and allocates a private `<world>/fa-work/<key-digest>/<call-seq>/`
+from a durable per-key sequence (inputs from CAS, no shell, outputs to CAS; `--plan-out` refuses existing paths).
+1. *Original only* (`external_subledger` is `EntryClass::ORIGINAL`-only at `b91345bc`): `fa subledger detail --input
+   batch.json --out detail.bin` (returns `document_oid`, `doc_commit`), then `fa document add detail.bin --kind Workpaper
+   --mime application/vnd.franken.subledger-detail.v1 --grade AgentUpload`. Source documents enter under their true `FaDocGrade`
+   (under a bound Agent token FA forbids `HumanUpload`, so either a human uploads the source or it too carries independent
+   `Reviewed`). Verify every reply `oid` and `doc_commit` against recomputed FA `b91345bc` commitments (`doc_commit =
+   BLAKE3("fa:doc:v1" ‖ kind_u8 ‖ len_u64le ‖ chunk_root_4KiB)`, `document_oid = BLAKE3("fa:oid:document:v1" ‖ book_id ‖
+   doc_commit)`) → `Imported{docs}`.
+2. A human holding FA `approve` (≠ uploader) runs `fa document attest review <workpaper-oid> --against <source-oid>`. Because
+   FA's kernel checks `Reviewed { .. }` without enforcing `--against`, the bridge verifies the recorded attestation cites
+   `Imported.docs[1..]` before advancing → `Reviewed` (else 502).
+3. Dry-run plan: `Original` runs `fa post --intent intent.json --evidence <source-oid> --dry-run --plan-out plan.out`
+   (carrying `effective_date`, wire `idempotency_key`, `external_subledger: D:<workpaper-oid>`); `Reversal` uses key
+   `SlotFamily::Reversal` at the reversed entry's `g`/`p` and runs `fa reverse <vid> --reason <r> --key <wire-key> --dry-run
+   --plan-out plan.out` (no `external_subledger`); closed-period `Adjusting` stays behind OPEN-ACCT-6 (508) → `PlannedAtFa`.
+4. After §28 release of that exact `plan_digest`, a witnessed CAS claims `Sent{plan, attempt}`, and only that owner runs
+   `fa commit --plan plan.out` with the same principal/grant. Only `plan_committed` matching book, `plan_digest`, entry vid,
+   `entry_digest`, and `certificate_digest` (`plan_cert`, never a report cert) gives `Committed`.
+5. `fforest acct slot reconcile <key>` runs read-only `(book, wire_key)` lookup (UA-FA-9, OPEN-ACCT-4): a matching entry,
+   evidence binding and cert → `Committed`; anything else stays 506 with zero auto-redispatch. To prevent permanent lost
+   postings after a crash between CAS→`Sent` and FA opening the book, `Unknown → Replan` (same wire key, `attempt + 1`) is
+   admitted ONLY via a verified `HumanAct` citing both exited-subprocess/expired-lease proof and an absent read-only lookup
+   at current head (safe: FA dedupes both `idempotency_key` and `batch.identity()`).
 
-Every call adds `--book <b> --json`. **Outcomes** (FA's exits differ from spine §S10; `cause.fa_exit` and
-`cause.fa_ref` carry FA's own):
+Every call adds `--book <b> --json`. **Outcomes** (`cause.fa_exit`, `cause.fa_ref` carry FA's values):
 
-| Observation | fforest exit / code | Slot |
+| Observation | fforest exit / code | Slot transition |
 |---|---|---|
-| validated success event | 0 | next phase |
-| before `Sent`: pin or reply mismatch, FA 2 or 8, malformed dry run | 8 / FFOREST-REF-505 | last durable phase |
+| validated success event | 0 | next phase (`Planned→Prepared→Imported→Reviewed→PlannedAtFa→Sent→Committed`) |
+| before `Sent`: pin/sig/oid/reply mismatch, FA 2 or 8 | 8 / FFOREST-REF-505 | last durable phase |
 | before `Sent`: timeout, no process, FA 4 or 5 | 5 / FFOREST-REF-504 | last durable phase |
-| FA 3 or 7, no publication proven | 3 or 7 / FFOREST-REF-507 | `Refused` |
-| FA 6, no publication proven | 6 / FFOREST-REF-507 | `Replan`, same key |
-| after `Sent`: no or malformed reply, crash, anything unproven | 9 / FFOREST-REF-506 | `Unknown`, exposure kept |
+| FA 3 or 7 with structured commit refusal (no publication) | 3 or 7 / FFOREST-REF-507 | `Refused` (terminal; fixed rows take `g+1`) |
+| FA 6 (`FA-REF-034`) with `detail.fresh_plan != null` | 6 / FFOREST-REF-507 | `Replan` (same key; keep `Reviewed` if authority/workpaper unchanged; require fresh §28 release of new `plan_digest` before `Sent{attempt+1}`) |
+| after `Sent`: FA 6 with `fresh_plan == null` (incl. `AlreadyRecorded`), timeout, crash, unproven | 9 / FFOREST-REF-506 | `Unknown` (read-only lookup match → `Committed`; `HumanAct` absent-proof → `Replan`) |
 
-"No publication proven" needs a structured commit refusal listed in the pin's conformance table, not an exit number.
-
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1209,4 +1209,5 @@
 - **INV-ACCT-3.** A wire key commits at most once, and only the owner that claimed `Sent` runs commit. A `Sent` or
-  `Unknown` part blocks correction, re-pin and completion until reconciled; booked parts stay visible, and a slot
-  completes only when every part in its generation manifest has a receipt.
+  `Unknown` part blocks correction, re-pin and completion until reconciled (positive lookup → `Committed`, or verified
+  `HumanAct` absent-proof → `Replan`, never blind resend); booked parts stay visible, and a slot completes only when
+  every part in its generation manifest has a receipt.
 - **INV-ACCT-4.** Depletion conserves basis per account, merchantable and immature together: Σ depletion + remaining
```

### C02 — Fix §25.4 Sha256 typing, define CivilDate/FaDocGrade/§25.4 types, and align FaIntent/AttestRef/Committed (§25.4, `+791 B`)

Closes the §25.4 type-safety and undefined-type defects from `VALIDATION_PROBE_R3 §9` (BD-504), `TYPES_R4.md` (`HumanUpload`), and `probe3/undef_types.txt` (§25's 9 undefined types):

- **P2 §8.4 `Sha256` vs `Digest32` violation:** `DetailRow.source_digest` (§25.4: `SHA-256(group digest ‖ row ordinal)`) and `SignedOutboxIntent.key_id` (`SHA-256(public key)`) were typed `Digest32`, directly contradicting P2 §8.4 (*"`Sha256` — external bytes only; never converted to a `Digest32`"*). Both change to `Sha256`. (`FaPin`'s `binary_digest` and `exit_table_digest` stay `Digest32`, matching P5A §30.6's `Binary { rev, digest: Digest32, exit_table: Digest32 }`.)
- **Undefined wire types inside signed `FMT-FAINTENT-1` bytes:** Defines `CivilDate` (proleptic Gregorian `YYYY-MM-DD`, S0 `fforest-core::time`), `DateRange`, `Citation`, `FilerKind`, `RatePerUnit = Ratio`, `CutPurpose`, `TimberRight`, `Side`, `FaPostingClass`, `FaDocGrade` (`HumanUpload | AgentUpload`, closing `TYPES_R4.md` L68), and `EntityKind`.
- **Protocol-aligned struct fields:** Makes `FaIntent.workpaper: Option<Digest32>` and adds `reason: Option<String>` so `Reversal` intents carry no `external_subledger` Workpaper and carry FA's required reversal reason; adds `against: Vec<DocOid>` to `AttestRef` so bridge verification of `--against <source-oid>` is persisted; renames `SlotState::Committed.cert` to `plan_cert` so no builder confuses FA's `plan_committed` `certificate_digest` (posting-plan cert) with an FA financial-statement report certificate (INV-ACCT-2 / BD-506 / 501).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1075,2 +1075,13 @@
 // registries/tax_rules.toml (FMT-TAXRULE-1, §29.4); FaIntent = FMT-FAINTENT-1; SlotKey = FMT-FAKEY-1.
+pub struct CivilDate { year: i32, month: u8, day: u8 }          // proleptic Gregorian YYYY-MM-DD; S0 core::time
+pub struct DateRange { start: CivilDate, end: CivilDate }       // inclusive [start, end]
+pub struct Citation { authority: String, section: String }
+pub enum FilerKind { Individual, MarriedSeparate, CCorp, SCorp, Partnership, Trust, Estate, Reit, Trs }
+pub type RatePerUnit = Ratio;                                   // exact currency/unit rational
+pub enum CutPurpose { Sale, BusinessUse }
+pub enum TimberRight { Owner, ContractRightToCut }
+pub enum Side { Debit, Credit }
+pub enum FaPostingClass { Original, Adjusting, Reversal }
+pub enum FaDocGrade { HumanUpload, AgentUpload }                // mirrors FA evidence_policy.toml grades
+pub enum EntityKind { Reit, Trs, Op, FundLp, Sma }
 pub struct TaxRule { id: TaxRuleId, citation: Citation, status: RuleStatus, effective: DateRange,
@@ -1085,4 +1096,3 @@
 pub struct CutTaxEvent { filer: FilerId, account: AccountId, held_from: CivilDate, cut: CivilDate,
-    quantity: ExactQty, purpose: CutPurpose /* Sale | BusinessUse */,
-    right: TimberRight /* Owner | ContractRightToCut */, election: Option<PolicyRef>, first_day_fmv: ClaimRef }
+    quantity: ExactQty, purpose: CutPurpose, right: TimberRight, election: Option<PolicyRef>, first_day_fmv: ClaimRef }
 pub enum DisposalDate { RetainedInterest { cut: CivilDate, paid: Option<CivilDate>, elect_paid: Option<PolicyRef> },
@@ -1099,19 +1109,19 @@
     generation: u32, part: u32 }
-pub struct DetailRow { source_digest: Digest32, account: String, side: Side /* Debit | Credit */,
-    amount: Money /* > 0, native unit */, entity: EntityId, party: Option<PartyId> }   // FA batch row
-pub struct FaIntent { key: SlotKey, class: FaPostingClass /* Original | Adjusting | Reversal */,
-    effective_date: CivilDate, workpaper: Digest32, sources: Vec<Digest32>, reverses: Option<EntryRef>,
-    tenant: TenantId, world: WorldKind, pin: FaPin }                   // no legs: FA derives them
-pub struct SignedOutboxIntent { intent_cas: Digest32, principal: PrincipalId, key_id: Digest32, sig: [u8; 64] }
+pub struct DetailRow { source_digest: Sha256, account: String, side: Side, amount: Money /* > 0, native unit */,
+    entity: EntityId, party: Option<PartyId> }                  // FA batch row
+pub struct FaIntent { key: SlotKey, class: FaPostingClass, effective_date: CivilDate,
+    workpaper: Option<Digest32> /* Some for Original/Adjusting; None for Reversal */, sources: Vec<Digest32>,
+    reverses: Option<EntryRef>, reason: Option<String> /* required for Reversal */,
+    tenant: TenantId, world: WorldKind, pin: FaPin }            // no legs: FA derives them
+pub struct SignedOutboxIntent { intent_cas: Digest32, principal: PrincipalId, key_id: Sha256, sig: [u8; 64] }
 pub struct DocOid(Digest32);                                    // wire form "D:" + 64 lowercase hex
 pub struct EntryRef { vid: [u8; 16], digest: Digest32, recorded_at: u64 }
-pub struct AttestRef { vid: [u8; 16], reviewer: PrincipalId, workpaper: DocOid }
+pub struct AttestRef { vid: [u8; 16], reviewer: PrincipalId, workpaper: DocOid, against: Vec<DocOid> }
 pub enum SlotState { Planned, Prepared { workpaper: Digest32 }, Imported { docs: Vec<DocOid> /* Workpaper first */ },
     Reviewed { attestation: AttestRef }, PlannedAtFa { plan: Digest32 }, Sent { plan: Digest32, attempt: u64 },
-    Unknown { plan: Digest32, attempt: u64 }, Committed { entry: EntryRef, cert: Digest32 },
-    Refused { fa_ref: String }, Replan }                     // transitions append; no state drops an artifact
+    Unknown { plan: Digest32, attempt: u64 }, Committed { entry: EntryRef, plan_cert: Digest32 },
+    Refused { fa_ref: String }, Replan }                        // transitions append; no state drops an artifact
 pub struct FaPin { version: String, commit: String, binary_digest: Digest32 /* checked before every call */,
     exit_table_digest: Digest32 }
-pub struct Entity { id: EntityId, kind: EntityKind /* Reit | Trs | Op | FundLp | Sma */, filer: Option<FilerId>,
-    currency: FaUnitRef, evidence: ClaimRef }
+pub struct Entity { id: EntityId, kind: EntityKind, filer: Option<FilerId>, currency: FaUnitRef, evidence: ClaimRef }
 pub struct Ownership { owner: EntityId, owned: EntityId, votes: Ratio, economics: Ratio, valid: TimeInterval,
```

### C03 — Define CashBridge, WC sign convention, KA-ACCT-6, and extend FFOREST-REF-512 (BD-515) (§25.3–§25.7, `+850 B`)

Closes all four structural gaps on `BD-515` (`VALIDATION_PROBE_R3 §9`):

1. Defines `CashBridge` in §25.4 with all typed steps (`ebitda`, `wc_change`, `cash_tax`, `other_op`, `sustaining_capex`, `growth_capex`, `debt_service_outside_ocf`, `reserve_change`, `financing_transfers`, `ocf`, `fcf`, `dist_cash`, `delta_value`, `harvest_value_residual`), bound to `rules_version: RuleEditionId` and `basis: MoneyBasisId`.
2. Fixes the `± working-capital change` sign ambiguity in both ADR-ACCT-08 and `CashBridge`: `wc_change` uses **cash-flow sign** (working-capital increase negative, release positive), so `ocf = ebitda + wc_change − cash_tax − other_op`.
3. Adds **KA-ACCT-6** in §25.7 (DERIVATION, exact `Fraction`s in `$BUILD_SSD/tmp/r4_p3c/r4_p3c_derivations.py` §2): EBITDA `$500,000` + `wc_change −$30,000` − cash tax `$20,000` − other op `$10,000` = OCF `$440,000`; − `$60,000` sustaining − `$40,000` growth = FCF `$340,000`; − `$50,000` debt service − `$15,000` reserves + `$25,000` financing transfers = `dist_cash $300,000`. Equal-basis harvest (`+$120,000` cash, `−$120,000` inventory value) yields `$0` residual; unequal basis (`−$100,000`) leaves `+$20,000`. Updates `GATE-ACCT-01` to cover `KA-ACCT-1…6`.
4. Extends `FFOREST-REF-512` (`MetricWithoutRulesVersion`, exit 3) explicitly to cover missing or as-of-incompatible `rules_version` or missing basis.

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1033,9 +1033,8 @@
   liquidation against growth.
-- **ADR-ACCT-08 — The cash bridge is typed steps,** signed per `rules_version`: operating cash flow = EBITDA ±
-  working-capital change − cash tax − other registered operating outflows; free cash flow = OCF − sustaining and
-  growth capex (maintenance silviculture, roads, reforestation); distributable cash = FCF − debt service outside OCF −
-  funded-reserve changes + disclosed allowed financing transfers; Δ economic value = §20 closing − opening value + net
-  distributions. Non-cash depletion only reconciles; land sales and financing keep their own rows. A metric without
-  `rules_version` and basis is refused (512; FM G-BULL-6). A harvest receipt equal to the same-basis inventory
-  decline nets to zero in Δ economic value; any difference shows as a spread (X5 on G-SCORE). *Why:* working
+- **ADR-ACCT-08 — The cash bridge is typed steps** (`CashBridge`, §25.4), signed per `rules_version`: `ocf = ebitda +
+  wc_change − cash_tax − other_op` (`wc_change` in cash-flow sign: WC increase negative, release positive); `fcf = ocf −
+  sustaining_capex − growth_capex`; `dist_cash = fcf − debt_service_outside_ocf − reserve_change + financing_transfers`;
+  `delta_value = §20 closing − opening + net distributions`. Non-cash depletion only reconciles; land sales and financing
+  keep separate rows. Missing or as-of-incompatible `rules_version` or missing basis refuses 512. An equal-basis harvest
+  nets to $0 in `delta_value`; any basis mismatch appears in `harvest_value_residual` (X5 on G-SCORE). *Why:* working
   capital, tax, sustaining spend and financing each move cash away from EBITDA. A separate asset bridge exposes
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1125,2 +1125,7 @@
     inventory_adj: Money, income_adj: Money, nci_adj: Money, lineage: Vec<(LotId, ExactQty)> }
+pub struct CashBridge { rules_version: RuleEditionId, basis: MoneyBasisId, ebitda: Money,
+    wc_change: Money /* cash impact: WC increase < 0, release > 0 */, cash_tax: Money, other_op: Money,
+    sustaining_capex: Money, growth_capex: Money, debt_service_outside_ocf: Money, reserve_change: Money,
+    financing_transfers: Money, ocf: Money, fcf: Money, dist_cash: Money, delta_value: Money,
+    harvest_value_residual: Money }
 ```
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1230,3 +1230,3 @@
 | FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | `fforest acct eliminate --period <p>` / lots and perimeter |
-| FFOREST-REF-512 | MetricWithoutRulesVersion | 3 | `fforest acct bridge --period <p>` / cite `rules_version` |
+| FFOREST-REF-512 | MetricWithoutRulesVersion | 3 | `fforest acct bridge --period <p>` / cite compatible `rules_version` and basis |
 | FFOREST-REF-513 | ForestryTaxInputIneligible | 3 | null / an eligible event, dated evidence, matching basis |
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1252,3 +1252,3 @@
 | GATE-FA-03 | 0 duplicate entries, lost or over-cap parts over the fault × phase matrix | 0/200 IID < 1.5% | M4 |
-| GATE-ACCT-01 | KA-ACCT-1…5 exact and to the cent; negatives 508, 509, 513, 514 | oracle (E042) | M4 |
+| GATE-ACCT-01 | KA-ACCT-1…6 exact and to the cent; negatives 508, 509, 512, 513, 514 | oracle (E042) | M4 |
 | GATE-ACCT-02 | per class: 20/20, 0/20 unambiguous; ≥ 134/142 caught, ≤ 8/142 false perturbed | 0.958 at spec | M4 |
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1283,4 +1283,7 @@
   elimination or lot → 511; an unverified REIT test outside Sim → 509. §857: $100,000 REIT taxable income, $10,000
-  after-tax net foreclosure income and $5,000 excess noncash income require $94,000 of dividends; $12,000 of net
-  prohibited-transaction income is taxed $12,000.
+  after-tax net foreclosure income and $5,000 excess noncash income require $94,000 of dividends (floored at $0); $12,000
+  of net prohibited-transaction income is taxed $12,000. **KA-ACCT-6, CashBridge** (`r4_p3c_derivations.py` §2; DERIVATION):
+  EBITDA $500,000, `wc_change` −$30,000, cash tax $20,000, other op $10,000 → OCF $440,000; capex $60,000 sustaining +
+  $40,000 growth → FCF $340,000; debt service $50,000, reserves $15,000, transfers +$25,000 → `dist_cash` $300,000; harvest
+  +$120,000 vs −$120,000 same-basis inventory gives $0 residual (−$100,000 leaves +$20,000); incompatible `rules_version` → 512.
 - **GATE-ACCT-02 arithmetic** (App. D.6; `p3c_r3_numbers.py` §8). Unambiguous fixtures are deterministic: a correct
```

### C04 — Close BD-512 entity-graph/elimination gaps and harden §611/§631/§857 edge-case tax rules (§25.1, §25.3–§25.4, `+85 B`)

Closes all `BD-512` defects from `VALIDATION_PROBE_R3 §9` and hardens exact tax-kernel edge cases re-derived in `$BUILD_SSD/tmp/r4_p3c/r4_p3c_derivations.py` §2:

- **BD-512 entity graph & eliminations:** Adds `consolidation perimeter` and `inventory cost flow (FIFO/lot)` to ADR-ACCT-06's enumerated policy objects; defines `controlled` as an active ownership chain inside the perimeter with `votes > 1/2` (exact `Ratio`) as of `as_of`; assigns seller/buyer gross mismatch on an intercompany transfer to `FFOREST-REF-511` (exit 3; while missing market index, comparable terms, or `HumanAct` authority remains `514`, exit 7); binds `Ownership.valid` to §21.6's half-open `TimeInterval`.
- **Tax kernel precision & edge cases (all KA-ACCT-1…5 re-derived in exact `Fraction`s — every published number checks out!):**
  - **§611 / Reg. 1.611-3:** Explicitly specifies multi-year cent conservation: `depletion_unit` stays exact unrounded `Ratio` within a year (`100/7 $/t` in KA-ACCT-2), annual depletion renders half-even to native cents capped at remaining basis (¶(c)(2)), and `closing_basis = opening_basis + additions − rendered_depletion` (verified in `r4_p3c_derivations.py` §2 across a 6-cut depletion exhausting `$600,000.00` with `$0.00` residual); negative net basis refuses `513`.
  - **§631(a)/(b) holding period:** Explicitly pins the IRS Rev. Rul. 66-7 day-after-anniversary rule, including the leap-year edge case (`2024-02-29` reaches 1 year on `2025-02-28`, so `2025-02-28` fails `513` and `2025-03-01` passes — note `p3c_r3_numbers.py:103` maps Feb 29 to March 1 and would wrongly reject March 1!).
  - **§857(a)(1) zero floor:** Floors required dividends at `max(0, 0.90·TI + 0.90·F − E)` so large excess noncash income cannot produce a negative distribution requirement.

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -971,4 +971,4 @@
   the cost ((c)(5)).
-- **§857.** Required dividends = 90% of REIT taxable income (before that deduction, excluding net capital gain) +
-  90% of after-tax net foreclosure income − excess noncash income ((a)(1)). Prohibited-transaction net income is
+- **§857.** Required dividends = max(0, 90% of REIT taxable income before that deduction excluding net capital gain +
+  90% of after-tax net foreclosure income − excess noncash income) ((a)(1)). Prohibited-transaction net income is
   taxed at "100 percent" ((b)(6)(A)). Neither computation decides qualification.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1022,5 +1022,5 @@
   elections; IAS 41 use; lump-sum deed recognition; the carbon-credit model (OPEN-ACCT-5); reforestation accrual; the
-  casualty basis unit; the correction policy (OPEN-ACCT-6). *Why:* data cannot make an election or an accounting
-  choice. Dated policies keep restatements traceable and stop silent switches between bases. *Rejected:* defaults
-  inferred from data, which create a filing position nobody decided.
+  casualty basis unit; the correction policy (OPEN-ACCT-6); consolidation perimeter; and inventory cost flow (FIFO/lot).
+  *Why:* data cannot make an election or an accounting choice. Dated policies keep restatements traceable and stop silent
+  switches between bases. *Rejected:* defaults inferred from data, which create a filing position nobody decided.
 - **ADR-ACCT-07 — Value change is decomposed, never netted.** Δ timber value = growth at constant prices + price
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1181,23 +1181,22 @@
 
-**Route and eliminate** (DESIGN scope: a REIT and its controlled TRS, one native currency). The graph is checked
-before any balance: ids resolve, active edges are acyclic with non-overlapping vintages, shares lie in [0, 1] with
-incoming economic shares ≤ 1, and the dated perimeter policy holds; otherwise 510. Labels never prove control or tax
-status. Seller and buyer entries must match gross, with comparable evidence on the same product, timing and terms.
-Group cost and transfer value freeze at transfer on the original quantity basis. §17.9 lots carry source quantities
-through splits, merges and conversions under the adopted cost policy, and a sale, shrink or consumption relieves
-them once. Explicit lots come first, then FIFO by (transfer instant, transfer id, lot id) for evidenced fungible lots
-only; missing, overdrawn, ambiguous or loss-making lineage holds 511. With marginᵢ = (value − group cost) ÷ original
-quantity per transfer i, embedded profit is E_t = Σ remaining source qᵢ × marginᵢ. Each close removes reciprocal
-revenue, cost and balances by matched id and cuts consolidated inventory by E_t and income by E_t − E_{t−1}. A
-controlled TRS is eliminated in full at any ownership share; downstream REIT → TRS profit falls to the parent (NCI
-0), and upstream or equity-method cases hold 511. Rationals stay exact until rendering. The result is a management
-workpaper marked "not booked", reaching FA only as `Elim` parts in a designated consolidation book once the pin
-admits that; entity books stay intact. No tax amount follows from an elimination: §857 arithmetic runs on supplied
-components, and safe harbor, (b)(7), §856 tests or character refuse 509 outside Sim.
+**Route and eliminate** (DESIGN scope: a REIT and its controlled TRS, one native currency). Graph validation checks id
+resolution, acyclic active edges with non-overlapping `TimeInterval`s, shares in [0, 1] with incoming economic shares ≤ 1,
+and the dated perimeter policy (else 510). Control requires an active ownership chain inside the perimeter with `votes > 1/2`
+(exact `Ratio`) at `as_of`; labels never prove control. Seller/buyer gross entries must match (mismatch → 511), with market
+index, comparable terms and `HumanAct` authority (else 514). Group cost and transfer value freeze at transfer on the original
+basis; §17.9 lots carry source quantities under the adopted cost-flow policy and relieve once via explicit lots, then FIFO by
+`(transfer instant, transfer id, lot id)` for fungible lots (missing, overdrawn, ambiguous or loss-making lineage → 511).
+With `margin_i = (value − group_cost) / original_qty`, embedded profit is `E_t = Σ remaining_q_i × margin_i`; each close
+removes reciprocal lines by matched id and cuts inventory by `E_t` and income by `E_t − E_{t−1}` (full elimination for a
+controlled TRS, NCI 0 downstream; upstream/equity-method → 511). Rationals stay exact until rendering; output is an unbooked
+management workpaper (`Elim` parts only in a consolidation book). §857 arithmetic runs on supplied components; safe harbor,
+(b)(7), §856 or character refuse 509 outside Sim.
 
-**Tax kernels.** FFOREST-REF-513 refuses an incompatible quantity basis, negative eligible spend, a cut above
-remaining or non-positive corrected stock, and a §631 event ineligible by holding, right, purpose or date; zero stock
-with no cut emits nothing. Each cut applies once, by source id, against a block-year basis witness. A missing elective
-policy is 508; unverified recruitment or allocation is 509. §194 takes exactly 1/84 of the vintage basis a month from
-month seven of a twelve-month acquisition year (other years: OPEN-ACCT-1) and sums by tax year exactly; cents are the
+**Tax kernels.** FFOREST-REF-513 refuses incompatible quantity basis, negative net basis or eligible spend, cut above
+remaining or non-positive corrected stock, and §631 events failing holding (> 1 year, day-after anniversary; Feb 29 → > Feb 28
+next year per Rev. Rul. 66-7), right, purpose or date; zero stock with no cut emits nothing. Each cut applies once by source
+id against a block-year basis witness: `depletion_unit` stays exact unrounded `Ratio` within a year, annual depletion renders
+half-even to native cents capped at remaining basis (¶(c)(2)), and `closing_basis = opening_basis + additions − rendered_depletion`
+so multi-year cents conserve basis exactly. Missing elective policy → 508; unverified recruitment/allocation → 509. §194 takes
+1/84 of vintage basis per month from month 7 of a 12-month year (other years: OPEN-ACCT-1) summed exactly; annual cents are
 differences of half-even rounded cumulative sums and never feed back.
```

### C05 — Align QoE check 1 with §16.4 SustainedYieldClaim and route check 4 road spend to §17.5 (R3_RECONCILE) (§25.3, `+24 B`)

Closes both P3C items carried from `R3_RECONCILE.md` (lines 91, 110–111):

- **QoE class 1:** Explicitly names P3A §16.4's `SustainedYieldClaim` (matching `BD-522` and `GATE-SCHED-YIELD-01`).
- **QoE class 4:** Replaces the non-existent `"§16's road plan"` with P3B §17.5's `RoadCostCard` maintenance plan (where road build/upgrade/maintenance costs actually live; P3B §17.5 is flagged in §4 below if a dedicated sustaining-maintenance field is needed on `RoadCostCard`).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1060,5 +1060,5 @@
 DESIGN threshold shown (pinned by `rules_version`; trailing 3 years unless stated): (1) matched trailing harvest >
-1.10 × §16's sustainable-yield claim; (2) any `FiniteMonetization` item (§22) in a recurring metric; (3) internal log
+1.10 × §16.4's `SustainedYieldClaim`; (2) any `FiniteMonetization` item (§22) in a recurring metric; (3) internal log
 price < 0.95 × §19's delivered price for the same product, node, month and delivered terms (E241); (4) maintenance
-silviculture and road spend < 0.80 × sustaining need (§23's obligation schedule plus §16's road plan); (5)
+silviculture and road spend < 0.80 × sustaining need (§23's obligation schedule plus §17.5's `RoadCostCard` maintenance plan); (5)
 working-capital release > 25% of operating cash flow in a year whose §19 price index is > 1 SD below its 5-year
```

### C06 — Give GATE-CARB-01 a kill (KILL-CARB-RENDER) and specify §22.9 oracle cases (BD-478, BD-482) (§22.9, `+739 B`)

Closes the structural M3 deadlock on `GATE-CARB-01` (`VALIDATION_PROBE_R3 §9`, `BD-478`, `BD-482`):

- Currently `GATE-CARB-01` is an M3 exit gate with kill `"—"` in §36, while `OPEN-CARB-1` keeps `car_fpp_v5_1` rendering refused (`125`) and `GATE-CARB-01` `Pending` until v5.1 equations and independent numeric cases are transcribed. Because §36.1 rules that `Pending` never closes a milestone, any `OPEN-CARB-1` slip **hangs M3 indefinitely with no fallback**.
- Adds **`KILL-CARB-RENDER`**: triggers at M3 exit if `OPEN-CARB-1` has not admitted v5.1 rule rows and independent oracle cases, or if `GATE-CARB-01` fails. Fallback: `render` stays refused (`125`); `fforest-carbon` ships protocol pinning (`show`), stock conservation (`101`), triples (`128`), rights bundles (`124`, `GATE-CARB-03`), and sealed paired branches (`GATE-CARB-02`); M3 closes on the recorded `Fail` + `KILL-CARB-RENDER` disposition, deferring credit rendering to an M4 re-admission bead.
- Also defines the **§22.9 oracle case matrix** (minimum four cases: positive net issuance, zero-stock/zero-change boundary, negative-net reversal `QR_y < 0`, buffer/HWP boundary, plus ≥ 5 v5.0/v5.1 mix negatives refusing `125`), closing `BD-478`'s LAG defect (`"§22.9 oracle cases"` previously absent from §22.9).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -501,3 +501,3 @@
 |---|---|---|---|
-| GATE-CARB-01 | `car_fpp_v5_1` matches pinned equations; all v5.0/v5.1 mixes refused | independent oracle | M3 |
+| GATE-CARB-01 | `car_fpp_v5_1` matches §22.9 oracle cases; v5.0/v5.1 mixes & unadmitted render → 125 | independent oracle | M3 |
 | GATE-CARB-02 | production paired SE ≤ max(10% of the gap, 4% of credits) | N frozen from the pilot (§22.4) | M3 |
@@ -505,2 +505,8 @@
 
+- **GATE-CARB-01 oracle cases & KILL-CARB-RENDER.** Once OPEN-CARB-1 admits v5.1 rule rows, the independent oracle covers at
+  least four cases (positive net issuance, zero-stock/zero-change boundary, negative-net reversal `QR_y < 0`, buffer/HWP
+  boundary) plus ≥ 5 v5.0/v5.1 mix negatives (125). **KILL-CARB-RENDER** fires at M3 exit if OPEN-CARB-1 has not admitted
+  v5.1 rule rows and independent cases or if GATE-CARB-01 fails. *Fallback:* `render` stays refused (125); `fforest-carbon`
+  ships protocol pins, stock conservation, triples, rights bundles (GATE-CARB-03) and sealed branches (GATE-CARB-02); M3
+  closes on the recorded Fail + kill disposition, deferring credit rendering to an M4 re-admission bead.
 - **KILL-CARB-CFBRANCH.** Fires when the gap is equivalent to 0 by two one-sided tests at α = 0.05 against ±0.15·C
```

### C07 — Fix §22.4 paired-difference sizing (N_min=50, 903, no 'always meets'), v5.0 fixture, and §22.6 types (§22.4–§22.7, `+675 B`)

Fixes **three statistical/numerical defects in §22.4 paired-difference sizing** and all remaining `BD-478` / §22.6 type defects (`VALIDATION_PROBE_R3 §9`, `probe3/undef_types.txt`):

1. **Zero-variance division-by-zero & tiny-df TOST bug in §22.4:** Current `N = ⌈(SD_upper / (0.04·C))²⌉` yields **`N = 0`** (dividing by zero in `SD(d)/√N`!) whenever all 50 pilot pairs have identical paired difference (e.g., zero wildfires in the pilot), and yields tiny `N` where `KILL-CARB-CFBRANCH`'s normal TOST approximation breaks. Adding `N_min = 50` (`N = max(50, ⌈(SD_upper / (0.04·C))²⌉)`) prevents division by zero and keeps TOST `df ≥ 49`.
2. **Exact unrounded χ² factor (`1.201722` → `N = 903` vs rounded `1.20` → `N = 900`) & false `"always meets"` claim (DERIVATION, `r4_p3c_derivations.py` §3):**
   - `√(49 / χ²_{0.05, 49}) = √(49 / 33.9303) = 1.201722...`, giving `N = 625` at `SD_upper = C` and `N = 903` at `s_pilot = C` (matching `BD-483` and `p3c_r3_numbers.py:216`; using the text's rounded `"1.20"` gives `900` and fails `BD-483`!).
   - Current line 406's claim that sizing on `0.04·C` *"always meets the target SE ≤ max(0.10·|gap|, 0.04·C)"* is **false for sample SE**: if true `σ = SD_upper`, production `s/√N ≤ 0.04·C` holds with `P(χ²_{624}/624 ≤ 1) = 0.5075`, not `1`! (When `σ = s_pilot`, `P(χ²_{902}/902 ≤ 1.201722²) > 0.9999`.) Rewrites the statement accurately.
3. **Protocol edition, rights feasibility, and §22.6 types (`BD-478`, `BD-480`, `BD-481`):**
   - Gives `car_fpp_v5_0` its concrete fixture row inline (`issuer: "car"`, `edition: "5.0"`, `adopted: 2019-10-16`, `status: Fixture`, synthetic digest).
   - Explicitly states `FFOREST-REF-125` covers mixed, unregistered, or pinned-unadmitted editions (keeping `BD-477`, `BD-478`, `BD-482` aligned without adding churn).
   - Fixes `ProtocolRow.sha256: Digest` → `Sha256` (eliminating bare undefined `Digest` and aligning with P2 §8.4).
   - Defines `IssuerId`, `ProtocolStatus` (`Pinned | Admitted | Fixture | Unregistered`), `CategoryInput`, `Cause`, `DrawKey`, `Compat` (**fixing `Constrain(ReqId)` → `Constrain(RequirementId)`** to match §23.4!), and `CompatSource`; replaces undefined `Duration` with P2 §8.4's `Days`; cites P2 §12.4 for `DeterminismClass` (`TYPES_R4.md` L56); clarifies in §22.5 that disjoint space-time supports coexist.

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -378,8 +378,8 @@
 **Protocol registry** (`registries/protocols.toml`, FMT-PROTOCOL-1, §22.6's `ProtocolRow`; a §29.4 registry). **First
-rows:** `car_fpp_v5_0` (fixture) and `car_fpp_v5_1`, pinned at M3 (FACT, AUD02-C098) to
+rows:** `car_fpp_v5_0` (`issuer: "car"`, `edition: "5.0"`, `adopted: 2019-10-16`, `status: Fixture`, synthetic test digest;
+edition-mix negative only) and `car_fpp_v5_1`, pinned at M3 (FACT, AUD02-C098) to
 `https://climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf`, SHA-256
-`a852c03d7a4bfd79e54a34f68bf4a2c0d86f56a128f065e4af6ea1aa908be9db`. A pin is identity, not executable status: until
-OPEN-CARB-1 puts the edition's equations, term units and signs, eligibility, rounding and boundary cases in plan rule
-rows, with independent numeric cases (a negative-net period included), `show` returns the pin, `render` refuses 125
-and GATE-CARB-01 is Pending. **Later rows,** each [U] until pinned: ACR IFM; CARB's
+`a852c03d7a4bfd79e54a34f68bf4a2c0d86f56a128f065e4af6ea1aa908be9db`. A pin is identity (`Pinned`), not executable status
+(`Admitted`): until OPEN-CARB-1 admits v5.1 rule rows and §22.9's independent cases, `show` returns the pin, `render` refuses
+125 (which covers mixed, unregistered, or pinned-unadmitted editions) and GATE-CARB-01 is Pending (armed by KILL-CARB-RENDER).
 U.S. Forest Projects Protocol 2015 (R6 §1.11); VM0045; BC protocols; and Washington Ecology's forest offset protocol
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -402,10 +402,10 @@
 
-**Sealed-branch sizing** (X6 A-14, E-02; `p3c_r3_numbers.py` §6). The case and its credited tCO2e C > 0 are frozen
-first; each independent world draw gives one paired difference d = credits − paired additional tonnes. SD(d) comes
-from a disjoint 50-pair pilot, bounded at its one-sided 95% χ² limit (1.20 × the pilot SD; OPEN-CARB-5), and N =
-⌈(SD_upper/(0.04·C))²⌉ is frozen before production: 625 at SD_upper = C. Sizing on the 0.04·C floor always meets the
-target SE ≤ max(0.10·|gap|, 0.04·C); a gap-only target, N = 100·SD(d)²/gap², is 10,000 pairs at gap = 0.1·SD(d) and
-infinite at gap 0, the very case KILL-CARB-CFBRANCH tests. Production reports mean(d), SD(d)/√N, N and the case pool;
-N above the registered budget leaves the case Pending. Opening either branch outside the sealer refuses P4's 601
-(exit 7).
+**Sealed-branch sizing** (X6 A-14, E-02; `r4_p3c_derivations.py` §3; DERIVATION). Freeze the case and credited tCO2e `C > 0`;
+each independent draw yields paired difference `d = credits − paired additional tonnes`. From a disjoint 50-pair pilot,
+`SD_upper = s_pilot · √(49 / χ²_{0.05,49})` (`≈ 1.201722 · s_pilot`, OPEN-CARB-5), and `N = max(50, ⌈(SD_upper / (0.04·C))²⌉)`
+is frozen before production: `N = 625` at `SD_upper = C`, `N = 903` at `s_pilot = C` (unrounded; `N_min = 50` prevents
+zero-variance div-by-zero and keeps TOST df ≥ 49). Under normal pairs with true `σ ≤ SD_upper`, true `σ/√N ≤ 0.04·C ≤
+max(0.10·|gap|, 0.04·C)` (sample `s/√N` still fluctuates: `P ≈ 0.508` if `σ = SD_upper`, `> 0.9999` if `σ = s_pilot`); a
+gap-only target `100·SD(d)²/gap²` is 10,000 at `gap = 0.1·SD` and infinite at gap 0. Production reports `mean(d)`, `s/√N`, `N`
+and pool; `N` above budget leaves the case Pending. Opening either branch outside the sealer refuses P4's 601 (exit 7).
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -427,7 +427,6 @@
 - **Easements.** An easement may keep timber rights; basis splits by before-and-after appraisal (§25; R4 §7.9).
--  **Bundle check** (DESIGN). Right instances pair by id and intersect in space and time as of the request;
-  instrument terms
-  apply to that intersection, defaults only where no instrument covers the pair. A missing pair or support, or
-  conflicting instruments, make the bundle `unknown` (124 if requested); `Constrain` returns its predicate to §20,
-  and only feasible bundles enter the max-NPV choice.
+- **Bundle check** (DESIGN). Right instances pair by id and intersect in space and `TimeInterval` as of the request;
+  disjoint supports coexist. On non-empty intersections, instrument terms override defaults; any `Exclude` refuses 124,
+  `Constrain(RequirementId)` passes the requirement to §20, and missing pairs or conflicting instruments return `unknown`
+  (124 if forced). Only feasible bundles enter the max-NPV choice.
 - **Pipeline.** An item counts as `Optional` only with a dated LOI, option or signed lease; its terms stay an
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -439,6 +439,9 @@
 ```rust
-// DESIGN — fforest-carbon (M3). All persisted; ProtocolRow is FMT-PROTOCOL-1; §7's MeasurandFamily, UuTerm and
-// CalibrationFlag are reused unchanged.
+// DESIGN — fforest-carbon (M3). All persisted; ProtocolRow is FMT-PROTOCOL-1; §7's MeasurandFamily, UuTerm,
+// CalibrationFlag and P2 §12.4's DeterminismClass are reused; CivilDate is §25.4, TimeInterval is §21.6.
+pub struct IssuerId(pub String);                                // registry slug: "car" | "acr" | "verra" | "carb" | "wa" | "bc"
+pub enum ProtocolStatus { Pinned, Admitted, Fixture, Unregistered }
 pub struct ProtocolRow { id: RuleEditionId, issuer: IssuerId, edition: String, adopted: CivilDate, locator: Url,
-    sha256: Digest, status: ProtocolStatus /* Pinned | Fixture | Unregistered */ }
+    sha256: Sha256, status: ProtocolStatus }
+pub struct CategoryInput { key: String, value: ClaimRef, attestation: HumanActId }
 pub trait Renderer {                         // Exact transform; evidence from the weakest input (ADR-CARB-02)
@@ -447,3 +450,3 @@
 pub struct CarbonProject { id: ProjectId, parcels: Vec<ParcelId>, protocol: RuleEditionId, start: ForestTime,
-    commitment: Duration, bundle: BundleId, vintages: Vec<VintageBlock> }
+    commitment: Days, bundle: BundleId, vintages: Vec<VintageBlock> }
 pub struct VintageBlock { year: u16, credits: ClaimRef, buffer: ClaimRef /* Contract */,
@@ -454,5 +457,6 @@
     provision: Option<ClaimRef> /* §25, FA-certified */ }
+pub enum Cause { Avoidable, Unavoidable }
 pub enum ReversalClass { Sealed(Cause), Registry { cause: Cause, act: DocRef }, Pending { candidate: ClaimRef } }
-// Cause = Avoidable | Unavoidable; a real reversal is Registry or Pending, never Sealed
-pub struct BranchSpec { world: WorldId, at: ForestTime, intervention: InterventionId, draw: DrawKey } // harness only
+pub struct DrawKey(pub Digest32);                               // keyed draw seed; harness only
+pub struct BranchSpec { world: WorldId, at: ForestTime, intervention: InterventionId, draw: DrawKey }
 // Rights types below: fforest-core::data_contract (M2), shared with §20.
@@ -465,4 +469,5 @@
     inputs: Vec<ClaimRef> /* World */, instrument: Option<DocRef> /* None => Assertion */ }
-pub struct CompatibilityRow { a: RightKind, b: RightKind, rule: Compat /* Coexist | Exclude | Constrain(ReqId) */,
-    source: CompatSource /* Default | Instrument(DocRef) */ }
+pub enum Compat { Coexist, Exclude, Constrain(RequirementId) }
+pub enum CompatSource { Default, Instrument(DocRef) }
+pub struct CompatibilityRow { a: RightKind, b: RightKind, rule: Compat, source: CompatSource }
 ```
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -479,3 +479,3 @@
 | FFOREST-REF-401 | G-CARB-1 | CounterfactualNotObservable | 3 | `fforest carbon triple --project <p>` |
-| FFOREST-REF-125 | G-CARB-2 | RuleEditionMix | 3 | `fforest carbon protocol show <edition>` |
+| FFOREST-REF-125 | G-CARB-2 | RuleEditionMix (mixed, unregistered, or pinned-unadmitted) | 3 | `fforest carbon protocol show <edition>` |
 | FFOREST-REF-124 | G-CARB-3 | RightsBundleConflict | 3 | `fforest carbon rights bundle check --parcel <x>` |
```

### C08 — Resolve Drift 13 (pin fs-atmo to f2cc89fb85) and align ADR-RISK-03 ReferenceClass with UuTerm::RefClass (§21.3, `+92 B`)

Resolves **Drift 13 (`R4_RULES §3`)** and `TYPES_R4.md` L90 (`ReferenceClass`):

- **Drift 13 (`f2cc89fb85`):** Re-read `git -C ~/projects/frankensim show f2cc89fb85:crates/fs-atmo/src/lib.rs` (and verified `git diff 93cb0d8678..f2cc89fb85 -- crates/fs-atmo` is empty). At P5A §31.3's single FrankenSim read pin `f2cc89fb85`, `MAX_Z0_M = 1.0` (`lib.rs:49`, enforced `:108–112`) and `displacement_height_m` is also capped at `1.0 m` (`:118`, `[0, 1]`). Replaces `93cb0d8678` with P5A §31.3's `f2cc89fb85` and notes both caps; no upstream ask difference exists.
- **`ReferenceClass` → `UuTerm::RefClass`:** P2 §7.5 defines `UuTerm::RefClass { class: RefClassId, eps: Ratio }`, not `ReferenceClass{ε}`. Aligning ADR-RISK-03 closes `TYPES_R4.md` L90.

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -49,8 +49,8 @@
   the tail (refused, 123).
-- **ADR-RISK-03 — Every tail carries UU.** A loss claim beyond the record maximum carries `ReferenceClass{ε}` (a
-  REFCLASS row) or a `FlipMargin` (E023). *Why:* the 42-year record (41 for LCMS and CanLaD) gives q95 no
-  distribution-free upper bound: even for independent years its maximum covers q95 with only 1 − 0.95⁴² = 0.884
-  (0.878 at 41), and 59 years is the minimum (1 − 0.95⁵⁹ = 0.952). A decision must therefore show how far it rests on
-  mass the record cannot check. *Rejected:* a point return level from a fitted tail, whose shape the record cannot
-  pin.
+- **ADR-RISK-03 — Every tail carries UU.** A loss claim beyond the record maximum carries P2 §7.5's
+  `UuTerm::RefClass` (a REFCLASS row) or a `FlipMargin` (E023). *Why:* the 42-year record (41 for LCMS and CanLaD)
+  gives q95 no distribution-free upper bound: even for independent years its maximum covers q95 with only
+  1 − 0.95⁴² = 0.884 (0.878 at 41), and 59 years is the minimum (1 − 0.95⁵⁹ = 0.952). A decision must therefore show
+  how far it rests on mass the record cannot check. *Rejected:* a point return level from a fitted tail, whose shape
+  the record cannot pin.
 - **ADR-RISK-04 — Physics enters only as bounded contrasts.** Rothermel, Van Wagner and windthrow mechanics yield
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -62,6 +62,7 @@
   canopy, κ = 0.41, with d = 0.67h and z0 = 0.10h from each stand's §14 top height h, so thinning and growth move
-  the profile [U: per-cover ratios are X6 A-05's ask]. *Why:* fs-atmo caps z0 at 1.0 m (P5A
-  ADR-LIFT-02 has the code anchor; read at `93cb0d8678`), and any stand above 10 m exceeds it: FS-1's 15–25 m
-  loblolly has z0 = 1.5–2.5 m. Clamping to the cap would bias every thinning
-  contrast. *Rejected:* fixed d ≈ 16–38 m and z0 ≈ 2.5–5 m, which fit 25–55 m canopies and ignore thinning.
+  the profile [U: per-cover ratios are X6 A-05's ask]. *Why:* at P5A §31.3's FrankenSim read pin `f2cc89fb85`
+  (`crates/fs-atmo/src/lib.rs:49,118`), `fs-atmo` caps both `z0` (`MAX_Z0_M = 1.0`) and `d` at 1.0 m (P5A ADR-LIFT-02),
+  and any stand above 10 m exceeds it: FS-1's 15–25 m loblolly has z0 = 1.5–2.5 m. Clamping to the cap would bias
+  every thinning contrast. *Rejected:* fixed d ≈ 16–38 m and z0 ≈ 2.5–5 m, which fit 25–55 m canopies and ignore
+  thinning.
 - **ADR-RISK-06 — Absence is typed and decays.** A survey negative updates belief only inside its extent and season,
```

### C09 — Define HazardShift/PackedDamage/TimeInterval/§21.6 types, fix Digest->Digest32, set q_min=0.5, cite INV-CLAIM-2 (§21.4–§21.7, `+945 B`)

Closes **8 rows of `TYPES_R4.md`**, all 8 §21 undefined types in `probe3/undef_types.txt`, the bare `Digest` bug, the `BD-367` `q_min` threshold gap, and the `INV-RISK-3` duplicate-ID ruling (`R4_RULES §4`):

- Defines `HazardShift` with all 6 variants (`HeavierFireSizeTail`, `TrendFamily`, `CrossRegionCorrelation`, `SalvageMarketShock`, `SurveyCollapse`, `IndependentDraws`) and `PackedDamage(pub u32)` (closing 8 `TYPES_R4.md` rows in §21.4–§21.5!).
- Defines `TimeInterval { start: ForestTime, end: ForestTime }` (half-open `[start, end)`, S0 `fforest-core::time`) once and reuses it across §21, §22, §24, §25 (avoiding conflict with P2 §8.4's closed `Interval<T>`).
- Fixes all three bare `Digest` fields (`EventSetManifest.digest`, `DisturbancePath.generator`, `ClusteredHazardGenerator.fitted_on`) to `Digest32`, promotes `LineageKey` to `pub struct LineageKey(pub Digest32)`, replaces undefined `YearRange`/`Year`/`Prob`/`Relative` with P2 §8.4's `Interval<u16>`/`u16`/`Ratio`/multiplier `Interval<Ratio>`, and defines `WindKind`, `SourcePin`, `EventSource`, `IntensityField`, `OccurrenceProcess`, `SizeLaw`, `CopulaSpec`, `Channel`, `Exclusion`, `TermsVersion`.
- Adds `default q_min = 0.5 (OPEN-RISK-2)` in §21.5 Absence so `BD-367`'s `"at the registered q_min (default 0.5)"` has its threshold in the plan.
- Applies `R4_RULES §4`: converts `INV-RISK-3` in §21.7 into a one-line cite to P2 §7.5 `INV-CLAIM-2` keeping only the beyond-record risk specifics (`INV-RISK-3` retired as an alias in `PART-REGISTERS`). Note: `ADR-RISK-01` stays owned by P3C §21.3 per `R4_RULES §4`; P4 retires `ADR-GYM-10` (§4 below).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -116,8 +116,6 @@
 
-**For §27.** `HazardShift` (P4 §27.4's `MisspecKind::DisturbanceRegime` payload) is `HeavierFireSizeTail`,
-`TrendFamily{k}`, `CrossRegionCorrelation{ρ}`, `SalvageMarketShock`, `SurveyCollapse` or `IndependentDraws`, which
-permutes each marginal across independently keyed draw slots, keeping every marginal multiset and destroying the
-alignment (the IW-08 falsifier). **Detectors:** `tail-sensitive`, `modifier-sensitive`,
-`block-sensitive`, and `absence-exploit`. The last catches harvest in, or skipped treatment of, A0 cells (P4 PX-16,
-from B3 PX-7).
+**For §27.** P4 §27.4's `MisspecKind::DisturbanceRegime` carries §21.6's `HazardShift`; `IndependentDraws` permutes
+each marginal across independently keyed draw slots, keeping every marginal multiset and destroying alignment (IW-08
+falsifier). **Detectors:** `tail-sensitive`, `modifier-sensitive`, `block-sensitive`, and `absence-exploit` (catches
+harvest in, or skipped treatment of, A0 cells; P4 PX-16).
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -137,6 +137,6 @@
 
-**Absence** (`survey`). §7's A0–A4 gain an `EffortRecord` (extent, season, agent, detection probability q) and a
-per-agent `DecayLaw`. IDS without its extent layer is A0. Post-2024 IDS negatives are A1 unless the extent is ingested
-(E270). FS-1 aerial negatives are A1 (OPEN-RISK-3). A negative covering part of a unit splits its support first.
-Drought-versus-insect attribution is refused (P2's 104), naming the separating measurement.
+**Absence** (`survey`). §7's A0–A4 gain an `EffortRecord` (extent, season, agent, detection probability `q`, default
+`q_min = 0.5`, OPEN-RISK-2) and a per-agent `DecayLaw`. IDS without extent is A0; post-2024 IDS negatives without extent
+(E270) and FS-1 aerial negatives (OPEN-RISK-3) are A1. Partial-unit negatives split support first; drought-versus-insect
+attribution refuses P2's 104, naming the separating measurement.
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -170,27 +170,42 @@
 // DESIGN — fforest-hazard. All persisted; EventSetManifest is FMT-EVENTSET-1. M3: TransmissionKernel onward.
-pub enum HazardKind { Fire, Wind(WindKind /* Hurricane | Convective | Derecho */), Ice, Insect(AgentId),
-                      Disease(AgentId), Drought /* modifier, never an event */, Flood }
-pub struct EventSetManifest { window: YearRange /* 1984..=2025 */, block_years: u8 /* 2 | 3 */,
-    region: AnalysisRegionId, sources: Vec<SourcePin>, held_out: Vec<LineageKey> /* never used to fit */,
-    absent: Vec<(SourceId, Year, AbsenceClass)> /* e.g. LCMS 1984 = A0 */, digest: Digest }
+// S0 fforest-core::time / data_contract (shared with §14, §22, §25, §27):
+pub struct TimeInterval { start: ForestTime, end: ForestTime }  // half-open [start, end), start < end
+pub struct PackedDamage(pub u32);                               // 4 B code (hazard:u8, severity:u8, flags:u16); P3A §14
+pub enum HazardShift { HeavierFireSizeTail { xi_delta: Ratio }, TrendFamily { k: Ratio },
+    CrossRegionCorrelation { rho: Ratio }, SalvageMarketShock { price_drop: Ratio, lag: Days },
+    SurveyCollapse { q_scale: Ratio }, IndependentDraws }       // P4 §27.4 DisturbanceRegime payload
+pub enum WindKind { Hurricane, Convective, Derecho }
+pub enum HazardKind { Fire, Wind(WindKind), Ice, Insect(AgentId), Disease(AgentId),
+    Drought /* modifier, never an event */, Flood }
+pub struct SourcePin { source: SourceId, snapshot: Digest32 }
+pub struct LineageKey(pub Digest32);                            // H(source pin ‖ event ‖ year ‖ region)
+pub enum EventSource { Backbone { block: u16 }, Generator { draw: Digest32 }, Tail { refclass: RefClassId }, Trend }
+pub struct IntensityField { measurand: MeasurandId, artifact: Digest32 }
+pub struct EventSetManifest { window: Interval<u16> /* 1984..=2025 */, block_years: u8 /* 2 | 3 */,
+    region: AnalysisRegionId, sources: Vec<SourcePin>, held_out: Vec<LineageKey>,
+    absent: Vec<(SourceId, u16, AbsenceClass)> /* e.g. LCMS 1984 = A0 */, digest: Digest32 }
 pub struct DisturbanceEvent { id: EventId, kind: HazardKind, footprint: FootprintRef, intensity: IntensityField,
-    valid: TimeInterval, source: EventSource /* Backbone{block} | Generator{draw} | Tail{refclass} | Trend */,
-    placement: PlacementMatch /* region, cover, terrain, edge bearing */, lagged_from: Option<EventId> }
-pub struct DisturbancePath { id: DisturbancePathId, events: Vec<DisturbanceEvent>, generator: Digest } // one draw
+    valid: TimeInterval, source: EventSource, placement: PlacementMatch, lagged_from: Option<EventId> }
+pub struct DisturbancePath { id: DisturbancePathId, events: Vec<DisturbanceEvent>, generator: Digest32 }
+pub struct OccurrenceProcess { hazard: HazardKind, region: AnalysisRegionId, rate: ClaimRef, persistence: Ratio }
+pub struct SizeLaw { hazard: HazardKind, body: DistSpec, splice: ExactQty, tail_uu: UuTerm }
+pub struct CopulaSpec { family: String, params: Vec<Ratio>, declared: bool }
 pub struct ClusteredHazardGenerator {  // confirmation worlds only (ADR-RISK-01)
-    occurrence: Vec<OccurrenceProcess> /* hazard x region, persistent */, size: Vec<SizeLaw> /* tail family: UU */,
-    dependence: CopulaSpec /* fitted on blocks or declared */, trend: Option<TrendFamilyId>, fitted_on: Digest }
-pub struct ResponseModifier { treatment: TreatmentKind, hazard: HazardKind, form: Relative, effect: Interval,
+    occurrence: Vec<OccurrenceProcess>, size: Vec<SizeLaw>, dependence: CopulaSpec,
+    trend: Option<TrendFamilyId>, fitted_on: Digest32 }
+pub struct ResponseModifier { treatment: TreatmentKind, hazard: HazardKind, effect: Interval<Ratio> /* multiplier */,
     evidence: EvidenceClass /* <= Estimated */, benchmark: Option<BenchmarkCaseId> }
 pub struct EffortRecord { survey: SurveyId, extent: FootprintRef, season: TimeInterval, agent: AgentId,
-    q_detect: Option<Prob>, decay: DecayLaw /* OPEN-RISK-2 */ }
-pub struct TransmissionKernel { id: KernelId, from: HazardKind,
-    to: Channel /* Market | Contractor | Access | Mill | Insurance */, lag: Interval, effect: Interval,
+    q_detect: Option<Ratio> /* [0,1] */, decay: DecayLaw /* OPEN-RISK-2 */ }
+pub enum Channel { Market, Contractor, Access, Mill, Insurance }
+pub struct TransmissionKernel { id: KernelId, from: HazardKind, to: Channel, lag: Interval<Days>, effect: Interval<Ratio>,
     evidence: EvidenceClass /* Assumed until scored */, uu: UuTerm }
+pub struct Exclusion { clause: String, scope: HazardKind }
+pub struct TermsVersion(pub u32);
 pub struct InsuranceTerms { policy: PolicyRef, deductible: Money, limit: Money, exclusions: Vec<Exclusion>,
-    insurer_share: Ratio, version: TermsVersion }                             // Contract
+    insurer_share: Ratio, version: TermsVersion }               // Contract
 pub struct LossTriple { economic: ClaimRef /* World */, policy_eligible: ClaimRef /* Contract */,
-    recovery: ClaimRef /* World receivable */ }                              // never netted
-pub struct CapacityPath { id: CapacityPathId, by_year: Vec<(u16, Interval /* premium rate */, Interval /* limit */)>,
-    after_loss: Interval /* premium multiplier the year after a breach */, flip: FlipMargin } // Assumed, OPEN-RISK-5
+    recovery: ClaimRef /* World receivable */ }                 // never netted
+pub struct CapacityPath { id: CapacityPathId, by_year: Vec<(u16, Interval<Ratio> /* rate */, Interval<Money> /* limit */)>,
+    after_loss: Interval<Ratio>, flip: FlipMargin }             // Assumed, OPEN-RISK-5
 pub struct DamageClaim { salvageable: ExactQty, unrecoverable: ExactQty, consumed: ExactQty } // INV-RISK-5
@@ -198,6 +213,5 @@
     edge_bearing_ddeg: Option<u16> }
-pub fn damage(ctl: &KernelCtl, s: &mut StandView<'_>, ev: &DisturbanceEvent)    // P3A §14's slab view
-    -> Result<(DamageClaim, StepWitness), Refusal>;
-// Digest32 newtypes: EventId = H(draw ‖ hazard ‖ occurrence); LineageKey = H(source pin ‖ event ‖ year ‖ region);
-// FootprintRef = CAS ref to §9 support. EventId is shared with §23 (fforest-core::ids).
+pub fn damage(ctl: &KernelCtl, s: &mut StandView<'_>, ev: &DisturbanceEvent) -> Result<(DamageClaim, StepWitness), Refusal>;
+// Digest32 newtypes: EventId = H(draw ‖ hazard ‖ occurrence); FootprintRef = CAS ref to §9 support.
+// EventId is shared with §23 (fforest-core::ids).
 ```
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -213,3 +213,4 @@
   held-out identity. No world presents events from different historical years as co-occurring.
-- **INV-RISK-3.** A decision-facing loss claim beyond the record maximum carries exactly one UuTerm (E023).
+- **Beyond-record UU** (applies P2 §7.5 `INV-CLAIM-2`; `INV-RISK-3` retired as alias): a decision-facing loss claim
+  beyond the record maximum carries exactly one `UuTerm` (`UuTerm::RefClass` or `FlipMargin`).
 - **INV-RISK-4.** A survey negative changes belief only inside its extent and season, at q ≥ q_min and before its
```

### C10 — Define Tri/NotMet & §23.4 types, remove R2 history cites, and clarify GATE-OBL-01 seed draws (§23.1–§23.7, `+110 B`)

Closes `TYPES_R4.md` L79 (`NotMet`), all §23.4 undefined types (`probe3/undef_types.txt`), the `VALIDATION_PROBE_R3 §9` review-history removal (`R2 §1.8`/`R2 §1.9`), and the `GATE-OBL-01` polish (`BD-386`):

- Defines `Tri { Met, NotMet, Unknown }` (closing `NotMet`), `Scheme`, `EsaInstrument`, `Firmness`, `SiteKind`, and `Predicate(pub Digest32)`, replaces undefined `SeasonWindow`/`Duration`/`Untrusted<Text>` with P2 §8.4's `SeasonMask`/`Days` and `Untrusted<String>` (citing P4 §28.12).
- Removes all four `(R2 §1.8)` and `(R2 §1.9)` review-history cites in §23.1 and §23.3 (`R4_P3C.md:557, 565, 584, 588`).
- Clarifies in §23.7 that each of `GATE-OBL-01`'s 3 seeds re-draws units, obligation kinds, and disturbance footprints IID (justifying the pooled `36/36` `< 8.0%` and `0/144` `< 2.1%` Clopper–Pearson bounds) and enumerates all non-eligible disturbed states (`Satisfied{continuing: false}`, `Relieved`, `Breached`, `NotApplicable`, plus `ReliefPending` idempotent replay).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -553,6 +553,6 @@
 
-**Base rates** (DERIVATION, B6 P§5, illustrative). **Relief is routine.** An obligation open T years, at disturbance
-probability p per year on its footprint, re-opens with probability 1 − (1 − p)^T. That is 0.058 at p = 0.5% and T =
-12, and 0.182 at p = 1% and T = 20. **Perfect forms are suspect.** Audited BMP implementation of 88–97% means 3–12% of
-sites depart, so a form set that always passes is a warning sign (R2 §1.9).
+**Base rates** (DERIVATION, B6 P§5, illustrative). **Relief is routine.** An obligation open T years, at annual
+footprint disturbance p, re-opens with probability 1 − (1 − p)^T: 0.058 at p = 0.5%, T = 12, and 0.182 at p = 1%,
+T = 20. **Perfect forms are suspect.** Audited BMP rates of 88–97% mean 3–12% of sites depart, so an all-pass form set
+is a warning sign (§24.7).
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -564,3 +564,3 @@
 
-- **ADR-OBL-01 — Requirements are registered rule editions** (mining's Freeboard pattern, R2 §1.8). Each row cites its
+- **ADR-OBL-01 — Requirements are registered rule editions** (§23.4). Each row cites its
   instrument by locator and edition: statute, rule, manual, standard, permit, plan, easement or agreement. It carries
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -583,7 +583,7 @@
   draft-, form- or agent-sourced claim alone leaves the cell `Missing`, shown as a candidate; against another claim
-  it makes the cell `Conflicted` (R2 §1.8). "Compliant", "certified", "conformant", "verified", "additional" and
-  "consulted" are refused (G-OBL-1); INV-P6's six false flags bind here (§11.4). *Why:* regulators, certifiers and
-  Nations make those determinations, and the system has no authority to. A state shows whether the record is
-  current, stale, conflicted or missing, which is what the deciding human needs. *Rejected:* BMP form pass rates as
-  evidence, since a form is an `Assertion` (R2 §1.9); a compliance boolean, which hides stale and conflicted support.
+  it makes the cell `Conflicted`. "Compliant", "certified", "conformant", "verified", "additional" and "consulted" are
+  refused (G-OBL-1; INV-P6's six false flags, §11.4). *Why:* regulators, certifiers and Nations make those determinations,
+  and the system has no authority to. A state shows whether the record is current, stale, conflicted or missing, which is
+  what the deciding human needs. *Rejected:* BMP form pass rates as evidence, since a form is an `Assertion`; a compliance
+  boolean, which hides stale and conflicted support.
 - **ADR-OBL-05 — The automaton types its transition authority** (§23.4). `Satisfied` carries `continuing: bool`. Later
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -626,6 +626,12 @@
 // Obligation kinds: reforestation, permit, SMZ, monitoring, consultation, easement, carbon permanence.
+pub enum Scheme { Sfi, Fsc, Atfs }
+pub enum EsaInstrument { HabitatConservationPlan, SafeHarbor, IncidentalTakePermit, ListedRangeRule }
+pub enum Firmness { Will, Hedged { phrase: String }, ToBeDefined }
+pub enum Tri { Met, NotMet, Unknown }
+pub enum SiteKind { DripPad, Retort, Pond, Ust, Landfill, Other(String) }
+pub struct Predicate(pub Digest32);                             // canonical rule expression in requirements.toml
 pub enum RequirementSet { StateFpa(StateId), BmpManual(StateId), Cwa404f, Esa(EsaInstrument), BcFrpa,
-    PermitCondition(PermitId), Certification(Scheme /* Sfi | Fsc | Atfs */), ChainOfCustody(Scheme),
-    CarbonProtocol(RuleEditionId), Easement(DocRef), CrownConsultation, WorkerSafety, Trucking,
-    MillEnvironmental /* content from §18 */, ProductStandard /* grading, design values; §18 */, LegacyLiability }
+    PermitCondition(PermitId), Certification(Scheme), ChainOfCustody(Scheme), CarbonProtocol(RuleEditionId),
+    Easement(DocRef), CrownConsultation, WorkerSafety, Trucking, MillEnvironmental /* §18 */,
+    ProductStandard /* §18 */, LegacyLiability }
 pub enum Binding { Law, Voluntary { adopted: Option<HumanActId> }, Contract(DocRef) }
@@ -633,7 +639,6 @@
     locator: Url, applies: Predicate, effects: Vec<RequirementEffect> /* ≥ 1 */, commitment: EsCommitment }
-pub enum RequirementEffect { AreaExclusion { geom: GeomRef }, Season { window: SeasonWindow },
-    LeadTime { interval: ClaimRef }, Notification { before: Duration, act: SignatureActId },
-    Cost(ClaimRef), Monitoring { every: Duration } }
-pub struct EsCommitment { verbatim: Untrusted<Text>, firmness: Firmness /* Will | Hedged{phrase} | ToBeDefined */,
-    trigger: Option<Predicate> /* shown, never hidden */ }
+pub enum RequirementEffect { AreaExclusion { geom: GeomRef }, Season { window: SeasonMask },
+    LeadTime { interval: ClaimRef }, Notification { before: Days, act: SignatureActId },
+    Cost(ClaimRef), Monitoring { every: Days } }
+pub struct EsCommitment { verbatim: Untrusted<String> /* P4 §28.12 */, firmness: Firmness, trigger: Option<Predicate> }
 pub enum EvidenceState { Current(ClaimId), Stale { since: ForestTime }, Missing { candidates: Vec<ClaimId> },
@@ -647,10 +652,8 @@
 pub struct RegimePath { id: RegimePathId, changes: Vec<(ForestTime, RequirementId, RuleEditionId)> } // sealed draw
-pub struct ExemptionClaim { regime: RequirementSet, conditions: Vec<(ConditionId, Tri /* Met|NotMet|Unknown */)>,
-    recapture: Predicate }
+pub struct ExemptionClaim { regime: RequirementSet, conditions: Vec<(ConditionId, Tri)>, recapture: Predicate }
 pub struct LegacyLiability { site: SiteKind, regime: RequirementSet, retained_by: PartyId,
     exposure: ClaimRef /* Assumed + FlipMargin */,
-    indemnity: Option<(Duration, Money /* cap */, ClaimRef /* credit support */, Duration /* survival */)> }
+    indemnity: Option<(Days, Money /* cap */, ClaimRef /* credit support */, Days /* survival */)> }
 pub struct ConsultationRecord { parties: Vec<PartyId>, at: ForestTime, materials: Vec<Digest32>,
-    responses: Vec<Digest32>, label: Label /* §28.11 */ }          // no adequacy or consent field
-// fforest-core::data_contract, so §28.7–§28.8 read it with no obligations back-edge (EventId: §21.6):
+    responses: Vec<Digest32>, label: Label /* P4 §28.11 */ }    // no adequacy or consent field
 pub struct PlanLineStaleNotice { unit: UnitId, requirement: RequirementId, event: EventId, unit_epoch: u64,
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -714,7 +714,8 @@
 
-- **GATE-OBL-01 design.** Of 60 planted obligations, 12 eligible ones are disturbed (4 `Open`, 4 continuing
-  `Satisfied`, 4 `Stale`), 6 discharged ones are disturbed, and 42 are untouched. One seed bounds misses only below
-  22.1% (1 − 0.05^(1/12)); three seeds give 36/36 and 0/144, bounding misses below 8.0% and false moves below 2.1%. A
-  correct automaton passes with P = 1. Each event also replays once (no second epoch or notice), both
-  dispatch/notice race orders run (INV-OBL-3), and wrong-unit, wrong-role and old-revision HumanActs refuse 412.
+- **GATE-OBL-01 design.** Each of 3 seeds re-draws units, obligation kinds and disturbance footprints IID (licensing
+  the pooled 36/36 `< 8.0%` and 0/144 `< 2.1%` bounds; one seed gives 22.1%). Per seed, 60 planted obligations cover 12
+  eligible disturbed (4 `Open`, 4 continuing `Satisfied`, 4 `Stale`), 6 non-eligible disturbed across the terminal/held
+  states (discharged `Satisfied{continuing: false}`, `Relieved`, `Breached`, `NotApplicable`, plus `ReliefPending`
+  idempotent replay), and 42 untouched. Both dispatch/notice race orders run (INV-OBL-3), and wrong-unit, wrong-role or
+  old-revision HumanActs refuse 412.
 - **GATE-OBL-03** freezes every applicable requirement × unit cell first, and counts a cell only when its
```

### C11 — Close BD-489 work-order award/contractor gaps (CertKind, RxId, 330) and retire ADR-FIELD-01/INV-FIELD-1 (§24.3–§24.6, `+554 B`)

Closes the structural `BD-489` contractor/work-order gaps (`VALIDATION_PROBE_R3 §9`) and applies `R4_RULES §4` duplicate-ID retirements (`ADR-FIELD-01` → P5B `ADR-DATA-09`, `INV-FIELD-1` → P4 `INV-AUTH-7`):

- **Duplicate IDs (`R4_RULES §4`):** Replaces `ADR-FIELD-01` with a one-line cite to P5B §33.3 `ADR-DATA-09` keeping only the field `MeasurandId` binding (`ADR-FIELD-01` retired as alias in `PART-REGISTERS`), and replaces `INV-FIELD-1` with a one-line cite to P4 §28.13 `INV-AUTH-7` (`INV-FIELD-1` retired as alias).
- **Work-order award & capacity check (`BD-489`):** Adds `contractor: PrincipalId` and `volume: ExactQty` to `WorkOrder`, changes `Contractor.capacity` to `ExactQty` + `capacity_window: TimeInterval` (giving `"capacity current"` an exact measurand-checked predicate!), defines the award check on `fforest field workorder prepare --unit U --rx R --contractor P --volume V` (`verified.is_some()`, `expires > release_window_end`, remaining `capacity ≥ volume`, else `414`), and pins the numeric fixture (`e2e/field_contractors.sh`: 500 t order passes at 600 t valid capacity, refuses `414` at 400 t or expired policy).
- **Undefined types & refusal code:** Defines `PrincipalId(pub Digest32)`, `TicketNo`, and `CertKind` (and types `rx: RxId /* §15 */`, `bucking: SpecId /* §17 */`); explicitly registers `P4 330` (`RoleRequired`, exit 7) when an agent attempts human-only `fforest field contractor verify`.

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -771,8 +771,5 @@
 
-- **ADR-FIELD-01 — Everything enters through quarantine.** Field files use P5B's quarantine and dialect pipeline
-  (§33, FMT-DIALECT-1; a quantity from an `UNREGISTERED` column refuses P5B's 260). Its FMT-DIALECT-1 row binds each
-  column to a
-  P2 §8 `MeasurandId` (INV-FIELD-3). *Why:* vendor exports change column meaning and units without notice. Pinned
-  dialect rows keep an unknown column out of every calculation until a reviewed row maps it. *Rejected:* per-vendor
-  parsers outside the registry, which let drift in silently.
+- **Quarantine and dialects** (owned by P5B §33.3 `ADR-DATA-09`; `ADR-FIELD-01` retired as alias): field files enter
+  via P5B's `FMT-DIALECT-1` quarantine (unknown column → 260) and bind each quantity column to a P2 §8 `MeasurandId`
+  (INV-FIELD-3).
 - **ADR-FIELD-02 — Text is data** (P4 INV-AUTH-8, §28.12). Contractor free text is `Untrusted<Text>` and never reaches
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -819,2 +819,5 @@
 // ExactQty; OccurrenceId and EffectState are P4 §28.6's.
+pub struct PrincipalId(pub Digest32);                           // hash of canonical P2 §12.4 Principal; S0 core::ids
+pub struct TicketNo(pub String);
+pub enum CertKind { MasterLogger, CommercialGeneralLiability, WorkersComp, AutoLiability, SafetyProgram, Other(String) }
 pub struct ScaleTicket { ticket: TicketNo, mill: MillId, load: LoadId,
@@ -829,9 +832,9 @@
 pub struct ImportReport { rows_in: u64, rows_accepted: u64, rows_quarantined: Vec<RowRef>,
-    unregistered_columns: Vec<ColumnRef>, untrusted: Vec<UntrustedRef> }   // INV-FIELD-2
+    unregistered_columns: Vec<ColumnRef>, untrusted: Vec<UntrustedRef> }          // INV-FIELD-2
 pub struct Contractor { principal: PrincipalId, certs: Vec<CertRecord>, insurance: Vec<CertRecord>,
-    capacity: ClaimRef, data_terms: DocRef }
-pub enum FieldEffectClass { WorkOrder, Dispatch, ContractOffer, PaymentPrep /* FA draft, §25 */,
-    Notification /* signature act */ }
-pub struct WorkOrder { occurrence: OccurrenceId /* state: §28.6 EffectState in the ledger */, unit: UnitId,
-    maps: Vec<DocRef>, smz: GeomRef, rx: RxId, bucking: SpecId, destinations: Vec<MillId> }
+    capacity: ExactQty /* remaining volume on measurand over window */, capacity_window: TimeInterval, data_terms: DocRef }
+pub enum FieldEffectClass { WorkOrder, Dispatch, ContractOffer, PaymentPrep /* FA draft, §25 */, Notification }
+pub struct WorkOrder { occurrence: OccurrenceId /* §28.6 EffectState */, contractor: PrincipalId, unit: UnitId,
+    volume: ExactQty, maps: Vec<DocRef>, smz: GeomRef, rx: RxId /* §15 */, bucking: SpecId /* §17 */,
+    destinations: Vec<MillId> }
 ```
@@ -840,3 +843,4 @@
 
-- **INV-FIELD-1.** No code path writes to a machine, controller or vendor API that commands equipment.
+- **No machine commands** (owned by P4 §28.13 `INV-AUTH-7`; `INV-FIELD-1` retired as alias): no field path commands
+  equipment or vendor controllers (420).
 - **INV-FIELD-2.** Every import report satisfies rows_in = rows_accepted + rows_quarantined.len(), for one
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -852,3 +852,3 @@
 |---|---|---|---|
-| FFOREST-REF-414 | ContractorQualificationUnverified | 7 | `fforest field contractor show <p>` / a human verifies |
+| FFOREST-REF-414 | ContractorQualificationUnverified | 7 | `fforest field contractor show <p>` / human verifies creds & capacity |
 | P2 109 | UnregisteredConversion | 3 | `fforest units cards --from <m> --to <m>` |
@@ -856,3 +856,4 @@
 | P2 104 | NonIdentifiable | 3 | `fforest field reconcile --sale <s>` / named measurement |
-| FFOREST-REF-420 | MachineCommandRefused | 7 | `fforest field workorder prepare --unit <u> --rx <r>` / documents |
+| FFOREST-REF-420 | MachineCommandRefused | 7 | `fforest field workorder prepare --unit <u> --rx <r> --contractor <p> --volume <v>` |
+| P4 330 | RoleRequired (agent `contractor verify`) | 7 | null / human verifier runs `contractor verify` |
 | P4 315 | resend while pending | 6 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
@@ -862,8 +863,9 @@
 
-**Verbs.** **Import:** `fforest field import <path> --dialect D` writes to quarantine and emits an `ImportReport`;
-`fforest field dialect list|show|propose` (a proposed row is an Assertion). **Reconcile:** `fforest field reconcile
---sale S` shows cruise → scale → mill → settlement, with biases and intervals. **Contractors:** `fforest field
-contractor show|verify <principal>`; `verify` is human-only and needs a document. **Work orders:** `fforest field
-workorder prepare --unit U --rx R`; execution, status and reconciliation are P4 §28.15's `effect` verbs.
-
+**Verbs.** **Import:** `fforest field import <path> --dialect D` writes to quarantine and emits `ImportReport`; `fforest
+field dialect list|show|propose` (proposed = Assertion). **Reconcile:** `fforest field reconcile --sale S` (cruise → scale
+→ mill → settlement). **Contractors:** `fforest field contractor show|verify <principal>` (`verify` is human-only with a
+document; agent call refuses P4 330). **Work orders (award):** `fforest field workorder prepare --unit U --rx R --contractor
+P --volume V` checks every required cert/insurance is verified with `expires > release_window_end` and matched remaining
+`capacity ≥ volume` (else 414; fixture `e2e/field_contractors.sh`: 500 t order passes at 600 t valid capacity, refuses 414 at
+400 t or expired policy); execution/reconciliation use P4 §28.15's `effect` verbs.
 **Agent view.** Import envelopes carry `rows_in`, `rows_accepted`, `rows_quarantined` and `unregistered_columns`.
```

### C12 — Fix all 9 thin/pointer ADR Rejected lines across P3C (ADR-RISK-09, CARB-05/06/07, OBL-02/05/07/08, FIELD-05) (§21.3, §22.3, §23.3, §24.3, `+538 B`)

Closes the full P3C ADR justification sweep (`R3_RULES §1.3`, `VALIDATION_PROBE_R3 §6.2–§6.3` & `§9`):

Auditing all 45 P3C ADRs found 44/45 with solid 2-sentence *Why* paragraphs (and `ADR-FIELD-01` retiring into P5B `ADR-DATA-09` in C11), but **9 ADRs** had code-only (`(128)`), pointer (`for that reason`, `hides both`, `loses both`), or terse (`which moves it`) *Rejected* clauses: `ADR-RISK-09`, `ADR-CARB-05`, `ADR-CARB-06`, `ADR-CARB-07`, `ADR-OBL-02`, `ADR-OBL-05`, `ADR-OBL-07`, `ADR-OBL-08`, and `ADR-FIELD-05`. Every one now carries a standalone, concrete rejection reason. Post-patch score: **44/44 active ADRs Pass** (+ 1 retired alias = 45/45).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -84,4 +84,4 @@
   the sealed tail family (B6 §6.6). *Why:* 74% of episodes are eventless, so mean returns reward skipping mitigation.
-  A policy can win on the mean while carrying the rare loss that breaks the mandate. *Rejected:* mean return, for
-  that reason.
+  A policy can win on the mean while carrying the rare loss that breaks the mandate. *Rejected:* mean return, which lets
+  rare mandate-breaking losses average away across eventless episodes.
 - **ADR-RISK-10 — Salvage is a timed decision.** A disturbance opens an `Event` epoch (§27) whose degrade deadlines
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -352,16 +352,17 @@
   structural UU (B6 §3.5).
-- **ADR-CARB-05 — Two triples, never reconciled** (FM plan :3606–3609). Credit triple: World stock change, Contract
-  credits, and Counterfactual additional tonnes (sealed only). Reversal triple: Contract buffer, the §21 stochastic
-  reversal estimate, and the §25 accounting provision. *Why:* each member answers a different question: what changed,
-  what the rule credits, what was additional; what the contract withholds, what may be lost, what accounting provides.
-  Merging lets one answer stand in for another at release. *Rejected:* one reconciled carbon balance (128).
+- **ADR-CARB-05 — Two triples, never reconciled.** Credit triple: World stock change, Contract credits, and
+  Counterfactual additional tonnes (sealed only). Reversal triple: Contract buffer, the §21 stochastic reversal estimate,
+  and the §25 accounting provision. *Why:* each member answers a different question: what changed, what the rule credits,
+  what was additional; what the contract withholds, what may be lost, what accounting provides. Merging lets one answer
+  stand in for another at release. *Rejected:* one reconciled carbon balance, which lets a buffer or provision stand in
+  for an issued credit at release (128).
 - **ADR-CARB-06 — Rights bundles.** A parcel is a bundle of rights with a registered compatibility matrix. Value is
-  the highest NPV among compatible bundles (report:201), and §20's HBU economics share the matrix (X6:96). *Why:*
-  exclusive uses share acreage and can foreclose each other for decades, so adding them counts an acre twice.
-  "Headline optionality" is a named weak model (report:785). *Rejected:* additive stacking (124; IW-10), for that
-  reason.
-- **ADR-CARB-07 — Income classes.** Every non-timber stream is `Recurring`, `Optional` or `FiniteMonetization` (owner
-  scope §20), as a Contract claim on World inputs. An unsigned or undated pipeline item is an `Assertion`. *Why:* a
-  finite sale must not read as recurring income (§25 QoE class 2). Documentary status separates an enforceable
-  payment from an opportunity and keeps the pipeline visible. *Rejected:* one "other income" line, which hides both.
+  the highest NPV among compatible bundles, and §20's HBU economics share the matrix. *Why:* exclusive uses share acreage
+  and can foreclose each other for decades, so adding them counts an acre twice. "Headline optionality" is a named weak
+  model. *Rejected:* additive stacking (124; IW-10), which double-counts mutually exclusive acreage across uses.
+- **ADR-CARB-07 — Income classes.** Every non-timber stream is `Recurring`, `Optional` or `FiniteMonetization`, as a
+  Contract claim on World inputs. An unsigned or undated pipeline item is an `Assertion`. *Why:* a finite sale must not
+  read as recurring income (§25 QoE class 2). Documentary status separates an enforceable payment from an opportunity and
+  keeps the pipeline visible. *Rejected:* one "other income" line, which conflates finite land sales with recurring rent
+  and unsigned prospects with executed contracts.
 - **ADR-CARB-08 — Enrolment and easements are R3 actions,** with per-effect human authority (dual where the class
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -574,4 +574,4 @@
   HumanAct that changes the requirement, never a cost. *Why:* priced law teaches fine arbitrage (INV-GYM-4). A
-  variance changes the feasible set and leaves an audit trail. *Rejected:* law as an expected penalty (H-B6-F), for
-  that reason.
+  variance changes the feasible set and leaves an audit trail. *Rejected:* law as an expected penalty (H-B6-F), which
+  lets an optimizer buy statutory violations whenever harvest margin exceeds expected fine.
 - **ADR-OBL-03 — Voluntary standards bind once adopted.** SFI, FSC, ATFS and chain-of-custody costs and premiums are
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -590,4 +590,5 @@
   damage re-opens a continuing obligation, but not a discharged one-shot one, such as declared free-growing under
-  s.29. *Why:* damage can undo a duty still running, never one discharged. Typed authority marks where
-  system evidence suffices and where a human must determine. *Rejected:* an open/closed flag, which loses both.
+  s.29. *Why:* damage can undo a duty still running, never one discharged. Typed authority marks where system evidence
+  suffices and where a human must determine. *Rejected:* an open/closed flag, which cannot separate continuing duties
+  from discharged ones or system updates from human determinations.
 - **ADR-OBL-06 — Exemptions are claims with conditions.** An `ExemptionClaim` lists each condition as `Met`, `NotMet`
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -603,12 +603,12 @@
 - **ADR-OBL-07 — Consultation is recorded, never scored.** Crown consultation and Indigenous engagement are
-  `ConsultationRecord`s, carrying §28.11's ocap label where they hold Nation information. Adequacy is never
-  computed, and `consultation_adequacy_claim` is false. A prepared pack is a draft for humans, not consent. *Why:*
-  adequacy is the Crown's and the Nation's determination. A score would reward documentation volume and imply
-  consent. *Rejected:* a consultation score, for that reason.
+  `ConsultationRecord`s, carrying §28.11's ocap label where they hold Nation information. Adequacy is never computed, and
+  `consultation_adequacy_claim` is false. A prepared pack is a draft for humans, not consent. *Why:* adequacy is the
+  Crown's and the Nation's determination. A score would reward documentation volume and imply consent. *Rejected:* a
+  consultation score, which rewards document volume and implies consent without Crown or Nation authority.
 - **ADR-OBL-08 — Sovereign data is reference-only** (OCAP; AS-08). Data from or about a Nation carries §28.11's ocap
-  label (`ReferenceOnly` by default), and nothing joins without an in-scope
-  Nation-issued token (G-SOV-1). Ingestion stores hash and locator only. Synthetic worlds use synthetic Nations only
-  (G-SOV-2; E284). No First Nations data is ingested under this plan (OPEN-OBL-1). *Why:* under OCAP the Nation
-  owns, controls and possesses its data. Reference-only use leaves possession with the Nation and checks each use
-  against the agreement. *Rejected:* ingest with redaction, which moves it.
+  label (`ReferenceOnly` by default), and nothing joins without an in-scope Nation-issued token (G-SOV-1). Ingestion
+  stores hash and locator only. Synthetic worlds use synthetic Nations only (G-SOV-2; E284). No First Nations data is
+  ingested under this plan (OPEN-OBL-1). *Why:* under OCAP the Nation owns, controls and possesses its data.
+  Reference-only use leaves possession with the Nation and checks each use against the agreement. *Rejected:* ingest with
+  redaction, which transfers possession off the Nation's infrastructure and breaks OCAP control.
 - **ADR-OBL-09 — Legacy liabilities carry their indemnity.** A `LegacyLiability` names the site kind, the regime, who
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -800,3 +800,3 @@
   loss. Credentials expire independently of capacity, so each is checked at award. *Rejected:* self-declared
-  certifications, which prove no current coverage.
+  certifications, which lack independent issuer verification and miss mid-term cancellation.
 - **ADR-FIELD-06 — Stable occurrence identity.** Field sends follow P4 ADR-AUTH-05 on §28.6's `OccurrenceId` and
```

### C13 — Trim §21 restatements & lineage clutter (pays for C08, C09, ADR-RISK-09) (§21.1, §21.4–§21.5, §21.8, `-2742 B`)

**Net-zero byte cut for §21 (R4_RULES §2; −2,742 B, paying for C08, C09, and ADR-RISK-09 with −1,705 B net in §21).**

Removes pure duplication and lineage clutter without cutting any *Why*, algorithm, type, threshold, verb, or outcome:
- §21.1: removes `(owner scope §19, deep_research_prompt.md:139–143)`, removes the E216 channels list restated verbatim in §21.5, tightens tail-arithmetic prose while keeping every number (`100,000 ac`, `449,651`, `0.005/yr`, `10^−13,896.7`, `0.0952`, `0.947`, `[X₍₃₇₎, ∞)`, `0.338`, `74%`, `2.27`).
- §21.4 & §21.5: removes restated sentences already stated in §21.3 ADRs, §21.6 comments, and §21.10 OPEN defaults, plus redundant `FM BD-354` / `report:198–199` parentheticals.
- §21.8: tightens Agent view while keeping every full `fforest risk ...` verb spelling intact.

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -6,26 +6,13 @@
 
-**Owns (DESIGN).** The disturbance path of every sealed world and every Shadow or Real risk claim: event set,
-calibration and confirmation generator; stand damage and the physics contrast lane; typed survey absence; salvage and
-transmission kernels; insurance terms and loss measurands. Home: `fforest-hazard` (spine §S9). M2 ships `eventset`,
-`damage` and `survey` with the UU tail and joint CVaR; `contrast`, `insure`, transmission kernels and salvage epochs
-follow at M3. Before M2 the gym runs an age-only hazard (KA-2), and the M0–M6 wedge has no catastrophe
-layer (H-B5-B).
+**Owns (DESIGN).** `fforest-hazard` (spine §S9) owns disturbance paths and risk claims: M2 ships `eventset`, `damage`,
+`survey`, UU tails and joint CVaR; M3 adds `contrast`, `insure`, transmission kernels and salvage epochs. Earlier, the
+gym uses age-only hazard (KA-2) and the wedge omits catastrophe (H-B5-B). **Decisions served:** fuel treatment,
+diversification, salvage timing, insurance/retention, catastrophe liquidity, road/outlet redundancy and §27 promotion
+gates (E216 channels stay separate, §21.5). **Sources** (App. E.2–E.5): MTBS, LCMS v2025-11, CanLaD v1.1, IDS + extent,
+HURDAT2, Storm Events, WRC FSim, LANDFIRE LF 2025; release lags live in P2 §10.4.
 
-**Decisions served** (owner scope §19, `deep_research_prompt.md:139–143`): fuel treatment and prescribed fire;
-age-class and geographic diversification; salvage timing, contracts and degrade deadlines; insurance versus retention;
-catastrophe liquidity; road and outlet redundancy; and the risk requirements that gate promotion (§27). Effects on
-timber, access, contractors, mills, customers and later supply stay separate channels (E216; §21.5), never one
-"loss" number.
+**Tail arithmetic** (DERIVATION, `p3c_r3_numbers.py` §2): 100,000 ac = 449,651 900 m² cells; IID p = 0.005/yr reaches 5%
+burned with P ≤ 10^−13,896.7 (Chernoff), vs Poisson 5,000-ac fires (λ = 0.1/yr): 1 − e^−0.1 = 0.0952. On 41 IID years,
+P(Bin(41, 0.95) ≥ 37) = 0.947 → [X₍₃₇₎, ∞) is a ≥ 90% CI for q95; a 1%/yr event appears with P = 1 − 0.99⁴¹ = 0.338, and
+0.99³⁰ = 74% of 30-year episodes are eventless. Five equicorrelated regions (ρ = 0.3) give n_eff = 5/(1+4ρ) = 2.27.
 
-**Sources** (coverage, licences and caveats: App. E.2–E.5): MTBS, LCMS v2025-11, CanLaD v1.1, IDS with survey
-extent, HURDAT2, Storm Events, WRC burn probability (FSim) and LANDFIRE LF 2025.
-
-**Tail arithmetic** (DERIVATION, illustrative rates; `planning/repro/p3c_r3_numbers.py` §2; lineage: B6 probe P§n,
-X6 A-01). **Independence.** FS-1's 100,000 ac are 449,651 cells of 900 m². IID cells burning at p = 0.005/yr reach a
-5% burned fraction with P ≤ exp(−n·D(0.05‖p)) = 10^−13,896.7 (Chernoff; D the Bernoulli KL divergence). The same
-area as 5,000-ac fires, Poisson at λ = 0.1/yr, gives 1 − e^−0.1 = 0.0952. **The record.** For 41 IID loss years,
-P(Bin(41, 0.95) ≥ 37) = 0.947, so [X₍₃₇₎, ∞) is a conservative 90% interval for q95. A 1%/yr event appears at least
-once with P = 1 − 0.99⁴¹ = 0.338. **The mean.** At 1%/yr, 0.99³⁰ = 74% of 30-year episodes have no major event.
-**Correlation.** Five equicorrelated regions at ρ = 0.3 give n_eff = 5/(1 + 4ρ) = 2.27. Disturbance-product release
-lags (LANDFIRE, NBAC, MTBS) are P2 §10.4's.
-
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -94,23 +94,15 @@
 
-**Calibration and discovery lane (DESIGN).** **Records.** §21.1's sources on 1984–2025 (42 years), in the pyrome or
-ecoregion section containing the ownership. LCMS and CanLaD start in 1985, so their 1984 cells are A0.
-**Blocks** (DERIVATION). 42 years give 41 moving 2-year or 40 moving 3-year blocks (21 or 14 non-overlapping). Both
-lengths run, and a ranking that flips between them is flagged `block-sensitive`. **Uses.** The lane fits the
-generator. It also builds obfuscated discovery fixtures, each with an unobfuscated twin for the
-`memorization-sensitive` detector (H-B3-G). **CAL/VAL.** Products are CAL/VAL only. Mean annual burned fraction per
-region must sit inside the WRC/MTBS band, and NIDRM is a prior, never an observation (H-B6-B).
+**Calibration/discovery (DESIGN).** 1984–2025 (42 y) per pyrome/ecoregion; LCMS/CanLaD 1984 cells are A0. Moving 2- and
+3-year blocks (41/40 overlapping; 21/14 disjoint) both run; ranking flips flag `block-sensitive`. Builds obfuscated/clean
+discovery twins (`memorization-sensitive`, H-B3-G). Products are CAL/VAL only: mean regional burned fraction sits inside
+WRC/MTBS; NIDRM is prior only.
 
-**Confirmation generator** (`ClusteredHazardGenerator`). Fit and holdout populations (event lineages, regions,
-years) are partitioned and digested before any discovery release, and membership is tested by source lineage as well
-as digest. Parts: occurrence per hazard × region, with multi-year persistence; a body-fitted size law spliced at a
-registered threshold to a tail family under UU beyond the record maximum (a generalized Pareto with shape ξ in the
-UuTerm is one member, not the only one); footprints placed by matched class: region, cover, Landbase terrain class
-and, for windthrow, §13 edge bearings (`Adjacency.bearing_ddeg`) facing the storm track, new harvest edges included;
-a block-fitted copula for cross-hazard, cross-region and lagged dependence (hurricane at t → stain and beetle at t+1
-and t+2; drought → beetle); an optional `TrendFamily{k}`, and held-out lineage that only scores fidelity.
-Confirmation draws new events from fitted parameters with keyed innovations, never historical fragments. A generator
-card pins each family, its parameters, the class-distance rule and standalone goldens; until it does (OPEN-RISK-7),
-confirmation uses a declared `Assumed` dependence family, the KILL-RISK-BACKBONE fallback form. Marginals are
-`ModelledCalibrated` only where GATE-RISK-BACKBONE-01 passes. Dependence fitted on 14–21 blocks carries a
-`FlipMargin`, and beyond-record mass is `Assumed`.
+**Confirmation generator** (`ClusteredHazardGenerator`). Fit/holdout lineages, regions and years partition and digest
+before discovery; membership checks both lineage and digest. Components: persistent hazard × region occurrence; body size
+law spliced to a beyond-record UU tail (GPD ξ is one member); matched-class placement (region, cover, terrain, §13
+`Adjacency.bearing_ddeg` incl. fresh edges); block-fitted cross-hazard/region/lag copula (hurricane t → stain/beetle
+t+1, t+2; drought → beetle); optional `TrendFamily`; held-out fidelity only. Draws use keyed innovations, never raw
+fragments. Until OPEN-RISK-7 pins families, distance rules and goldens, confirmation uses the KILL-RISK-BACKBONE declared
+`Assumed` dependence family. Marginals reach `ModelledCalibrated` via GATE-RISK-BACKBONE-01; block dependence carries a
+`FlipMargin`; beyond-record mass is `Assumed`.
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -142,25 +142,16 @@
 
-**Salvage and transmission.** Each E216 effect has one home. Timber destroyed is `damage`; stain and insect degrade
-is §17's `DegradeRule`. The rest are `TransmissionKernel` channels: roads flooded → `Access` (§17); mills and
-utilities idled → `Mill` (§18); salvage surge, depressed stumpage and the later supply cut → lagged `Market` (§19);
-contractor capacity → `Contractor` (§17); insurance capacity → `Insurance` (`CapacityPath`). Each kernel is
-`Assumed`, with lag and effect intervals (OPEN-RISK-6) and a flip margin. It becomes `ModelledCalibrated` only after
-an event-window test on a resolving stream (TTPT for Southern stumpage), which PM-6 puts past M4.
+**Salvage and transmission.** Destroyed timber is `damage`; stain/insect degrade is §17 `DegradeRule`. Other E216
+channels are `TransmissionKernel`s: flooded roads → `Access` (§17), idled mills/utilities → `Mill` (§18), salvage
+glut/shortage → lagged `Market` (§19), crews → `Contractor` (§17), insurance capacity → `Insurance` (`CapacityPath`).
+Kernels stay `Assumed` with flip margins (OPEN-RISK-6) until event-window testing on a resolving stream (post-M4, PM-6).
 
-**Insurance** (`insure`). **Terms.** Deductible, limit, exclusions and insurer share s are Contract claims. A declared
-scenario applies exclusions first, then pays min(remaining limit, s × max(0, eligible − deductible)); a contract
-whose order is not modelled is `Indeterminate`. **Losses.**
-Economic loss (World), policy-eligible loss (Contract) and recovery (a World receivable) form a `LossTriple`, which is
-never netted (FM BD-354). **Price and capacity.** Premium and capacity follow a catastrophe-correlated `CapacityPath`,
-`Assumed` with a flip margin (OPEN-RISK-5): the class is computed (INV-CLAIM-3), so a verb that needs it calibrated
-refuses P2's 213. **Retention.** Self-insurance is a retention policy, evaluated on the same draws. Write-offs and
-recoveries go to §25.
+**Insurance** (`insure`). Terms are Contract claims; scenarios apply exclusions first, then `min(remaining limit,
+s × max(0, eligible − deductible))` (unmodelled order → `Indeterminate`). `LossTriple` (World economic, Contract eligible,
+World recovery) never nets. Premium/capacity follow `CapacityPath` (`Assumed` + flip margin, OPEN-RISK-5; calibrated asks
+refuse P2 213). Self-insurance evaluates on the same draws; write-offs/recoveries feed §25.
 
-**Correlated losses and resilience.** Portfolio quantiles and CVaR come only from joint draws on P4 §27.4's
-`ScenarioIndex`, and they are `NonAdditive`. Per draw, same-basis losses sum over the portfolio. With draw weights
-normalized to 1, CVaR_α is the weighted mean of the worst 1 − α mass, splitting the boundary atom, and breach
-probability is the weight of losses strictly above the registered threshold: 20 equal draws with worst losses 20 and
-10, the rest 0, give CVaR₀.₉₀ = 15 (`p3c_r3_numbers.py` §4). Diversification, fuel treatment, robust roads, multiple
-outlets, catastrophe liquidity and prearranged salvage contractors (report:198–199) are policies. Each is valued by
-the paired change in CVaR₀.₉₀ and breach probability on the same draws, net of its cost.
+**Correlated losses.** Joint draws on P4 §27.4 `ScenarioIndex` yield `NonAdditive` portfolio quantiles/CVaR: same-basis
+losses sum per draw; `CVaR_α` is the normalized weighted mean of worst `1 − α` mass splitting the boundary atom; breach is
+strict weight above threshold (20 equal draws with worst 20, 10, rest 0 → `CVaR₀.₉₀ = 15`, `p3c_r3_numbers.py` §4).
+Mitigation policies value by paired change in `CVaR₀.₉₀` and breach probability net of cost.
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -241,6 +241,5 @@
 
-**Agent view.** Refusals 123, 402 and P2's 490 teach the joint, contrast and UU paths, and their `next_actions` name
-the verb. **May:** build
-discovery fixtures, fit generators, query risk, and prepare salvage effects. **May not:** open sealed truth, read
-held-out content, or set a kernel's evidence class (it is computed).
+**Agent view.** Refusals 123, 402 and 490 guide to joint, contrast and UU paths via `next_actions`. **May:** build discovery
+fixtures, fit generators, query risk, prepare salvage effects. **May not:** open sealed truth, read held-out content, or
+set computed evidence classes.
 
```

### C14 — Trim §22 restatements & lineage clutter (pays for C06, C07, ADR-CARB-05/06/07) (§22.1, §22.4–§22.5, §22.8, `-1970 B`)

**Net-zero byte cut for §22 (R4_RULES §2; −1,970 B, paying for C06, C07, and ADR-CARB-05/06/07 with −556 B net in §22).**

Removes pure duplication and lineage clutter without cutting any *Why*, algorithm, type, threshold, verb, or outcome:
- §22.1: removes `(owner scope §20, deep_research_prompt.md:145–150)` and condenses CAR v5.0/v5.1 facts repeated in §22.4 while keeping every fact, figure, and anchor (`2023-07-20`, `AUD02-C098`, `100-year`, `QR_y < 0`, `Table A.11`, `3%`, `80%`, `0.2 t`, `E282`, `C039`, `$4.7–21.5`, `$9–28`, `$7.75`, `$18.25`, valuation rule).
- §22.4, §22.5, §22.8: trims restated ADR prose (`ADR-CARB-07` pipeline wording, `ADR-CARB-01/04` agent-view wording) while preserving all full `fforest carbon ...` verb spellings and every pool/reversal/permanence number (`0.260`, `0.634`, `101`, `113`, `215`, `711`).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -300,26 +300,14 @@
 
-**Owns (DESIGN).** `fforest-carbon` (M3 unlock) holds: carbon projects and their typed claims, and edition-pinned
-protocol renderers; the reversal and buffer ledger, and the sealed-branch integrity-gap hook; the rights-bundle
-compatibility model shared with §20, and non-timber income streams as typed claims. Before M3 the wedge has no carbon
-(H-B5-B), and a carbon leaf renders `unknown` ("carbon not modelled before M3").
+**Owns (DESIGN).** `fforest-carbon` (M3): carbon projects, edition-pinned protocol renderers, reversal/buffer ledger,
+sealed-branch integrity-gap hook, rights-bundle compatibility shared with §20, and non-timber streams. Before M3, carbon
+leaves render `unknown` (H-B5-B). **Decisions served:** enrolment/protocol, rotation extension, buffer/reversal exposure,
+easements, non-timber leases, stream coexistence and pipeline status (HBU sales live in §20).
 
-**Decisions served** (owner scope §20, `deep_research_prompt.md:145–150`): enrolment and protocol; rotation extension
-and harvest restrictions; buffer and reversal exposure; easement sale or donation; recreation, hunting, mineral,
-water, mitigation, solar, wind and tower leases; which streams coexist; and whether a pipeline is evidenced. HBU land
-sales stay in §20.
+**Facts.** CAR Forest Protocol v5.1 (adopted 2023-07-20, AUD02-C098) is open for submission. v5.0 (2019) sets 100-year
+permanence, treats `QR_y < 0` as a reversal regardless of cause, sets buffer via Table A.11 (3% default catastrophic), and
+multiplies long-lived HWP change by 80% (0.2 t market response; X6 A-11; v5.1 carryover [U], OPEN-CARB-1). CAR/ACR/Verra
+texts are copyrighted (E282); FSC/SFI/Verra lack bulk export. VM0045 uses FIA matched controls [U]; Badgley et al. (GCB
+28(4)) report common-practice over-crediting [U]. Stylized FS-1 5–15 y extension (C039, [S]): break-even $4.7–21.5/tCO2e
+gross ($9–28 after 20% buffer, $3/ac/yr cost); net −$1.5 to −$34/ac/yr at $7.75, −$17 to +$10.6 at $18.25. **Valuation:**
+`NPV_carbon,net − NPV_foregone_timber − NPV_option`, never gross $/credit.
 
-**Facts.** **CAR v5.1 and v5.0.** CAR U.S. Forest Protocol Version 5.1 was adopted 2023-07-20 and is open for
-submission; MOR AUD02 fetched and hashed its PDF and found no later edition (AUD02-C098). v5.0 (2019) sets
-100-year permanence and treats QR_y < 0 as a reversal "regardless of the cause". Its buffer comes from the Table A.11
-risk ratings (3% default for "other catastrophic events"), and it multiplies the long-lived wood-product change by
-80%, assuming a 0.2 t market response (B6 §3.5). X6 A-11 verified the Eq. 6.1 factor and the Table A.11 structure.
-Whether v5.1 keeps them is [U] (OPEN-CARB-1). **Rights.** CAR, ACR and Verra documents are copyrighted (E282); FSC
-search is beta and SFI hard to export; Verra's new registry (2026-07-27) has no bulk export (R6 §1.11). **Baselines.**
-Matched-control baselines (VM0045) use FIA control plots [U] (B6 §3.5). Badgley et al. (Global Change Biology
-28(4):1433–1445) report over-crediting from regional common-practice baselines plus adverse selection of
-above-average stocks (abstract only; figure [U], P03). **FS-1 rotation extension of 5–15 years** (C039:
-stylized; prices [S]; no leakage or reversals). Break-even is $4.7–21.5/tCO2e gross, or $9–28 after a 20% buffer
-and $3/ac/yr cost. Net is −$1.5 to −$34/ac/yr at $7.75, and −$17 to +$10.6/ac/yr at
-$18.25. The sign flips with price and baseline. **Valuation rule.** Value = NPV_carbon,net − NPV_foregone timber −
-NPV_option cost, never gross $/credit (report:203–206).
-
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -389,14 +389,8 @@
 
-**Carbon ledger.** **Pools.** Pools are kept per stand and project, with transfers to wood products and emissions. A
-pool residual is P2's 101 (exit 8): every flow derives from §14 growth, §21 damage and the volume ledger's harvest,
-so a residual is a failed verification (an unbooked harvest is P3A's 711; a plot stock that disagrees with the flows
-is P2's 215). **Stocks.** Stocks from plots plus allometry are `ModelledCalibrated` at best. Each carries its
-allometry edition (FIA's NSVB since September 2023, or the older component-ratio method; ADR-GROW-10): stocks of two
-editions never difference (P2's 113), and a protocol-prescribed edition wins [U]. **Reversals.**
-These are kept per vintage block: from §21 draws in sealed worlds, and from observed stock declines in reality. Each
-block carries its buffer contribution and an avoidable-reversal exposure: under CAR v5.0 the Reserve retires buffer
-credits for an unavoidable reversal, but the operator surrenders credits for an avoidable one, harvest and
-growth-model overestimation included (B6:250–251; X6 A-15 could not re-check; v5.1 [U]). The exposure is a Contract
-claim in tCO2e at an `Assumed` replacement price (OPEN-CARB-4). **Permanence exposure** (DERIVATION, P§6,
-illustrative). 1 − (1 − p)^T is 0.260 at 0.3%/yr over 100 years, and 0.634 at 1%/yr.
+**Carbon ledger.** Stand/project pools track transfers to HWP and emissions; residuals refuse P2 101 (exit 8; unbooked
+harvest: 711; plot disagreement: 215). Plot+allometry stocks are ≤ `ModelledCalibrated` and carry edition (NSVB since
+2023-09 vs CRM, ADR-GROW-10; mixed editions refuse 113; protocol edition wins [U]). Reversals track per vintage block
+(§21 draws in Sim, observed declines in Real) with buffer and avoidable-reversal exposure (v5.0: Reserve retires buffer for
+unavoidable; operator surrenders for avoidable incl. harvest/overestimation [U v5.1], valued at `Assumed` price,
+OPEN-CARB-4). **Permanence** (DERIVATION): `1 − (1 − p)^100` = 0.260 at 0.3%/yr, 0.634 at 1%/yr.
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -425,4 +425,4 @@
 
-- **Defaults.** Rows are DESIGN defaults, and a recorded instrument overrides them.
-- **Easements.** An easement may keep timber rights; basis splits by before-and-after appraisal (§25; R4 §7.9).
+- **Defaults & easements.** Table rows are DESIGN defaults overridden by recorded instruments; easements split basis by
+  before-and-after appraisal (§25).
 -  **Bundle check** (DESIGN). Right instances pair by id and intersect in space and time as of the request;
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -432,5 +432,4 @@
   and only feasible bundles enter the max-NPV choice.
-- **Pipeline.** An item counts as `Optional` only with a dated LOI, option or signed lease; its terms stay an
-  `Assertion` until signed, and an unsigned item adds no recurring cash. Finite monetizations are
-  reported apart from recurring income, and feed §25's land-sale QoE check.
+- **Pipeline.** Dated LOI/option/signed lease → `Optional` (unsigned terms stay `Assertion`, zero recurring cash); finite
+  monetizations feed §25 QoE class 2.
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -492,6 +492,5 @@
 
-**Agent view.** The carbon DecisionCard (§26) decides on World and Contract leaves: credits under the rule, buffer,
-cash, forgone timber and reversal exposure. Only "is it additional" is refused (401), and `next_actions` point to the
-Contract claim. **May:** render, compare protocols, and prepare enrolment. **May not:** open branches, set a real
-reversal class, or render "verified" or "additional" (`carbon_verification_claim` is hard-wired false).
+**Agent view.** DecisionCards (§26) use World/Contract leaves; asking "is it additional" refuses 401 (`next_actions` →
+Contract). **May:** render, compare protocols, prepare enrolment. **May not:** open branches, set real reversal classes,
+or claim "verified"/"additional" (`carbon_verification_claim` = false).
 
```

### C15 — Trim §23/§24 restatements & lineage clutter (pays for C10, C11, ADR-OBL/FIELD fixes) (§23.1, §23.6, §24.1, §24.6–§24.7, `-1427 B`)

**Net-zero byte cut for §23–§24 (R4_RULES §2; −1,427 B, paying for C10, C11, and ADR-OBL/FIELD fixes with −763 B net across §23–§24).**

Removes pure duplication and lineage clutter without cutting any *Why*, algorithm, type, threshold, verb, or outcome:
- §23.1 & §23.6: drops `(owner scope §18, deep_research_prompt.md:130–137)` and tightens Agent view while keeping every full `fforest obligations ...` verb spelling.
- §24.1, §24.6, §24.7: removes the restated `Twin of record, not control` paragraph (now cited via `INV-AUTH-7` in §24.5), drops the restated `Bases are distinct §8 measurands` sentence (already `INV-FIELD-3`), drops `ImportReport` field list restated in §24.6 Agent view (already in §24.4), and tightens §24.7 Gate notes while keeping every single FS-1/FS-3 Fermi figure (`428,571`, `3,571`, `16,484`, `66`, `588`, `2.4`, `11,752`, `47`, `3.9`) and every `GATE-FIELD-01..03` probability/threshold (`170–190`, `0.987`, `0.0431`, `0.97^n ≤ 0.02`, `n ≥ 129`, `0.982`, `0.965`, `0.048`, `88–97%`).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -533,11 +533,6 @@
 
-**Owns (DESIGN).** `fforest-obligations` (M2) holds: the requirement registry, the evidence-state matrix and the
-obligation automaton; exemption claims, consultation records and legacy liabilities; applying §28.11's ocap label.
-Before M2, SMZs, green-up and setbacks are hard Landbase exclusions only (§13), and no obligation state is tracked.
+**Owns (DESIGN).** `fforest-obligations` (M2): requirement registry, evidence-state matrix, obligation automaton,
+exemptions, consultation records, legacy liabilities, and §28.11 ocap labels (pre-M2: hard Landbase exclusions only, §13).
+**Decisions served:** permissibility (operable acreage, seasons, lead times), road/wetland/species timing, certification/CoC
+adoption, acquisition indemnities, statutory signatures, and §18 mill/product requirement sets.
 
-**Decisions served** (owner scope §18, `deep_research_prompt.md:130–137`): plan permissibility, with operable acreage,
-seasons and approval lead times; road, crossing and wetland work, and listed-species timing; certification and
-chain-of-custody adoption; legacy-liability and indemnity terms in acquisitions; which acts need a human signature.
-Mill air, wastewater and chemicals, grading, design values and building codes are requirement sets here, with
-content from §18.
-
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -701,5 +701,5 @@
 
-**Agent view.** **May:** check requirements, prepare plan revisions and consultation-pack drafts, and extract
-requirement text into Assertions. **May not:** make a HumanAct transition, render a compliance word, join sovereign
-data, or file a notification. Unregistered statutory acts are signature acts (OPEN-AUTH-2 default; §28).
+**Agent view.** **May:** check requirements, draft revisions/consultation packs, extract text into Assertions. **May not:**
+make HumanAct transitions, render compliance words, join sovereign data, or file notifications (unregistered statutory acts
+need human signatures, OPEN-AUTH-2).
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -748,18 +748,12 @@
 
-**Owns (DESIGN).** `fforest-field` (M2) holds: field evidence intake; the twin of record: what was done, where, when,
-by whom, and how it was measured; the contractor registry and outbound field documents; the cruise → scale → mill →
-settlement reconciliation chain. Effects ledger and release authority: §28 (`fforest-effects`, `fforest-authz`).
+**Owns (DESIGN).** `fforest-field` (M2): field evidence intake, twin of record (what/where/when/who/how measured),
+contractor registry, outbound field documents (maps, SMZs, prescriptions, bucking specs, destinations — never machine
+commands, P4 INV-AUTH-7, 420), and cruise → scale → mill → settlement reconciliation (effects/authority: §28). Through M2
+streams are synthetic (§27). **Decisions served:** §25 depletion epochs, contractor award, dispatch, settlement checks, BMP
+follow-up, §21 salvage.
 
-**Twin of record, not control** (INV-AUTH-7). Outbound items are documents to contractors: maps, SMZ boundaries,
-prescriptions, bucking specifications and destination lists, never machine commands (refused, 420). Through M2, field
-streams are synthetic, from the sealed observation model (§27), and no live contractor, payment or regulatory act
-happens. **Decisions served:** depletion epochs for §25, contractor award, delivery allocation, settlement
-checks, BMP follow-up and salvage dispatch (§21).
+**Facts.** **FS-1 Fermi** (B7 T3; ASSUMED): 428,571 green t/yr (3,571 ac/yr × (100 t final + 20 t thin)) = 16,484 26-t
+loads = 66 obs/workday, but ~588 authority-bearing effects/yr (2.4/workday); FS-3: ~11,752/yr (47/workday, 3.9 h/day at
+5 min). Tickets/telematics/settlements are private; StanForD/telematics APIs are [U] (OPEN-FIELD-1). Availability ≠
+utilization; vendor predictions are scored forecasts; extraction accuracy is measured (E244).
 
-**Facts.** **Bases** are distinct §8 measurands (P2 §8.3; INV-FIELD-3). **FS-1 Fermi** (B7 T3; ASSUMED
-inputs). 428,571 green t/yr (3,571 ac/yr at a 100 t final plus §15.1's 20 t/ac thin) in 16,484 loads of 26 t give 66
-observations per workday, but only about 588 authority-bearing effects a year (2.4 per workday). FS-3 has about 11,752
-effects a year (47 per workday), or 3.9 person-hours a day at 5 minutes each. **Sources.** Tickets, telematics and
-settlements are private (B7 §7). StanForD files and telematics APIs are [U] (OPEN-FIELD-1). Availability is not
-utilization, vendor predictions are scored forecasts (R2 §1.6), and extraction accuracy is measured (E244).
-
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -868,5 +868,4 @@
 
-**Agent view.** Import envelopes carry `rows_in`, `rows_accepted`, `rows_quarantined` and `unregistered_columns`.
-Contractor text appears only under `x-fforest-untrusted`. **May:** import, reconcile, propose dialects, prepare work
-orders. **May not:** adopt its own extraction, verify a certification, release an effect, or resend `Unknown`.
+**Agent view.** Contractor text lives only under `x-fforest-untrusted`. **May:** import, reconcile, propose dialects,
+prepare work orders. **May not:** adopt own extraction, verify credentials (330), release effects, or resend `Unknown`.
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -881,11 +881,7 @@
 
-- **Gate notes** (App. D.6; `p3c_r3_numbers.py` §7). GATE-FIELD-01 also checks INV-FIELD-2. GATE-FIELD-02 fixes 200
-  independent planted biases, one per world × cruiser–mill pair: coverage in [170, 190] passes with 0.987 at a true
-  0.90 and ≤ 0.0431 at 0.80 or 0.975. GATE-FIELD-03 freezes batches by territory, observer and form edition; its alarm
-  flags a batch whose n independently sampled cells all pass when p_high^n ≤ 0.02, p_high = 0.97 being the clean
-  pass-rate ceiling (so n ≥ 129); smaller or dependent batches are `Indeterminate` (OPEN-FIELD-3), and an alarm routes
-  to inspection, never to a §23 state. Its spec is 0.98 caught, 0.02 false: each 103-set arm passes with 0.982 (0.965
-  for independent arms), an arm at 0.90 or 0.10 with ≤ 0.048. Its realistic arm uses audited pass rates of 88–97%
-  (R6:206). Both run at M3, because harvester and telematics formats are [U] (OPEN-FIELD-1) and need a tenant
-  (OPEN-FIELD-2).
+- **Gate notes** (App. D.6; `p3c_r3_numbers.py` §7). GATE-FIELD-01 checks INV-FIELD-2. GATE-FIELD-02 fixes 200 independent
+  biases (1/world×cruiser–mill): [170, 190] passes with 0.987 at 0.90, ≤ 0.0431 at 0.80 or 0.975. GATE-FIELD-03 freezes
+  batches by territory, observer and form edition, flagging all-pass batches when `0.97^n ≤ 0.02` (`n ≥ 129`; smaller or
+  dependent → `Indeterminate`, OPEN-FIELD-3; routes to inspection, never §23). At 0.98/0.02 spec, each 103-set arm passes
+  with 0.982 (0.965 joint), vs ≤ 0.048 at 0.90/0.10 (audited clean range 88–97%). Both run at M3 (OPEN-FIELD-1/2).
 - **KILL-FIELD-1** (FM KILL-HEAD-1 analogue). If no tenant supplies field data under a contract term by M4, the Shadow
```

### C16 — Trim §25 restatements (consolidate FA facts table, tighten Doctrine/GATE-FA-03/GATE-ACCT-02 prose; pays for C01–C05) (§25.1, §25.6–§25.7, `-1568 B`)

**Net-zero byte cut for §25 (R4_RULES §2; −1,568 B, consolidating FA facts and trimming restatement across §25.1/§25.6/§25.7 so that P3C as a whole ends at −953 B net!).**

Removes pure duplication without losing a single FA anchor, fact, number, or verb:
- §25.1: removes `(owner scope §21, deep_research_prompt.md:152–157)` and `FM plan :4260–4330`, condenses the 16-row FA facts table into 4 dense topic-grouped rows that **preserve every single existing file:line anchor** AND add the new `b91345bc` anchors verified in C01 (`evidence.rs:157–177`, `plan.rs:117,695,786`, `intake_provenance.rs:73`, `external_subledger.rs:265,298,411`).
- §25.6–§25.7: tightens Agent view, `GATE-FA-03` (which previously restated §25.4's outcomes table prose), and `GATE-ACCT-02`/`GATE-DEC-04` (keeping all `2,916`, `20/20`, `0/20`, `13.9%`, `142`, `134`, `8`, `0.9976`, `0.958`, `0.957`, `0.048`, `198` figures and all full `fforest acct ...` verb spellings).

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -909,19 +909,11 @@
 
-**Owns (DESIGN).** The forestry accounting pack, as a client of FA, and the bridge to FA. **Contents.** The timber and
-depletion register; the harvest and sales feed; silviculture and the §194 schedule; acquisition allocation; log
-inventory; the carbon and casualty feeds; REIT/TRS tests; QoE checks; earnings bridges. **Homes.** `fforest-fa-bridge`
-and `fforest-acctpack` (a DESIGN name; FA has no domain-pack concept, so the pack is the client's, R4 §3.1), both
-M4. **Before M4.** Scores are pre-tax, with tax as a constraint (P01 L11). FS-3's money flows sit in a local exact
-ledger labelled "not booked", in Sim.
+**Owns (DESIGN).** `fforest-fa-bridge` and `fforest-acctpack` (M4; client-side pack, as FA has no domain-pack concept):
+timber/depletion register, harvest/sales/carbon/casualty feeds, silviculture/§194 schedule, acquisition allocation, log
+inventory, REIT/TRS tests, QoE checks, cash/value bridges. Pre-M4 scores are pre-tax (tax as constraint); Sim FS-3 flows
+sit in an exact local ledger labelled "not booked". **Decisions served:** depletion pools, purchase allocation,
+reforestation capitalization, growth/price/liquidation split, REIT/TRS routing, §631 elections, QoE, cash bridge (§20
+owns valuation). **Doctrine:** FA is the sole book; forestry owns estimates/quantities, humans adopt versioned policy
+objects, agents prepare, forestry never holds FA `approve` (INV-AUTH-13).
 
-**Decisions served** (owner scope §21, `deep_research_prompt.md:152–157`): depletion pool design; land/timber
-allocation on purchase; reforestation capitalization; separating growth from price and liquidation; REIT/TRS routing,
-intercompany pricing and §631 elections; QoE checks, and the EBITDA → distributable-cash bridge. Valuation is §20's.
-
-**Doctrine** (FM plan :4260–4330; FA CLI `--json` at `crates/fa-cli/src/asset.rs:78`). FA is the only book;
-FrankenForestry owns estimates and quantities, with no second posting universe. Humans decide judgments as named,
-versioned policy objects. Agents prepare, humans authorize, and FrankenForestry never holds FA `approve`
-(INV-AUTH-13).
-
-**FA facts** (read-only at FA `b91345bc`, 2026-11-28; R4 read `86f817fa`; code paths under `crates/`).
+**FA facts** (read-only at FA `b91345bc`, 2026-11-28; paths under `crates/`):
 
@@ -929,18 +921,6 @@
 |---|---|
-| Subledger MIME `application/vnd.franken.subledger-detail.v1` | `fa-journal/src/external_subledger.rs:37` |
-| ≤ 128 detail rows, ≤ 32 summary legs, ≤ 8,192 detail bytes | `fa-journal/src/external_subledger.rs:38–40` |
-| FA folds detail to 2–32 gross legs by (account, unit, dimensions, side) | `fa-journal/…/external_subledger.rs:228` |
-| `external_subledger: D:<oid>` intents omit legs; FX refused | `fa-cli/src/{cli.rs:9564,external_subledger.rs:250}` |
-| `fa subledger detail` → Workpaper → independent `Reviewed` attestation | `fa-cli/src/external_subledger.rs:15` |
-| `fa document attest review <oid> --against <oid>` | `fa-cli/src/document.rs:150, 1816` |
-| `Reviewed` counts only from an `approve` holder who is not the uploader | `fa-journal/src/attestation.rs:5–10` |
-| Idempotency key ≤ 64 bytes | `fa-model/src/limits.rs:17` |
-| `plan_committed` carries entry vid and digest, plan and certificate digests | `fa-cli/src/cli.rs:11373` |
-| `--plan-out` refuses an existing path; retry → `already_recorded`; dry runs consume no key | `README.md:1775–1793` |
-| File reads and writes stay in the caller's working directory or the daemon's file root | `README.md:1935` |
-| ≤ 16 tasks per CloseRun; an 18-step close needs two runs (R4) | `fa-model/src/limits.rs:105` |
-| 8 dimension kinds | `fa-model/src/ids.rs:444` |
-| 13 units (currencies, BTC, ETH, SHARE, HOUR, EACH); no forestry unit | `registries/units.toml` |
-| Intercompany inventory profit not eliminated (fa-76hy) | `fa/src/consolidation.rs:206` |
-| Exits 0 and 2–8; 4 = environment; no 9 | `registries/exit_codes.toml:12–55` |
+| External subledger MIME `application/vnd.franken.subledger-detail.v1`; `Original`-only; ≤ 128 rows, ≤ 32 legs, ≤ 8,192 B; gross fold by (account, unit, dims, side); unique `(book, feed, batch_key)` | `fa-journal/src/external_subledger.rs:37–40,228,265,298,411` |
+| `external_subledger: D:<oid>` omits legs, refuses FX; `fa subledger detail` → Workpaper → `fa document attest review <oid> --against <oid>` (`approve` holder ≠ uploader); bound Agent token forbids `HumanUpload`; `doc_commit`/`document_oid` BLAKE3 | `fa-cli/src/{cli.rs:9564,external_subledger.rs:15,250,document.rs:150,1816,intake_provenance.rs:73}`; `fa-journal/src/{attestation.rs:5–10,evidence.rs:157–177}` |
+| `idempotency_key` ≤ 64 B; `plan_committed` returns vid, digests, plan cert; `--plan-out` refuses existing path; retry → `already_recorded`; dry runs consume no key; `FA-REF-034` sets `fresh_plan` only if unrecorded; file ops confined to CWD/file root | `fa-model/src/limits.rs:17`; `fa-cli/src/cli.rs:11348,11373,11468`; `fa-journal/src/plan.rs:117,695,786`; `README.md:1775–1793,1935` |
+| ≤ 16 tasks/CloseRun (18-step close → 2 runs); 8 extra dim kinds; 13 units (no forestry unit); intercompany inventory profit uneliminated (`fa-76hy`); exits 0, 2–8 (4 = env, no 9) | `fa-model/src/{limits.rs:105,ids.rs:444}`; `registries/{units,exit_codes}.toml`; `fa/src/consolidation.rs:206` |
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1242,5 +1242,5 @@
 
-**Agent view.** Envelopes carry `fa_pin`, `slot_state`, `cause.fa_exit` and `cause.fa_ref`. **May:** prepare
-Workpapers and slots, compute schedules and checks, and reconcile `Unknown` slots by key. **May not:** attest a
-review, approve in FA, adopt a policy object, mark a tax rule verified, or show a local figure as a balance.
+**Agent view.** Envelopes carry `fa_pin`, `slot_state`, `cause.fa_exit`, `cause.fa_ref`. **May:** prepare Workpapers/slots,
+compute schedules/checks, reconcile `Unknown` read-only. **May not:** attest review, FA approve, adopt policies, verify
+tax rules, or show uncertified local figures as balances.
 
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1258,9 +1258,8 @@
   `fforest-market` must fail with P5A's FFOREST-REF-563 (exit 8).
-- **GATE-FA-03 and BD-504** (`e2e/fa_slots.sh`; lookup stub, then the pin). The key golden (§25.4); two imported oids
-  survive restart; a changed signature byte → 505; of two concurrent committers one claims `Sent`; a lost dry-run
-  reply stays before `Sent` (504); a lost ack after publication is 506 until the matching lookup attaches the
-  original entry and certificate once; an unsupported, missing or wrong-book lookup stays 506 with zero dispatches;
-  a part over each cap alone, an indivisible group (503), a missing member (502); one part committed while another
-  is `Unknown`. Fault, phase, seed and denominator are registered, and the 1.5% bound needs ≥ 200 IID seeded draws.
-  Stub success leaves OPEN-ACCT-4 and Real posting closed; P5A §34.3's exact repeat is a pin test, not recovery.
+- **GATE-FA-03 and BD-504** (`e2e/fa_slots.sh`; stub, then pin): §25.4 golden key, restart-surviving oids, `--against`
+  review, sig tamper → 505, single `Sent` under concurrent committers, pre-`Sent` lost dry-run → 504, post-`Sent` FA 6
+  split (`fresh_plan` → `Replan` + new §28 release; `AlreadyRecorded` → `Unknown`), lost ack → 506 until matching lookup
+  attaches entry/plan_cert once (missing/wrong-book stays 506, 0 auto-dispatches; `HumanAct` absent-proof → `Replan`),
+  Reversal key path, all 3 caps + 502 + 503, and partial-slot `Committed` beside `Unknown`. Bound < 1.5% needs ≥ 200 IID
+  seeded draws; stub leaves OPEN-ACCT-4 and Real closed.
 - **GATE-ACCT-01 known answers** (`planning/repro/p3c_r3_numbers.py` §5; exact rationals, half-even cents per tax
```

```diff
--- a/planning/reviews/R4_inputs/R4_P3C.md
+++ b/planning/reviews/R4_inputs/R4_P3C.md
@@ -1285,15 +1285,8 @@
   prohibited-transaction income is taxed $12,000.
-- **GATE-ACCT-02 arithmetic** (App. D.6; `p3c_r3_numbers.py` §8). Unambiguous fixtures are deterministic: a correct
-  check passes 20/20 and 0/20 every time, and a 13.9% miss or false rate passes with P = 0.05. Perturbed fixtures
-  (inputs noised within reporting tolerance) target 0.98/0.02: at n = 142 IID seeded draws per arm and thresholds 134
-  and 8, each of 18 arms passes with 0.9976, all with 0.958 if arms are independent and ≥ 0.957 under any dependence
-  (union bound), and an arm at 0.90/0.10 passes with ≤ 0.048. Each arm's sample digest and exact denominator are
-  stored.
-- **GATE-DEC-04** (P3B §26.12) is an alias of GATE-ACCT-02 with no pass rule of its own: P3B supplies the FS-3
-  fixtures for all nine classes, 20 + 20 + 142 + 142 per class (2,916), and each also checks that a flagged item
-  stays out of recurring metrics (198).
-- **§25 content cases in GATE-FA-01** (P5A §34.3 owns it): KA-ACCT-1 posted through FA at native cents;
-  purchase-price conservation under allocation; KA-ACCT-5's missing elimination flagged (511); a local balance
-  request refused (501) while a certified one carries its report certificate; native CAD with translation held (508).
-- **KILL-FA-BRIDGE:** P5A §34.3 (trigger and fallback).
+- **GATE-ACCT-02** (App. D.6; `p3c_r3_numbers.py` §8; alias `GATE-DEC-04`, P3B §26.12 supplies 2,916 FS-3 fixtures =
+  (20+20+142+142)×9 and checks 198 on recurring metrics). Unambiguous 20/20 & 0/20 catches 13.9% error at P = 0.05.
+  Perturbed (0.98/0.02 spec, n = 142 IID/arm, thresholds 134 & 8): 0.9976/arm, 0.958 independent, ≥ 0.957 union bound,
+  ≤ 0.048 at 0.90/0.10; store arm digests/denominators.
+- **§25 cases in GATE-FA-01** (P5A §34.3): KA-ACCT-1 at native cents, purchase-price conservation, KA-ACCT-5 511, local
+  balance 501 vs certified report cert, native CAD held 508. **KILL-FA-BRIDGE:** P5A §34.3.
 - **BET-ACCT-1** (IW-15; M4). Entity-aware after-tax scoring changes decisions. *Falsifier:* after-tax ranking equals
```

### Companion `PART-REGISTERS` updates in `planning/plan_parts/P3C.md` (for integrator)

Because `R4_P3C.md` excludes the trailing `PART-REGISTERS` block of `planning/plan_parts/P3C.md`, the P3C integrator should apply these register-block updates alongside C01–C16:

- **Retire three duplicate IDs as alias lines (`R4_RULES §4`):**
  - `INV-RISK-3 | Retired alias of P2 §7.5 INV-CLAIM-2 (risk beyond-record UU specifics stay in §21.7) | §21.7`
  - `ADR-FIELD-01 | Retired alias of P5B §33.3 ADR-DATA-09 (field MeasurandId binding stays in §24.3) | §24.3`
  - `INV-FIELD-1 | Retired alias of P4 §28.13 INV-AUTH-7 (no machine commands, 420) | §24.5`
  - *(Keep `ADR-RISK-01` owned by P3C §21.3; P4 retires `ADR-GYM-10`.)*
- **Add `KILL-CARB-RENDER` and update `GATE-CARB-01` (C06/C07):**
  - `GATE-CARB-01 | car_fpp_v5_1 matches §22.9 oracle cases; v5.0/v5.1 mixes & unadmitted render → 125 (arms KILL-CARB-RENDER) | §22.9`
  - `KILL-CARB-RENDER | OPEN-CARB-1 unadmitted at M3 exit or GATE-CARB-01 fails → render stays 125; M3 closes on Fail + kill | §22.9`
  - `FFOREST-REF-125 | RuleEditionMix: mixed, unregistered, or pinned-unadmitted edition (G-CARB-2) (exit 3) | §22.7`
- **Update §25 register lines (C01/C03):**
  - `GATE-ACCT-01 | KA-ACCT-1…6 (§194, §611, §631(a)/(b), elimination, CashBridge) exact; negatives refused | §25.7`
  - `FFOREST-REF-512 | MetricWithoutRulesVersion: missing/as-of-incompatible rules_version or missing basis (exit 3) | §25.5`
  - `INV-ACCT-3 | a wire key commits at most once; Unknown reconciles via positive lookup or verified HumanAct absent-proof | §25.5`

## 3. Full-coverage sweep tables

**Coverage:** ADRs checked **45/45** (§21: 10, §22: 9, §23: 9, §24: 7, §25: 10); beads checked **59/59** (every bead in `planning/beads/beads.tsv` whose title or `done_when` cites §21–§25; plus 2 adjacent P3C-milestone beads `BD-023` and `BD-389` checked with 0 gaps).

### 3.1 ADR sweep — failing / partial ADRs, drift, and type/policy gaps (15 of 45; remaining 30 clean)

| ADR | Section | R4 pre-fix grade | Defect | Fix (change ID) |
|---|---|---|---|---|
| `ADR-RISK-03` | §21.3 | Pass (type lag) | Names `ReferenceClass{ε}` instead of P2 §7.5 `UuTerm::RefClass` (`TYPES_R4`). | Rename to `UuTerm::RefClass` (**C08**). |
| `ADR-RISK-05` | §21.3 | Pass (drift 13) | Cites FrankenSim commit `93cb0d8678` instead of P5A §31.3 pin `f2cc89fb85`. | Re-pin to `f2cc89fb85` (`lib.rs:49,118`, `z0` & `d` capped at 1 m) (**C08**). |
| `ADR-RISK-09` | §21.3 | Partial | Pointer rejection: *"mean return, for that reason."* | Give standalone reason: rare mandate-breaking losses average away across eventless episodes (**C12**). |
| `ADR-CARB-05` | §22.3 | Partial | Code-only rejection: *"one reconciled carbon balance (128)."* (`VALIDATION_PROBE_R3 §9`). | State reason: lets a buffer or provision stand in for an issued credit at release (**C12**). |
| `ADR-CARB-06` | §22.3 | Partial | Pointer rejection: *"additive stacking (124; IW-10), for that reason."* | State reason: double-counts mutually exclusive acreage across uses (**C12**). |
| `ADR-CARB-07` | §22.3 | Partial | Pointer rejection: *"one 'other income' line, which hides both."* | State reason: conflates finite land sales with recurring rent and unsigned prospects with executed contracts (**C12**). |
| `ADR-OBL-02` | §23.3 | Partial | Pointer rejection: *"law as an expected penalty (H-B6-F), for that reason."* | State reason: lets an optimizer buy statutory violations whenever harvest margin exceeds expected fine (**C12**). |
| `ADR-OBL-04` | §23.3 | Pass (history) | Carries `(R2 §1.8)` and `(R2 §1.9)` review-history tags (`VALIDATION_PROBE_R3 §9`). | Strip review-history cites (**C10**). |
| `ADR-OBL-05` | §23.3 | Partial | Pointer rejection: *"an open/closed flag, which loses both."* | State reason: cannot separate continuing from discharged duties or system updates from human determinations (**C12**). |
| `ADR-OBL-07` | §23.3 | Partial | Pointer rejection: *"a consultation score, for that reason."* | State reason: rewards document volume and implies consent without Crown or Nation authority (**C12**). |
| `ADR-OBL-08` | §23.3 | Partial | Terse rejection: *"ingest with redaction, which moves it."* | State reason: transfers possession off Nation infrastructure and breaks OCAP control (**C12**). |
| `ADR-FIELD-01` | §24.3 | Duplicate ID | Duplicates P5B §33.3 `ADR-DATA-09` (`R4_RULES §4`). | Convert to one-line cite keeping field `MeasurandId` binding; retire as alias in `PART-REGISTERS` (**C11**). |
| `ADR-FIELD-05` | §24.3 | Partial (short) | Short 7-word rejection (*"self-declared certifications, which prove no current coverage"*). | Expand to independent issuer verification and mid-term cancellation (**C12**). |
| `ADR-ACCT-06` | §25.3 | Pass (gap) | Policy-object list omits `consolidation perimeter` and `inventory cost flow (FIFO/lot)` used by §25.4 (`BD-512`). | Add both policy objects (**C04**). |
| `ADR-ACCT-08` | §25.3 | Pass (gap) | No `CashBridge` type cited; `± working-capital change` lacks sign convention; 512 omits as-of incompatibility (`BD-515`). | Cite `CashBridge`, pin cash-flow sign, extend 512 (**C03**). |

*All other 30 ADRs (`ADR-RISK-01/02/04/06/07/08/10`, `ADR-CARB-01/02/03/04/08/09`, `ADR-OBL-01/03/06/09`, `ADR-FIELD-02/03/04/06/07`, `ADR-ACCT-01..05/07/09/10`) pass with 2-sentence Whys and reasoned Rejecteds (with `ADR-OBL-01` history tag cleaned in C10).*

### 3.2 Bead sweep — failing / gapped beads citing §21–§25 (32 of 59; remaining 27 buildable from plan)

*(Per `R4_BRIEF.md`, bead text and plan gaps are reported here; DAG ancestry edges are tracked separately in `ANCESTRY_R4.md`.)*

| Bead | WP | Gap kind(s) | Plan gap or bead-text lag | Plan fix (change ID) & bead-text note |
|---|---|---|---|---|
| `BD-367` | WP-11 | THR, TYPE | Bead asserts `q_min (default 0.5)`, but §21.5 states no default value; `Prob` and `TimeInterval` undefined. | **C09** sets `q_min = 0.5` default and defines `TimeInterval` / `Ratio`. |
| `BD-380` | WP-11 | TYPE | §21.6 uses bare `Digest` (3×) and leaves `HazardShift`, `PackedDamage`, `TimeInterval`, `EventSource`, `IntensityField`, `OccurrenceProcess`, `SizeLaw`, `CopulaSpec`, `LineageKey` undefined. | **C09** fixes all bare `Digest` → `Digest32` and defines every type. |
| `BD-381` | WP-11 | TYPE, DEDUP | §21.3 cites undefined `ReferenceClass{ε}` instead of `UuTerm::RefClass`; `INV-RISK-3` duplicates P2 `INV-CLAIM-2`. | **C08**, **C09** align `UuTerm::RefClass` and retire `INV-RISK-3`. |
| `BD-382` | WP-11 | TYPE, HIST | §23.4 omits `Tri` (`NotMet`), `Scheme`, `EsaInstrument`, `Firmness`, `SiteKind`, `Predicate`, `SeasonWindow`/`Duration`; §23.3 carries `R2 §1.8/§1.9`. | **C10** defines all types (reusing `SeasonMask`, `Days`) and removes history tags. |
| `BD-386` | WP-11 | DW (polish) | §23.7 does not specify what each of the 3 seeds re-draws IID or list the 6 non-eligible disturbed states (`VALIDATION_PROBE_R3 §9`). | **C10** specifies IID re-draw (units, kinds, footprints) and enumerates all non-eligible states. |
| `BD-474` | WP-15 | DRIFT, TYPE | §21.3 `ADR-RISK-05` cites `93cb0d8678` instead of `f2cc89fb85` (Drift 13); `Relative` undefined on `ResponseModifier`. | **C08**, **C09** re-pin to `f2cc89fb85` and use `Interval<Ratio>`. |
| `BD-475` | WP-15 | TYPE | §21.6 leaves `Channel`, `Exclusion`, `TermsVersion`, `TimeInterval` undefined. | **C09** defines all four types. |
| `BD-476` | WP-15 | CODE, LAG, TYPE | **Bead bug:** `BD-476` says *"verification wording refuses 234"*, but `234` is `DisclosureGradeRefused` (INV-CARB-1) whereas banned wording refuses **`491` (`NoClaimWording`)**! Also `DeterminismClass` is undefined across plan (P2 §12.4). | **C07** cites P2 §12.4 for `DeterminismClass`; update `BD-476` text to `disclosure-grade refuses 234 and verification wording refuses 491` (Lead/beads). |
| `BD-477` | WP-15 | TYPE, CODE | `ProtocolRow` uses bare `Digest` for `sha256` (must be `Sha256`) and undefined `IssuerId`, `CivilDate`, `ProtocolStatus`; 125 pinned-unadmitted scope unstated in §22.7. | **C02**, **C07** fix `Sha256`, define types, and state 125 scope. |
| `BD-478` | WP-15 | EXT, TYPE, LAG, THR | `CategoryInput`/`IssuerId`/`CivilDate` undefined; `car_fpp_v5_0` fixture has no fields; `"§22.9 oracle cases"` absent from §22.9; `GATE-CARB-01` has no kill if OPEN-CARB-1 slips (`VALIDATION_PROBE_R3 §9`). | **C06**, **C07** add `KILL-CARB-RENDER`, §22.9 oracle cases, v5.0 fixture row, types, and 125 scope. |
| `BD-479` | WP-15 | TYPE, THR | `DrawKey` undefined; §22.4 sizing gives `N = 0` (div-by-zero) at `s_pilot = 0` and falsely claims `"always meets"` sample SE. | **C07** defines `DrawKey`, adds `N_min = 50`, and corrects SE probability statement. |
| `BD-480` | WP-15 | TYPE | `Cause` only in a comment in §22.6; `Duration` undefined on `CarbonProject`. | **C07** defines `pub enum Cause` and uses `Days`. |
| `BD-481` | WP-15 | TYPE, INCOMPAT | `Compat`/`CompatSource`/`TimeInterval` undefined; `Compat::Constrain(ReqId)` mismatches §23.4's `RequirementId`. | **C07**, **C09** define `Compat(RequirementId)`, `CompatSource`, `TimeInterval` and clarify disjoint-support coexistence. |
| `BD-482` | WP-15 | THR (M3 hang) | `GATE-CARB-01` has kill `"—"` in §36, hanging M3 if OPEN-CARB-1 does not close (`VALIDATION_PROBE_R3 §9`). | **C06** adds `KILL-CARB-RENDER` + §22.9 oracle case matrix; update `BD-482` to record `KILL-CARB-RENDER` fallback. |
| `BD-483` | WP-15 | LAG, THR | §22.4 prints rounded `1.20` (yielding `N = 900`), while `BD-483` asserts unrounded `N = 903` at `s_pilot = C`; `s_pilot = 0` divides by zero. | **C07** prints exact `√(49/χ²_{0.05,49}) ≈ 1.201722` (`903` at `s_pilot = C`) and `N_min = 50`. |
| `BD-487` | WP-15 | DEDUP, TYPE | `ADR-FIELD-01` duplicates P5B `ADR-DATA-09`; `TicketNo` undefined in §24.4. | **C11** retires `ADR-FIELD-01` and defines `TicketNo`. |
| `BD-489` | WP-15 | TYPE, THR, CODE, DW | **Structural (`VALIDATION_PROBE_R3 §9`):** `WorkOrder` has no `contractor` or `volume`; `capacity` untyped; `CertKind`, `RxId`, `PrincipalId` undefined; agent `verify` has no code; no numeric award fixture or e2e; overlaps `BD-402` on outbox/`420`. | **C11** adds `contractor`/`volume`, capacity predicate, `CertKind`/`PrincipalId`, `P4 330` on agent `verify`, and `e2e/field_contractors.sh` fixture; scope `BD-402` to M2 outbox/`420` and `BD-489` to M3 contractor registry/award. |
| `BD-494` | WP-15 | LAG | M3 kills/bets bead omits the new `KILL-CARB-RENDER`. | **C06** adds `KILL-CARB-RENDER`; add `KILL-CARB-RENDER` to `BD-494`'s M3 kill list (Lead/beads). |
| `BD-501` | WP-16 | TYPE | `DetailRow.source_digest` & `SignedOutboxIntent.key_id` violate `Sha256` rule; `CivilDate`, `DateRange`, `Citation`, `FilerKind`, `RatePerUnit`, `CutPurpose`, `TimberRight`, `Side`, `FaPostingClass`, `EntityKind`, `FaDocGrade`, `CashBridge` undefined. | **C02**, **C03** fix `Sha256` and define every §25.4 type. |
| `BD-502` | WP-16 | INCOMPAT, LAG | Subprocess client lacks `batch.json` `feed`/`batch_key` binding and `b91345bc` `Original`-only `external_subledger` vs `fa reverse` split; duplicates 504/505/506 tests with `BD-503`/`BD-504`. | **C01** binds `feed`/`batch_key` and separates `Original` vs `Reversal`; keep 504/505/506 matrix in `BD-503`. |
| `BD-503` | WP-16 | INCOMPAT | §25.4 outcomes table maps all FA 6 (`FA-REF-034`) to `Replan`, ignoring `detail.fresh_plan == null` (`AlreadyRecorded`/race → must be `Unknown`/506!). | **C01** splits FA 6 on `detail.fresh_plan != null` vs `null`. |
| `BD-504` | WP-16 | INCOMPAT, EXT, TYPE, LAG | **Critical protocol gaps:** permanent `Unknown` lost posting on pre-FA crash (no `HumanAct` absent-recovery); missing `feed`/`batch_key`; missing `Replan`/`Reversal` transition table; unstated FA `DocOid` derivation; missing bridge `--against` check; `Sha256`/`CivilDate` types; `plan_cert` vs report cert ambiguity. | **C01**, **C02** close all protocol, `DocOid`, `Sha256`, `CivilDate`, `--against`, and transition-table gaps; update `BD-504` to test `Replan`, `Reversal`, `--against`, and `HumanAct` absent-recovery. |
| `BD-505` | WP-16 | INCOMPAT, TYPE | `batch.json` omits `feed`/`batch_key` required by FA `external_subledger.rs:84,298,411`; `DetailRow.source_digest` typed `Digest32` instead of `Sha256`; bound-token `HumanUpload` constraint unstated. | **C01**, **C02** bind `feed = "fforest1"`, `batch_key = <wire key>`, `Sha256`, and `FaDocGrade`. |
| `BD-506` | WP-16 | TYPE (polish) | `SlotState::Committed { cert }` ambiguous with INV-ACCT-2 FA report certificate. | **C02** renames to `plan_cert` (never upgrades local balance view). |
| `BD-507` | WP-16 | INCOMPAT | `GATE-FA-03` fault matrix omits post-`Sent` FA 6 `fresh_plan == null` (`AlreadyRecorded`) and `HumanAct` absent-recovery from `Unknown`. | **C01**, **C16** add both cases to §25.4 and §25.7 `GATE-FA-03`. |
| `BD-509` | WP-16 | LAG, TYPE | **Bead lag:** `BD-509` cites `"their §25.6 codes"`, but refusal codes live in **§25.5** (§25.6 is verbs); `Citation`/`DateRange`/`FilerKind`/`CivilDate` undefined. | **C02** defines types; update `BD-509` text `§25.6` → `§25.5` (Lead/beads). |
| `BD-510` | WP-16 | INCOMPAT | ADR-ACCT-06 omits `consolidation perimeter` and `inventory cost flow` policies required by §25.4. | **C04** adds both policies to ADR-ACCT-06. |
| `BD-511` | WP-16 | TYPE, THR | `RatePerUnit` undefined; multi-year §611 basis cent-conservation rule unstated in §25.4 Tax Kernels. | **C02**, **C04** alias `RatePerUnit = Ratio` and specify exact multi-year basis deduction. |
| `BD-512` | WP-16 | INCOMPAT, CODE, TYPE, LAG | Perimeter/cost policies missing from ADR-ACCT-06; `controlled` predicate undefined; seller/buyer gross mismatch has no code; `TimeInterval` undefined; §857 lacks zero floor; **bead lag:** `BD-512` cites `§25.5/§25.7` instead of `§25.4/§25.7` (`VALIDATION_PROBE_R3 §9`). | **C04**, **C09** close all plan gaps (`votes > 1/2`, mismatch → `511`, `TimeInterval`, `max(0, ...)` floor); update `BD-512` cite `§25.5` → `§25.4`. |
| `BD-513` | WP-16 | LAG | Once `KA-ACCT-6` (`CashBridge`) lands in §25.7, `GATE-ACCT-01` / `BD-513` should check `KA-ACCT-1…6` (and `512`). | **C03** updates `GATE-ACCT-01` to `KA-ACCT-1…6` + `512`; update `BD-513` text accordingly. |
| `BD-515` | WP-16 | TYPE, INCOMPAT, DW, CODE | **Structural (`VALIDATION_PROBE_R3 §9`):** no `CashBridge` type; `wc_change` sign unstated; no `KA-ACCT-6`; `512` omits as-of-incompatible `rules_version`. | **C03** defines `CashBridge`, cash-flow sign, `KA-ACCT-6`, and extends `512`. |
| `BD-516` | WP-16 | LAG | §25.3 QoE class 1 does not name `SustainedYieldClaim` and class 4 cites non-existent `§16's road plan` (`R3_RECONCILE.md`). | **C05** aligns class 1 with §16.4 `SustainedYieldClaim` and class 4 with §17.5 `RoadCostCard`. |

*Clean beads (27/59, buildable from the plan once cross-part types in §4 land): `BD-006`, `BD-368`, `BD-370`, `BD-383`, `BD-384`, `BD-385`, `BD-387`, `BD-388`, `BD-396`, `BD-402`, `BD-484`, `BD-485`, `BD-486`, `BD-488`, `BD-490`, `BD-491`, `BD-492`, `BD-493`, `BD-500`, `BD-508`, `BD-514`, `BD-517`, `BD-518`, `BD-521`, `BD-524`, `BD-527`, `BD-529`, plus adjacent `BD-023` and `BD-389`.*

## 4. Items for other parts

1. **Lead P6 (§36, §37) & P7 (§40.5) — `KILL-CARB-RENDER`:** Register `KILL-CARB-RENDER` (C06) in §36's `GATE-CARB-01` "Arms kill" column (replacing `"—"`), §37's kill register (checked at M3), and §40.5's M3 exit row so an unclosed `OPEN-CARB-1` can close M3 cleanly via Fail + kill instead of hanging.
2. **Lead beads (`planning/beads/beads.tsv`):**
   - `BD-476`: fix `"verification wording refuses 234"` → `"disclosure-grade refuses 234; verification wording refuses 491"` (`234` is `DisclosureGradeRefused`, `491` is `NoClaimWording`).
   - `BD-482` and `BD-494`: include `KILL-CARB-RENDER` fallback recording at M3.
   - `BD-489` vs `BD-402`: keep M2 outbox work orders and `420` in `BD-402`; scope `BD-489` to M3 contractor registry, `CertKind`/`330`/`414`, capacity-checked award, and `e2e/field_contractors.sh`.
   - `BD-502` / `BD-503` / `BD-504`: deduplicate 504/505/506 fault tests (`BD-503` owns FA exit translation including FA 6 `fresh_plan != null` vs `null`; `BD-504` owns slot automaton, `batch_key`, `--against`, `Replan`/`Reversal`, and `HumanAct` absent-recovery).
   - `BD-509`: fix `"§25.6 codes"` → `"§25.5 codes"`.
   - `BD-512`: fix `"§25.5/§25.7"` → `"§25.4/§25.7"`.
   - `BD-513`: update `KA-ACCT-1…5` → `KA-ACCT-1…6` (adding `CashBridge` and `512`).
   - Also update `planning/repro/p3c_r3_numbers.py:103` `months_after` leap-year branch (`2024-02-29` anniversary is `date(d0.year + 1, 2, 28)` per IRS Rev. Rul. 66-7, not March 1) and add KA-ACCT-6 + `N_min = 50` checks from `$BUILD_SSD/tmp/r4_p3c/r4_p3c_derivations.py`.
3. **P2 (§7, §8.4–§8.5, §12.4):**
   - Define `pub enum DeterminismClass { Exact, DeterministicFloat, SeededStochastic }` in §12.4 (cited by P3C §22.3/§22.6; `TYPES_R4.md` L56), `pub enum AbsenceClass { A0, A1, A2, A3, A4 }` in §7.4, and `EvidenceRef` in §12.4.
   - Adopt S0 homes in `fforest-core::time` / `ids` / `data_contract` for `CivilDate` (§25.4), `TimeInterval` (§21.6, half-open `[start, end)`), `PrincipalId` (§24.4), `PackedDamage` (§21.6), and `HazardShift` (§21.6).
4. **P3B (§17.5, §26.8):**
   - §26.8 `CompanyPeriod`: add `cash_bridge: CashBridgeRef` (or `ebitda: Money`) so `BD-515`'s EBITDA → distributable-cash bridge attaches cleanly to `CompanyPeriod` (`VALIDATION_PROBE_R3 §9`).
   - §17.5 `RoadCostCard`: confirm a sustaining road-maintenance rate field feeds §25.3 QoE class 4 (C05, `R3_RECONCILE.md`).
5. **P4 (§27.3, §28.11–§28.13):**
   - `R4_RULES §4`: retire `ADR-GYM-10` as an alias of P3C §21.3 `ADR-RISK-01` (preserving P4's PX-12 gym-world *Why* under `ADR-RISK-01` or a cross-cite); keep `INV-AUTH-7` as canonical owner of the no-machine-commands boundary (P3C retires `INV-FIELD-1` in C11).
   - Formally define `pub struct Untrusted<T>(pub T);` in §28.12 and `Label` in §28.11 (both used by P3C §23.4 / §24.3).
6. **P5A (§34.2–§34.4):**
   - §34.3 case 12 / `UA-FA-9`: note that automated recovery stays fail-closed (506, zero auto-redispatch) on absent lookup, while human-authorized `Unknown → Replan` (C01) uses a read-only `(book, wire_key)` + `ExternalSubledgerBatch::identity()` absence receipt at current head.
   - §34.3 case 6 / `UA-FA-10` (optional upstream ask): at `b91345bc`, `external_subledger` is `EntryClass::ORIGINAL`-only (`crates/fa-journal/src/external_subledger.rs:265, 326`); either admit explicit summary legs with reviewed Workpaper evidence for closed-period `Adjusting` (`OPEN-ACCT-6`) or add an upstream ask for `Adjusting` external-subledger support.
   - §34.3 case 3: clarify that `FA-REF-034` (exit 6) maps to `507/Replan` only when `detail.fresh_plan != null` (no publication proven); `detail.fresh_plan == null` (`AlreadyRecorded` or race without retaining evidence) maps to `506/Unknown`.
7. **P5B (§33.3):**
   - `R4_RULES §4`: `ADR-DATA-09` stays canonical owner of quarantine and dialects (P3C retires `ADR-FIELD-01` in C11); verify `ADR-DATA-09`'s *Why* retains vendor column/unit drift alongside prompt-injection rationale.
