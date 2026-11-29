# Round 2 review — cod_1 — Parts II and IV

Round 2 extract §§7–12 and §§27–29 reviewed in full against the conventions in PLAN_SPINE.md. All proposed text is DESIGN. Diffs target the exact extract supplied for review and can be applied independently to that original. The ranking puts authorization and durable state first, then decision validity, evidence, measurement and surface behavior. The patches reuse the spine’s crates and refusal blocks. Real effects remain outside the program scope.

**Proposed plan reduction** -3,163 words, -199 lines, -17,678 bytes across the reviewed extract. Word counts use whitespace-separated tokens. Byte counts are UTF-8. These are plan text deltas, excluding reviewer analysis and diff headers. The aggregate is for the extract; the full plan's cap was outside the supplied material.

| Rank | Revision | Net words |
|---:|---|---:|
| 1 | Make the outbox claim the single irreversible authorization boundary | -186 |
| 2 | Give every external obligation a stable business identity | -55 |
| 3 | Distinguish committed ledger history from the uncommitted tail | -74 |
| 4 | Freeze the complete gym hypothesis vector and power the actual promotion rule | -465 |
| 5 | Prove forecast precedence and data lineage with conservative time bounds | -122 |
| 6 | Commit gym admissions durably and make receipt verification acyclic | -110 |
| 7 | Value a feasible successor book and settle liabilities exactly once | -216 |
| 8 | Build prospective skill inference on predictable cluster updates | -392 |
| 9 | Separate immutable claims from dated assessments | -79 |
| 10 | Require a partition proof before spatial aggregation or rebasing | -25 |
| 11 | Put portability on canonical outputs and qualify every replay dependency | -12 |
| 12 | Run a fixed independent-world calibration gate that counts every challenge | -997 |
| 13 | Score auction status and realized sale value as distinct observations | -120 |
| 14 | Carry money basis through kernel arithmetic and allocate rounded totals coherently | -94 |
| 15 | Keep authorization and redaction identical across the CLI, MCP and cached briefs | -216 |
| | **Total** | **-3,163** |

## 01. Make the outbox claim the single irreversible authorization boundary

§28.6 presents authorization branches as a first-match switch. The Sim branch says nothing about the hard guards, and only the line branch explicitly rechecks all of them. §28.8 then leaves a gap between a receiver accepting a send and the ledger recording `Sent`. A restart in that gap can dispatch the same commitment again, while a concurrent revoke or stale line can race a sender using cached authorization. Put the common checks and a durable one-shot attempt in the same fenced transaction. The sender that wins may hand off once. A revoke that wins first blocks it. After the dispatch claim wins, revocation becomes a record and reconciliation problem. A sender crash before any bytes leave may also return exit 9, which is the cost of preserving a truthful external status where the adapter lacks definite receipt evidence. The in-program Sim gate can establish these mechanics while Real remains closed under S7.9 and §28.3.

**Net plan size** -186 words, -14 lines, -1,145 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -2113,46 +2113,35 @@
     Mandate { mandate: MandateId, conformance: ConformanceCert },
     Token(HumanAuthorityToken), Dual(HumanAuthorityToken, HumanAuthorityToken) }
-pub enum EffectState { Prepared, Reserved, Released, Committed, Sent, Acknowledged, Unknown,
+pub enum EffectState { Prepared, Reserved, Released, Committed, DispatchClaimed, Acknowledged, Unknown,
     Reconciled(SendOutcome), Revoked }
 pub enum SendOutcome { ConfirmedSent, ConfirmedNotSent }   // set only on evidence (§28.8)
 ```
 
-**Release rule** (DESIGN; the first match releases):
-
-1. `Harness`, iff the world is `Sim`.
-2. `RatifiedPlanLine` (R2): line, version and recipient match; the atomic reservation succeeds against the line and
-   every shared resource; live witnesses and revocation are rechecked; all hard guards pass.
-3. `Mandate` (R0/R1): the class is in the mandate; conformance passes and the tail is ≤ the ceiling; the aggregate
-   by economic purpose, descendants' pending effects included, is within budget; the class veto window has elapsed
-   unvetoed.
-4. `Token` or `Dual`, as `signature_acts.toml` and the class require.
-
-Otherwise the effect is refused and the cheapest path to authority is named. A signature can supply evidence but
-never erases a gap: an unresolved hard requirement refuses even with a token (FFOREST-REF-317; X5 A).
+**Release rule** (DESIGN). Check the effect's world, principal, recipient, current evidence, hard requirements,
+separation of duties and active revocation before any release. Replay and Shadow have no outbox. Real is closed
+in this program (ADR-AUTH-01). Sim uses scripted authority and exercises the same gates.
+
+Require the class's registered authority path: Harness in Sim, a matching ratified line for eligible R2, a live
+mandate for eligible R0/R1, or the required Token/Dual signatures. A signature act requires its own path. Mandate
+conformance includes tail, aggregate budget with pending descendants and an elapsed veto window. Check every
+shared reservation atomically. A token cannot waive a hard requirement (317).
 
 ### 28.7 Plan-of-record line release
 
-§26 owns the `PlanOfRecord` type (lines, tolerances, contingencies, `salted_commitment`); this section owns its
-release. Ratification signs (plan digest, version, period, lines, tolerances, contingencies, recipients) with
-`HumanRoot`s; a `PlanCertificate` (§16) is evidence, never ratification. A line executes as `effect prepare` →
-reservation (a witnessed compare-and-swap in `fforest-effects`, one winner per unit of capacity) → conformance
-certificate → release → outbox. Reservations persist before release state is visible, so no replayed restart can
-commit reservations that together exceed a line. Each reservation carries a lease (`lease_expires_at`; default
-min(class quote life, 24 h), OPEN-AUTH-5). While the effect is `Reserved`, an expired lease is reclaimed by the same
-witnessed compare-and-swap: capacity and ancestor budget return, the effect falls back to `Prepared` with its
-occurrence id, and a release that races the reclaim loses (FFOREST-REF-327). From `Released` onward a lease never
-expires. A crashed preparer therefore cannot wedge a line or a parent budget, and no released, sent or `Unknown`
-effect loses its reservation.
-
-A change beyond tolerance gives FFOREST-REF-310 plus a re-ratification card. A §23 `PlanLineStaleNotice` (a
-footprint moved an obligation to `ReliefPending`, INV-OBL-3) makes every line touching the unit recheck at send and
-halt before delivery (X5 B6 seam). For KILL-AUTH-DEVIATE, shocked `Sim` worlds record each change as absorbed,
-escalated, rejected, deferred or late, by shock and shift; no count is reported without its denominator (X5 C).
+§26 owns PlanOfRecord. Ratification signs digest, version, period, lines, tolerances, contingencies and recipients.
+The plan certificate supplies evidence. In `fforest-effects`, reserve the signed line and all shared resources in
+one witnessed transaction before exposing release. Before release, a lapsed lease returns the effect to Prepared
+and returns capacity (327 on a losing release). After release, only a proven pre-dispatch abort or reconciliation
+can return exposure (§28.8).
+
+A deviation gives 310 plus a re-ratification card. A §23 stale notice invalidates touching lines at the dispatch
+claim. Record each shocked Sim decision as absorbed, escalated, rejected, deferred or late, with its denominator.
 
 ### 28.8 The effect lifecycle and the uncertain-send ledger
 
-- **States**: `Prepared → Reserved → Released → Committed → Sent → {Acknowledged | Unknown} → Reconciled`, with
-  `Revoked` possible before `Sent` and a lapsed lease returning `Reserved → Prepared` (§28.7). These are
-  authenticated records, distinct from the envelope's constant flags (§29.6).
+- **States.** `Prepared → Reserved → Released → Committed → DispatchClaimed → {Acknowledged | Unknown}`.
+  Committed is the outbox intent. Serialize revocation, stale-basis invalidation and the final guard check with
+  the fenced dispatch claim. Only its winner may hand off once. Recover unacknowledged claims as Unknown (exit 9).
+  A lapsed reservation lease returns `Reserved → Prepared` (§28.7); pre-dispatch revocation releases capacity.
 - **Identity**: the occurrence id is stable across retries, renewals and adapters; a changed payload under it is a
   conflict (FFOREST-REF-314, exit 6).
@@ -2268,5 +2257,5 @@
 - INV-AUTH-15. Occurrence identity is stable; an `Unknown` send is never blindly resent and closes only on evidence
   (ADJ X5-3).
-- INV-AUTH-16. `Real` is closed unless OPEN-AUTH-1 is closed, separation is proven and a scoped deployment exists.
+- INV-AUTH-16. Real stays closed in-program. A separate deployment requires OPEN-AUTH-1 and proven separation.
 - INV-AUTH-17. Veto windows are per class; a class whose quote life is shorter than its window is not mandatable.
 
@@ -2330,8 +2319,7 @@
   preparer killed while `Reserved` loses its reservation when the lease lapses, the capacity returns, and a release
   that races the reclaim refuses FFOREST-REF-327.
-- **GATE-EFFECT-01 (M2, Sim).** A planted lost acknowledgement plus a renewal for the same intent: the occurrence
-  id and pending exposure survive with no duplicate send, and a revoked staged effect is blocked (ADJ X5-3). The
-  `Unknown` send closes only with evidence (FFOREST-REF-328 otherwise); `ConfirmedNotSent` releases the held budget
-  and `ConfirmedSent` books it as executed.
+- **GATE-EFFECT-01 (M2, Sim).** Crash before and after the durable dispatch claim, handoff, remote accept and
+  local acknowledgement. Race revocation and stale-line notices against the claim on every release path. Require
+  zero duplicate delivery, preserved exposure, and evidence-bound reconciliation (328).
 - **GATE-REVIEW-01 (amended; before any Real T3 mandate or plan line; exercised in Sim from M3).** Independent
   review sessions under realistic time limits, barred from any outbox, get 29 defective, 29 clean and 10 ambiguous
@@ -2352,7 +2340,6 @@
     fixed-n, or 9.0–25.0 months under the ≈ 2.1× anytime-valid factor (P02). At δ = $1.50/t it needs 39–106 loads:
     0.5–1.3 months fixed-n, 1.0–2.8 months anytime-valid.
-  - *Rule* (D-13): GATE-PROMOTE for dispatch admits only a registered δ ≥ $1.50/t or multi-owner pooling under one
-    α ledger. Otherwise one FS-1 owner gets no dispatch mandate: Real ships as a ratified PlanOfRecord plus a
-    per-effect human token (L1/L2), and the plan says so.
+  - *Rule* (D-13): a future deployment admits dispatch pilot plans only at registered δ ≥ $1.50/t or with
+    multi-owner pooling under one α ledger. Separately authorized pilots use human tokens. Real stays closed here.
 - **GATE-LEAK-01 (M2).** Public-lane outputs are byte-identical with and without embargoed, NDA, OCAP-sovereign and
   `FiaTpoProtected` rows present, covering existence, caches, refusal metadata, session history and expired
@@ -2391,7 +2378,6 @@
 ### 28.18 What agency and assurance do not claim
 
-No action class is autonomous in reality in this program (ADR-AUTH-01). On one FS-1 owner, Real dispatch ships as
-a ratified PlanOfRecord plus per-effect human tokens (L1/L2), not as a mandate, unless δ ≥ $1.50/t or owners pool
-(D-13). Ratification is not real review until GATE-REVIEW-01 passes. The system never asserts execution
+Real stays closed (ADR-AUTH-01). The dispatch thresholds govern any separately authorized deployment.
+Ratification requires GATE-REVIEW-01. The system never asserts execution
 authorization, regulatory compliance, certification conformance, carbon verification, consultation adequacy or
 inventory disclosure (the six false flags, spelled in §11; INV-P6), and appraisal wording is barred by §11's
````

## 02. Give every external obligation a stable business identity

A content hash serves two contradictory roles in §28.6. Two legitimate weekly settlements can have identical terms and must remain separate. Changing a mutable route, recipient or amount can create a new hash for an already pending contractual event. A server-derived key for the underlying occurrence, plus a separate canonical digest for the authorized intent, fixes both cases. Include tenant and world in the key. Keep attempt IDs and adapter evidence under that occurrence, including which prior attempt a receipt closes. An isolated human assertion of non-delivery provides insufficient grounds for reissuing unless the channel's agreed evidence rule establishes that the earlier attempt cannot still settle. This also keeps a late acknowledgement from releasing exposure or applying to a different attempt.

**Net plan size** -55 words, -4 lines, -333 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -2098,5 +2098,5 @@
     classes: BTreeSet<ActionClassId>, scope: SubjectScope, tail_ceiling: Money, budget: Money,
     rate: RateLimit, purpose_window: Duration, expires_at: AnchoredTime, kill: KillSwitchRef }
-pub struct OccurrenceId(Digest);            // BLAKE3(class ‖ subject ‖ typed semantics); stable across retries
+pub struct OccurrenceId(Digest); // trusted namespace: world, tenant, class and registered business event key
 pub struct PlanLineRef { plan: PlanDigest, version: u32, line: LineId }   // PlanOfRecord itself: §26
 pub struct Reservation {                    // FMT-RESERVE-1
@@ -2155,15 +2155,12 @@
   `Revoked` possible before `Sent` and a lapsed lease returning `Reserved → Prepared` (§28.7). These are
   authenticated records, distinct from the envelope's constant flags (§29.6).
-- **Identity**: the occurrence id is stable across retries, renewals and adapters; a changed payload under it is a
-  conflict (FFOREST-REF-314, exit 6).
-- **Unknown sends**: an unacknowledged send exits 9 ("an effect may have happened; reconcile by occurrence"). The
-  exposure stays pending and counts against budgets; a resend while pending is refused (FFOREST-REF-315); a retry
-  needs receiver dedupe or reliable status. Only `fforest effect reconcile --occurrence <id> --evidence <ref>`
-  closes an `Unknown` send. The evidence is a receiver receipt or status record or, when none exists, a human-root
-  attestation from `fforest-authd`, such as a logged phone or paper confirmation. The effect then moves to
-  `Reconciled(ConfirmedSent)`, which books the exposure as executed, or to `Reconciled(ConfirmedNotSent)`, which
-  releases the held budget and allows a new send under the same occurrence id. A closure without evidence is refused
-  (FFOREST-REF-328). FA book idempotency cannot certify a contractor's receipt, so accounting effects are FA intents
-  on FA drafts under FA SoD (INV-AUTH-13).
+- **Identity.** derive the occurrence from the upstream obligation and line/cycle, or allocate it once in the
+  authority ledger. Keep a separate canonical intent digest for recipient and terms. A changed intent conflicts
+  (314); an amendment references the original and preserves its exposure. Renewal and adapter changes preserve the
+  occurrence. Distinct obligations with identical terms remain distinct.
+- **Unknown sends.** hold exposure and refuse resends (315). Reconcile the occurrence and exact attempt from
+  authenticated receiver evidence or the adapter's registered finality proof (328 otherwise). Confirmed delivery
+  books once. Final non-delivery closes the attempt; a newly authorized attempt, when allowed, uses the same
+  business key. Human observations attach as evidence under the channel rule. FA draft idempotency covers FA only.
 - **Per-class veto windows** (X5 B; `planning/brenner/distillations/by_cod.md:77–80`). Each class declares its
   veto window and its quote life. A class whose quotes expire before its veto window ends cannot be mandated under
@@ -2288,5 +2285,5 @@
 | 312 | Structuring over the window | 7 | `fforest effect request-authority <digest> --card` / ask for the whole |
 | 313 | Reservation would exceed a line or shared resource | 7 | `fforest plan request-ratification <plan>` |
-| 314 | Occurrence conflict: same id, different payload | 6 | `fforest effect prepare` / prepare a new effect |
+| 314 | Occurrence conflict: same id, different payload | 6 | none / reconcile or request a linked amendment |
 | 315 | Resend blocked: a send is pending | 6 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
 | 316 | Receipt kind carries no release authority | 7 | `fforest robot-docs autonomy` / obtain a release path |
@@ -2530,8 +2527,7 @@
 milestone. `effect prepare` always returns the plan; R2 `execute` needs `--confirm <effect_digest>`; if a
 cited claim was superseded, the result is `PlanInvalidated{changed}` with exit 6 and a fresh plan, never a silent
-re-plan (FA `:757`). An exact retry under the same `OccurrenceId` returns the recorded receipt; a conflicting retry
-exits 6 (FFOREST-REF-314). Correction may suggest an `execute` or `admin` verb but never runs one (FA `:996`). False
-refusals are measured by GATE-AGENT-01, and a refusal whose `fix_cmd` does not parse or does not work is a registry
-bug.
+re-plan (FA `:757`). An exact retry reads its recorded occurrence state, including exit 9 while the outcome is
+unresolved. A conflicting intent exits 6 (314). Suggestions never trigger execution. GATE-AGENT-01 counts false
+refusals and tests whether registered remedies work.
 
 ### 29.8 Briefs, why and whatif (IW-11)
````

## 03. Distinguish committed ledger history from the uncommitted tail

A durable last frame can suffer later corruption. With no valid frame following it, §12.4 currently treats that frame exactly like a torn append, then erases the fact that it was ever committed. This can lose an acknowledged forecast, a consumed budget or a claimed dispatch. A separately verifiable durable committed head makes recovery decidable. Write CAS dependencies and the record before publishing the head. Use the committed root as the only authority for rebuilds and retention. Fence shared objects that are written but still awaiting a ledger commit so collection cannot remove them between validation and publication. A torn tail beyond the verified head can be retained for diagnosis without letting readers see it. A head or frame failure at or below the boundary is verification failure even at end of file.

**Net plan size** -74 words, -4 lines, -392 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -1104,18 +1104,14 @@
   fan-in bound), transforms (code rev, parameter digest, seed plan, `KernelCtl`), human acts and `DocRef`s. Unknown
   knowns are its set difference against the asset registry (§7.4).
-- **Segment framing and pinning (R1 R2-13).** Each record sits in a length-prefixed `Frame` with a CRC32C trailer
-  (KAT: CRC32C of "123456789" is 0xE3069283). The CRC is framing only: the hash chain covers the record bytes and
-  never the CRC. On open, a bad frame at the tail with nothing valid after it is a torn write. It is cut off at the
-  last good frame and its bytes are kept for diagnosis; it was never published, because publish follows fsync
-  (GATE-LEDGER-01). A bad frame followed by valid frames is bit rot: 218 DigestMismatch (exit 8), never repaired
-  in place. Every CAS object reachable from a ledger head is pinned (Landbase manifests, snapshots, certificates,
-  receipts, plans of record and human-act evidence). Collection removes only unreachable objects, so 217 never
-  arises from garbage collection. A `ReferenceOnly` document has no CAS copy to pin; its absence is a data-lane
-  refusal (P5B §33.6), not 217.
+- **Segment commit and pinning.** CRC32C frames aid parsing; hashes cover the record bytes. Persist staged CAS
+  objects and segment frames before atomically advancing a separately checksummed durable committed head
+  (epoch, seq, digest), then acknowledge. Recover only past that verified boundary; corruption at or below it
+  fails 218, even at EOF. A missing committed head fails closed. Protect staged objects until their transaction
+  resolves; pin reachability from every retained anchor. `ReferenceOnly` documents follow §33.6.
 
 ### 12.5 Invariants, guards and refusals
 
-- **INV-LEDGER-1.** Authority records are append-only, CRC-framed and hash-chained; corrections supersede; every CAS
-  object reachable from a ledger head is pinned against collection (§12.4).
+- **INV-LEDGER-1.** Committed records are append-only, CRC-framed and hash-chained. Retained and staged roots
+  protect their CAS dependencies (§12.4).
 - **INV-LEDGER-2.** Each cell has one writer per epoch; lower-epoch batches are refused (mining PO-BED-1).
 - **INV-LEDGER-3.** Projections are rebuildable from the ledger, never consulted as truth, and every answer states
@@ -1142,7 +1138,7 @@
   (returns `match` or 219; sealed worlds are forwarded to the sealer, which returns only the result); `fforest verify
   <bundle>` (offline check of digests, certificates and witness tokens).
-- **GATE-LEDGER-01 (M0).** A LabRuntime suite crashes at every reserve, commit and publish boundary over seeds
-  0..999: 0 torn records published, 0 duplicate applies, 100% chain audit, bit-identical as-of replay (mining
-  GATE-SYNC-01 pattern, mining:6115, single node).
+- **GATE-LEDGER-01 (M0).** Crash at each CAS, frame, head and acknowledgement boundary (seeds 0..999). Require
+  no lost acknowledged record, no duplicate apply and exact replay. Corrupt the final committed frame (218);
+  tear a frame after the head (recover); collect concurrently with a commit (no dangling dependency).
 - **GATE-ANCHOR-01 (M0).** 100% of non-Sim registration batches carry a witness receipt earlier than the batch's
   earliest expected availability; one late receipt fails the gate.
````

## 04. Freeze the complete gym hypothesis vector and power the actual promotion rule

The current power table silently treats world conditions as independent tests and one condition as one test. Under the registered slate there can be five correlated contrasts on the same correctly specified worlds, plus three non-inferiority contrasts on the other conditions in the reference workload. The intersection–union size argument is sound if every mandatory component test has size αᵢ. Joint power has a different calculation. With eight component tests, giving each failure probability ≤ 0.20/8 = 0.025 guarantees joint power ≥ 0.80 by the union bound without assuming independence. The 0.95 component power shortcut only covers four tests. Define the success margin separately from the alternative used for sizing. For instance, a 1% superiority margin and a 1% design gap imply a 2% alternative, measured on the same registered denominator. A positive result inside a permitted non-inferiority margin must be reported with that margin. A descriptive sign flip should neither overturn the registered rule nor be hidden.

**Re-derivation.** The toy design gap is $14.747/ac with paired SD $81.76/ac, giving SNR = 14.747/81.76 = 0.180369. At request 1 with α₁ = 0.025, the normal approximation gives n = ceil(((1.959964 + 1.959964)/0.180369)²) = 473 for J = 8. For J = 4, z₀.₉₅ = 1.644854 gives n = 400. At request 10, α₁₀ = 0.05/110 gives z = 3.317247 and n = 857 for J = 8. The old independent four-test model yields n = 391 at request 1 using z at 0.8^(1/4). For the new reference, 473 × 4 × 6 = 11,352 world-arms and 11,352 × 4.30 core-s/3,600 = 13.56 core-h. Twice that is 27.12 core-h (45.2 ideal minutes at 36 cores). At request 10, 857 × 24 × 4.30/3,600 = 24.57 core-h. The 20-cluster live illustration retains 12.4% power for a single normal test, Φ(√20 × 0.180369 − 1.959964). Treat these as workload examples on the assumed distribution, before detector and qualification constraints.

**Net plan size** -465 words, -33 lines, -2,330 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -1257,12 +1257,8 @@
   *Why:* cash at a cut rewards liquidation, and a penalty below the gain from violation is optimally violated
   (C069).
-- **ADR-GYM-07. Promotion is a pre-registered intersection-union test** (X1 A4; default `MinimaxVsStatusQuo`): beat
-  each eligible strongest-baseline candidate in `CorrectlySpecified` at α_i (lower bound > 0), and be non-inferior
-  to BL-2 in every other condition (lower bound > −margin). *Why:* a sample-max comparator is selected, and failing
-  to show a loss is not non-inferiority.
-- **ADR-GYM-08. One spend ledger and one estimand per claimed task** (ADJ X1-7, X1-10). Equivalent revisions share
-  the ledger; n per condition comes from a re-measured paired SD; 80 pairs is a floor. *Why:* two independent 0.05
-  campaigns give 0.0975 for at least one false positive (X1 A4), and the toy SD needs 242–532 clusters per
-  condition for a 1% effect (§27.20).
+- **ADR-GYM-07. Promotion is a fixed-n intersection–union test** (X1 A4). Freeze every superiority and
+  non-inferiority contrast, threshold and test before admission. All component bounds must clear their thresholds.
+- **ADR-GYM-08. One spend ledger per claimed task** (ADJ X1-7, X1-10). Budget joint power over the complete test
+  vector using separate discovery estimates and the 80-pair floor (§27.20). Equivalent revisions share spend.
 - **ADR-GYM-09. Fixed denominator; candidate-caused invalidity never qualifies** (X1 A2;
   `planning/brenner/distillations/by_cod.md:70–75`). End kinds are typed (`StudyFault`, `UnsupportedAction`,
@@ -1486,11 +1482,10 @@
 - **Requirements**: `Compliant`, `NonCompliant` or `Indeterminate`, never aliased (E168). Legal requirements have
   zero tolerance; risk requirements (CVaR₅%, covenant headroom) pool per condition; none is priced (INV-GYM-4).
-- **Promotion** (ADR-GYM-07). Pre-registered: estimand (paired mean Δ per condition), minimum effect, margin,
-  endpoints, allocation and n. Promote iff (1) in `CorrectlySpecified` the one-sided lower bound of Δ against each
-  eligible strongest-baseline candidate exceeds 0 at α_i (intersection-union, so "beats all" needs no split);
-  (2) in every `Misspecified` and `SealedClass` condition the lower bound against BL-2 exceeds −margin; (3) every
-  legal requirement is `Compliant` in every episode; and (4) no invariance detector fires and the candidate is
-  eligible (interpreter-valid, no candidate-caused out-of-domain value; OPEN-GYM-9, ADR-GYM-09). A claim about one
-  condition needs its own simultaneous accounting.
+- **Promotion** (ADR-GYM-07). Freeze comparator applicability before outcomes. In `CorrectlySpecified`, every
+  mandatory BL-2…BL-6 contrast must clear its minimum effect. In each `Misspecified` and `SealedClass` condition,
+  the BL-2 contrast must clear −margin. Register a valid one-sided α_i procedure per contrast (bounded-mean
+  test for a declared bounded target, or another justified procedure). Missing assumptions leave the result
+  Inconclusive. Also require hard requirements, eligibility and invariance checks. Report the distinct thresholds;
+  a condition-specific claim needs its own error accounting.
 - **Descriptive only** (IW-01, IW-02): per-member Δ, the lower quartile across members, the price of robustness,
   and in KA worlds the captured share (π − best)/(BL-7 − best).
@@ -1513,11 +1508,7 @@
    and a `relabel-sensitive` failure.
 
-A request that fails screening is returned with no index. Once admitted, request i is committed before any draw,
-and its index advances on every disposition, faults included (INV-GYM-5; X1 A4). Screening matters because α_i =
-α/[i(i+1)] falls fast: wasting request 1 moves the next request to α_2 = 0.00833, which raises n from 242 to 322
-per condition (+33%), or from 391 to 492 at joint power (DERIVATION, §27.20 power register). Confirmation is
-fixed-n and never mixed with anytime-valid testing. A receipt publishes its disposition at its release deadline
-(§27.7); per-condition results wait for close (FFOREST-REF-610). At the toy's 1% SNR and α_1, n = 20 has about
-12.4% power (X1 A4), so the live lane stays descriptive.
+A screened refusal has no index. Admission commits i before drawing; every disposition spends it (INV-GYM-5).
+Confirmation is fixed-n. Disposition releases on schedule (§27.7); condition detail waits for close (610).
+The live lane is descriptive (toy: 12.4% single-test normal power at n = 20, α_1).
 
 ### 27.11 Detectors and the validity-box tripwire
@@ -1535,5 +1526,5 @@
   rule vs harness counterfactual, and the counterfactual across the task's registered alternative reference
   policies; C078; AUD03b C078); `market-structure-` and `adoption-sensitive`. `model-conditional` (a sign flip
-  across growth, response, price or observation members; C075, C08) blocks promotion.
+  across growth, response, price or observation members; C075, C08) is printed beside the registered non-inferiority decision.
 - **Horizon check on frozen trajectories** (AUD03b C086, C016): `horizon-sensitive` freezes each arm's trajectory
   at the drawn H, continues it under the task's registered reference continuation to H + one rotation (stepped, not
@@ -1697,5 +1688,5 @@
 ```text
 Request workload (DERIVATION)
-  world_arms = n × C × A
+  world_arms = Σ_c n_c × A_c                 reference case n × C × A
   W_request  = world_arms × (t_step + t_buck + t_score) × (1 + d)  +  M × t_table  +  t_fixed
   t_step     = S × R × H_max × c_rec      truth stepping of one world-arm to the horizon; no continuation is stepped
@@ -1714,26 +1705,14 @@
 ```
 
-  Physics, world_arms × (t_step + t_buck), at C = 4, A = 6 and c_rec = 100 ns, where t_step is 1.5 s at H = 30 and
-  2.15 s at H_max = 43:
-
-  | Request | n | World-arms | H = 30 | H_max = 43 |
-  |---|---|---|---|---|
-  | i = 1, 80% per condition | 242 | 5,808 | 4.84 core-h | 6.94 core-h |
-  | i = 1, joint 80% | 391 | 9,384 | 7.82 core-h | 11.21 core-h |
-  | i = 10, 80% per condition | 532 | 12,768 | 10.64 core-h | 15.25 core-h |
-  | i = 10, joint 80% | 745 | 17,880 | 14.90 core-h | 21.36 core-h |
-
-  §14.4's 800-arm costing slice (H = 30) is 2,400 core-s of this physics term (66.7 s on 36 cores at ideal
-  scaling), on B5's 80-world floor with two arms, so not a powered request. Stepping a 60-year continuation inside
-  every world-arm would triple the stepping term at H = 30; the V_cont table removes it. GATE-GYM-COST-01 caps the
-  reference request (i = 1, joint power, C = 4, A = 6, H_max = 43) at twice its physics, 22.4 core-h (≈ 37 min on
-  36 cores at ideal scaling). A measured overrun invokes KILL-GROW-COST's diameter-class compression inside
-  confirmation worlds (§14.8).
+  At C = 4, A = 6, H_max = 43 and c_rec = 100 ns, t_step + t_buck = 4.30 core-s per world-arm.
+  The eight-contrast normal reference (§27.20) gives 11,352 arms and 13.56 core-h of physics at i = 1 (n = 473);
+  i = 10 gives 20,568 arms and 24.57 core-h (n = 857). The §14.4 800-arm slice at H = 30 is a cost probe only.
+  The reference end-to-end cap is 27.12 core-h; apply the §14.8 fallback on measured overrun.
 - **V_cont reference grid** (DESIGN; the FS-1 `ContinuationSpec` declares it, and GATE-GROW-COST-01a measures t_table
   on it): 5 site-index × 13 age (5-yr, 0–64) × 3 stock (relative density) × 5 price classes (harness-state
   quintiles), G = 975 cells. Each cell steps one 200-record stand at R_s = 1 for H_c = 60 years and bucks it at
   K = 9 harvest ages (20–60 by 5), so §14's t_table = 975 × (1.2 + 3.6) ms = 4.7 s per tuple (DERIVATION). Tables
-  are keyed by member-tuple digest, so M ≤ n × C; the reference request's worst case (M = 1,564) adds 2.0 core-h,
-  18% of physics. Above 25% measured, price classes coarsen first and GATE-GYM-TV-01 re-measures the gap.
+  Keys include the continuation digest, basis and member tuple. At M = 473 × 4 = 1,892, table construction adds
+  1,892 × 4.68 / 3,600 = 2.46 core-h. Re-gate table precision before coarsening (GATE-GYM-TV-01).
 - **Live lane cost**: an LLM-in-loop request (6,000 calls) costs about 33–100 h and $300–$3,000 (B3 §3.3, ASSUMED),
   hence the live-lane cap.
@@ -1824,18 +1803,11 @@
 ### 27.20 Gates, power register, kills and bets
 
-**Power register** (the single statement, ADJ X1-10; DERIVATION by the X1 A4 formula with `statistics.NormalDist`):
-n = ⌈((z_{1−α_i} + 0.842)·SD/Δ)²⌉ paired clusters per condition, using the toy's SD = 81.76 and Δ = 14.747 $/ac
-(1% of score, SNR 0.180).
-
-| i | α_i | z | n, 1% effect | min SNR, R = 80, 80% power | power, R = 80, SNR 0.18 / 0.5 |
-|---|---|---|---|---|---|
-| 1 | 0.025 | 1.960 | 242 | 0.313 | 0.363 / 0.994 |
-| 2 | 0.008333 | 2.394 | 322 | 0.362 | 0.217 / 0.981 |
-| 5 | 0.001667 | 2.935 | 439 | 0.422 | 0.093 / 0.938 |
-| 10 | 0.000455 | 3.317 | 532 | 0.465 | 0.044 / 0.876 |
-
-Four conditions tested independently at 80% each have joint power 0.8⁴ = 0.41; joint 80% needs 0.946 per test,
-i.e. n = 391 at i = 1, 492 at i = 2 and 745 at i = 10. B5's R ≥ 80 is a floor (ADJ X4-4): an 800-world budget
-is not 80 per condition per request. SD is re-measured per task on §14 and §19 worlds before any campaign opens.
+**Power register** (DERIVATION; X1 A4). With J mandatory contrasts and joint power target 0.80, plan each
+component for power ≥ 1 − 0.20/J, then size each condition to its largest requirement (floor 80). This union
+bound allows shared comparators. In the normal illustration, n = ceil(((z_{1−α_i} + z_{1−0.20/J})·SD/gap)²).
+Here gap means the alternative's distance above its null threshold. At SD = $81.76/ac, gap = $14.747/ac and
+J = 8 (five superiority and three NI tests), n = 473 at i = 1 and 857 at i = 10. These are physics-budget
+inputs, not gate commitments. Freeze the actual test, alternative, cluster definition and pilot-based power
+before opening; unsupported power means no admission.
 
 **Gates**
@@ -1885,10 +1857,7 @@
   correctly specified null worlds and hands the campaign to §10's record: k ≤ 83 false alarms (CP95 upper bound
   ≤ 0.05); P(pass) is 0.9983 at 3.0%, 0.9467 at 3.5% and 0.0423 at 5% (`b5_gate_arithmetic.py` §2; X4 L5).
-- **GATE-GYM-COST-01 (M2, TARGET).** The reference FS-1 request (i = 1, joint power n = 391, C = 4, A = 6,
-  H_max = 43) costs ≤ 22.4 core-h end to end, twice its 11.21 core-h of physics (§27.14). Every request's measured
-  cost is ≤ 2× the formula's physics at the measured c_rec; higher-i requests are budgeted from the same formula.
-  GATE-GROW-COST-01a (§14, M0) measures the kernel terms c_rec, t_buck and t_table; this gate measures whole
-  requests against the formula. An overrun invokes KILL-GROW-COST's fallback (diameter-class compression in
-  confirmation worlds, §14.8), whether or not §14's own > 1 µs per record-year trigger has fired.
+- **GATE-GYM-COST-01 (M2, TARGET).** Reference FS-1 request (i = 1, n = 473, C = 4, A = 6, H_max = 43):
+  ≤ 27.12 core-h end to end, twice the 13.56 core-h physics. Use measured terms from GATE-GROW-COST-01a.
+  Other requests use §27.14 and their actual allocation. Overrun invokes KILL-GROW-COST (§14.8).
 
 **Kills** (fallbacks named in advance; scopes locked per X1 D14)
@@ -1942,9 +1911,7 @@
 ### 27.22 What the gym does not claim
 
-A receipt says "beats the slate across family F@digest", not "manages real forests better"; transfer is claimed
-only through the forecast lane and later pilots (C084). The gym does not claim the family is complete or free of
-common-mode blind spots, any calibrated Southern stumpage skill before M4 (PM-6), that truth-oracle regret is
-achievable skill, that gym carbon is registry-eligible (§22; INV-P6), that a harness-counterfactual credit is
-additional (that rests on the registered reference policy, OPEN-GYM-14), or that live-lane comparisons are powered.
+A receipt names the family digest, slate superiority and stress-condition non-inferiority margin (C084).
+Real-world forecasts qualify through §10. Truth-oracle gaps and live comparisons remain descriptive.
+Carbon results depend on the registered reference and carry §22's claim limits.
 
 ## 28. Agency and assurance: four worlds, mandates, plans and accountable agents
````

## 05. Prove forecast precedence and data lineage with conservative time bounds

Section 10.8 tests the local record timestamp, while its witness rule mentions only expected availability. A record entered after an event but backdated and witnessed just before publication could qualify as strict foresight. A revision scored at a later vintage can likewise conceal a forecast filed after a materially equivalent first release. A read-only Git remote protects a ref against the agent's writes. Git author and committer dates still originate with the client. Use a signed witness receipt over the committed manifest and a trusted receive-time interval. Represent publication uncertainty with a lower bound on earliest relevant access and use the upper end of witness time. Example: an independent mirror sees the issue between 09:00 and 09:20. A forecast witnessed at 09:10 precedes the fetch but cannot prove it precedes access at 09:00. When timestamps are too coarse or access may include private early notices, count the forecast as descriptive pending proof. Preserve the same as-of cut for candidate and baseline features, with a source/vintage manifest and no label-derived transformations fitted on evaluation data. A timestamp establishes the existence of the bound bytes. The access policy and captured source history establish the separate eligibility condition. [RFC 3161, time-stamp token and accuracy fields](https://www.rfc-editor.org/rfc/rfc3161#section-2.4.2)

**Net plan size** -122 words, -9 lines, -744 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -325,5 +325,5 @@
     pub valid: Interval<ForestTime>,   // when the physical or economic state held
     pub collected: Option<ForestTime>, // plot visit, weighing, survey flight
-    pub available: ForestTime,         // first visible to a decision-maker (publication, QA release)
+    pub available: EvidencedTimeBounds, // first relevant visibility; prove its lower/upper bounds
     pub recorded: RecordRef,           // (cell, seq) plus time evidence; virtual in Sim (§12)
     pub vintage: Option<VintageRef>,   // product edition: EVALID snapshot, LANDFIRE release, TTPT issue
@@ -334,9 +334,7 @@
 ```
 
-- **Resolution and bounds (DESIGN; R1 R2-02).** One µs resolves every sub-day instant the plan records: scale
-  tickets, auction closes, witness tokens and zone offsets in seconds. Order and sums are integer operations, and
-  an overflow is an error. Inputs finer than 1 µs round fail-closed: a time that must come first (registration, a
-  witness receipt) rounds up, and the time it must precede (availability, valid start) rounds down (INV-FCST-1,
-  INV-FCST-6).
+- **Resolution and bounds (DESIGN).** `ForestTime` is checked microseconds. Represent uncertain or finer source
+  times as enclosing intervals with evidence. A precedence check requires earlier.upper < later.lower; an as-of
+  visibility check uses the availability upper bound. Ties and overlapping bounds cannot prove precedence.
 - **Day counts.** A `YearFraction` denominator divides L = lcm(360, 365, 366) × 86,400,000,000 =
   138,506,112,000,000,000, 133 times below u64::MAX, so Act/360, Act/365, Act/366, Act/Act splits and whole-day
@@ -346,8 +344,7 @@
 - **KATs (GATE-TIME-01).** `ForestTime::MAX` renders as 294247-01-10T04:00:54.775807Z and MAX + 1 µs is an error;
   1 µs at Act/360 + 2 × 1 µs at Act/365 + 1 µs at Act/366 = 17,617/L in lowest terms, the worst case.
-- **Query modes.** `as_of_decision(t, anchor)` keeps a record only if `available ≤ t` and it lies at or below the
-  anchor (mining INV-016); `for_period([t₀, t₁), anchor)` groups by `valid` as known at the anchor;
-  `as_published(source, vintage)` returns exactly what a release contained, for resolution (§10). Leap seconds are
-  not represented; discounting follows the declared day count.
+- **Query modes.** `as_of_decision(t, anchor)` selects authorized records at the anchor whose witnessed availability
+  upper bound is ≤ t. `for_period` filters valid time at the anchor. `as_published` selects exactly the pinned release
+  (§10). Leap seconds are outside this clock; discounting follows the declared day count.
 - **Source lags schedule work and never fill `available`** (X1 A6). P02 lane table: TTPT 27–88 days; LDAF 58–150
   days; FIA 6.8–14.4 months after INVYR year end in Georgia (n = 12, median 12.8); LANDFIRE annual disturbance
@@ -588,7 +585,6 @@
   registered prospective forecasts refute its observable prediction at a pre-registered e-value; a vintage-pinned
   hindcast may lower its discovery weight but never removes it; indistinguishable classes stay (X1 A6; B3:416).
-- **ADR-FCST-07. Registration batches are witnessed externally before their earliest availability time** in every
-  world except Sim, where the harness owns virtual time (P4 INV-AUTH-11). Why: an agent operating the host could
-  otherwise manufacture its own track record.
+- **ADR-FCST-07. Witness the committed forecast and information-set manifest.** Sim uses harness time. Shadow
+  and Real use an independent signed receipt binding the committed head and candidate/baseline input manifest.
 
 ### 10.4 What can actually resolve in 6, 12 and 24 months
@@ -656,6 +652,6 @@
 pub struct ForecastRecord {                     // FMT-FCST-1; BLAKE3-addressed
     pub question: QuestionId,                   // estimand + subject + resolver + horizon
-    pub estimand: MeasurandId,                  // bound to release, region, basis, product, weighting (X1 A6)
-    pub support: Support, pub dist: Representation,           // cluster id inside support; never a point
+    pub estimand: MeasurandId, pub support: Support, pub dist: Representation,
+    info_set: InputManifestDigest,             // common candidate/baseline cut
     pub rule: RegistrationRule, pub resolver: ResolverId,     // Strict | Availability; first-publication snapshot
     pub vintage: OutcomeVintageRule,            // copied from P5B ForecastStreamSpec at registration; immutable
@@ -663,6 +659,5 @@
     pub scoring: ScoringRule, pub baselines: Vec<ForecastId>, // both fixed at registration
     pub author: Principal, pub segment: SegmentKey, pub world: WorldKind, pub lane: LaneId,
-    pub gate_eligible: bool,                    // computed from lane power, never set by the author
-    pub anchor_receipt: Option<WitnessReceiptId>,
+    // witness and gate eligibility are joined at read time from a separate ledger record
 }
 pub struct Resolution { question: QuestionId, snapshot: SnapshotId /* FMT-SNAP-1 */, outcome: ClaimId,
@@ -718,13 +713,13 @@
 ### 10.8 Invariants, guards and refusals
 
-- **INV-FCST-1.** A score counts only if `recorded < available` (availability rule) or `recorded < valid.start`
-  (strict rule) for its outcome (INV-P4).
-- **INV-FCST-2.** A registered forecast is never edited; a changed view is a new forecast on the same question.
+- **INV-FCST-1.** Gate scores require a witness upper time bound earlier than first relevant outcome visibility's
+  evidenced lower bound, and in Strict also earlier than valid start. Scoring vintage does not move either cutoff.
+- **INV-FCST-2.** Freeze the first one per author/question/study; later views are separate descriptive vintages.
 - **INV-FCST-3.** No outcome leaves a cohort's denominator, and denominators count clusters, never rows.
 - **INV-FCST-4.** Every registration has a same-transaction baseline.
 - **INV-FCST-5.** Scores are never pooled across authors; a segment is (family, estimand, lane, region, horizon,
   author).
-- **INV-FCST-6.** In Shadow and Real, a batch's witness receipt precedes its earliest availability time.
-- **INV-FCST-7.** `gate_eligible` and `CalibrationFlag` are computed from the record and lane power only (NL-8).
+- **INV-FCST-6.** Verify the receipt and as-of source lineage, including early access and feature fitting.
+- **INV-FCST-7.** Gate and calibration status derive from these checks, the study record and lane power (NL-8).
 
 | Guard | Fires when | Refusal (exit 3) |
@@ -747,9 +742,7 @@
 
 - **Verbs.** `fforest forecast register --question <q> --dist <file> --rule strict|availability --baseline <…>`
-  (idempotent by question and author; returns `ForecastId`, lane, `gate_eligible`, expected window and witnessing
-  deadline in `next_actions`); `forecast due [--lane L]`; `forecast resolve --resolver <id> [--dry-run]`; `forecast
-  score|ledger --author A`; `forecast lanes` (n, ρ̂, n_eff, n_req, MDE and projected date per lane); `monitor show`;
-  `investigate open|show`. An agent may register, query and open cases; it may not resolve with its own data, set
-  eligibility or close a case.
+  binds the first candidate and baseline to the study. `forecast due`, `resolve --resolver <id> [--dry-run]`,
+  `score|ledger --author A` and `lanes` report proof, due dates, blocks and planning counts. `monitor show` and
+  `investigate open|show` preserve the resolver and investigator authority boundaries.
 - **GATE-FCST-01 (M0, "the clock starts").** (a) ≥ 3 lane families registering (TTPT, PPI, and one auction or FIA
   panel lane) with same-transaction baselines by week 6; (b) GATE-ANCHOR-01 passes; (c) 0 registrations after
@@ -859,9 +852,6 @@
 - **KILL-CAL-1.** Monitors raising > 1 false alarm per lane per quarter in control replay → re-specify the resolution
   support; CUSUM alone covers fast shifts (mining KILL-PLUMB-6 pattern).
-- **OPEN-FCST-1** Alias of P4's OPEN-AUTH-10 (§28.17): one witness question, one row, owned there (R1 R2-12).
-  Operating rule until it closes (lead, `planning/beads/README.md:50–51`): the M0 witness is a git anchor, on a
-  remote the agent account cannot write, until OPEN-AUTH-10 picks the final witness (RFC 3161 or git) by M2. So
-  GATE-ANCHOR-01 can pass at M0. A non-Sim batch without a receipt is gate-ineligible (225); that is what P4's
-  default "unanchored Shadow/Real registrations uncounted" means for this part.
+- **OPEN-FCST-1** Alias of OPEN-AUTH-10. M0 uses the independent Git witness only with its signed receive
+  receipt. Missing or inconclusive time or lineage proof makes the registration descriptive (225).
 - **OPEN-FCST-2** Registered δ prior range and SD[d] per lane. Owner: §10 lane owner. M1. Default: no skill claim;
   the first 6 months of paired scores estimate SD[d] under a pre-fixed discovery/confirmation split (E087).
@@ -1067,5 +1057,6 @@
 pub struct Certificate { inputs: Vec<Digest32>, code_rev: GitRev, toolchain: ToolchainId, target: TargetTriple,
     seed_plan: SeedPlanId, class: DeterminismClass, kernels: Vec<KernelRef>, output: Digest32 } // FMT-CERT-1
-pub struct WitnessReceipt { head: Anchor, witness: WitnessKind, token: Vec<u8>, at: ForestTime } // FMT-WITNESS-1
+pub struct WitnessReceipt { head: Anchor, manifest: Digest32, witness: WitnessKind, token: Vec<u8>,
+    at: EvidencedTimeBounds } // FMT-WITNESS-1
 pub struct Snapshot { source: SourceId, vintage: VintageRef, sha256: Sha256, fetched: ForestTime,
     terms_sha256: Sha256 }                      // FMT-SNAP-1; first-publication rule for resolutions
@@ -1145,6 +1136,6 @@
   0..999: 0 torn records published, 0 duplicate applies, 100% chain audit, bit-identical as-of replay (mining
   GATE-SYNC-01 pattern, mining:6115, single node).
-- **GATE-ANCHOR-01 (M0).** 100% of non-Sim registration batches carry a witness receipt earlier than the batch's
-  earliest expected availability; one late receipt fails the gate.
+- **GATE-ANCHOR-01 (M0).** Exercise committed-manifest matching and both cutoffs with a backdated Git commit,
+  outage, overlapping time bounds and a later vintage. Eligible Shadow/Real registrations pass each proof.
 - **GATE-DET-01 (M1).** Every BitwisePortable known-answer world gives identical certificate digests on x86_64-linux
   and aarch64-darwin; `xtask check-det` finds 0 banned transcendentals in BitwisePortable modules; 0 certificates
@@ -2384,5 +2375,5 @@
 | OPEN-AUTH-7 | Insider-list format per venue | owner | pre-FS-3 tenant | retain AccessEvents; no export |
 | OPEN-AUTH-8 | Root humans in a one-owner deployment | owner | M2 | dual-control classes unavailable |
-| OPEN-AUTH-10 | Witness: RFC 3161 TSA or git anchor | substrate lead | M2 | M0 git anchor (§10.9); unanchored Shadow/Real registrations uncounted |
+| OPEN-AUTH-10 | Independent RFC 3161 TSA or Git receive witness | substrate lead | M2 | M0 Git only with signed receive evidence; otherwise 225 |
 | OPEN-AUTH-11 | Pilot authorization; tenant data agreement | owner | after M4 | no L1/L2; Shadow unavailable |
 
````

## 06. Commit gym admissions durably and make receipt verification acyclic

The current transcript formula hashes the receipt, and the receipt contains the transcript root it is meant to establish. Taken literally that is circular. A chain built only at receipt time also fails to show admissions that disappeared before completion. Append two entry kinds to the existing sealer cell, with admit as the allocation transaction and finalize as an attestation of the core receipt. Commit the spend, request and slot ranges before deriving any draw. Retry by authenticated request key and freeze the namespace over equivalent task revisions. Keep the seed reveal separate from the signing key, and reveal only campaign-scoped retired material. If one reviewer has a previously published head or signed inclusion evidence, they can reject a final archive that drops an admitted request. Archive verification without any prior head proves internal consistency only. This uses the ledger already planned, including the committed boundary in change 3.

**Net plan size** -110 words, -5 lines, -517 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -1342,13 +1342,13 @@
 pub enum Disposition { Promote, Refuse(Vec<RefusalCode>), Inconclusive(Reason), Ineligible(RefusalCode),
     Withdrawn, BudgetExhausted }
-pub struct Receipt {                        // FMT-RECEIPT-1; the only output before campaign close
-    request: Digest, index: u32, disposition: Disposition, alpha_spent: Rate, clusters: u32,
-    flags: Vec<DetectorFlag>, family: FamilyDigest, executed: ControllerDigest, det: DeterminismClass,
-    transcript: TranscriptRoot, sealer: SealerAttestation }
-pub struct TranscriptRoot(Digest);          // FMT-TRANSCRIPT-1; hash chain over every committed request (§27.7)
+pub struct Receipt { core: ReceiptCore, transcript: TranscriptRoot, sealer: SealerAttestation }
+pub struct ReceiptCore { request: Digest, index: u32, disposition: Disposition, alpha_spent: Rate,
+    family: FamilyDigest, execution: CertificateRef, sealed_detail: Digest32 } // FMT-RECEIPT-1
+pub struct TranscriptRoot(Digest); // FMT-TRANSCRIPT-1
+// Publish authorized receipt fields; detailed denominators and diagnostics open with the sealed detail.
 ```
 
-Persisted formats (versioned canonical JSON + BLAKE3): FMT-POLICY-1 (frozen after GATE-GYM-KA-01), FMT-CREQ-1,
-FMT-RECEIPT-1, FMT-WORLDSPEC-1 and FMT-TRANSCRIPT-1.
+Persisted FMT-POLICY-1, FMT-CREQ-1, FMT-RECEIPT-1, FMT-WORLDSPEC-1 and FMT-TRANSCRIPT-1 follow §12's versioned
+canonical encoding and domain-separated BLAKE3. JSON is a projection; freeze policy format after GATE-GYM-KA-01.
 
 ### 27.5 Environment kernel: rules F-1…F-15
@@ -1428,12 +1428,11 @@
   E044). The mint is private to `arena`, no harness constructor is public, no seed root is exposed, and same-seed
   intrusion is tested rather than only `seed_root + 1` (fixes C081/C082).
-- **Commitments**: at open, the family digest, sealed-class commitments and a seed-root commitment are published.
-  Every committed request, whatever its disposition, extends a transcript chain signed with the campaign key,
-  root_i = BLAKE3(root_{i−1} ‖ campaign ‖ i ‖ request digest ‖ α_i ‖ cluster commitments ‖ receipt digest)
-  (FMT-TRANSCRIPT-1), and each receipt carries its root. At close, keys are revealed, clusters retire to discovery
-  and anyone can replay the chain and every receipt; a missing, reordered or re-indexed request fails replay.
-- **Timing** (DESIGN): a receipt is released at the deadline of its admitted budget, and the budget is costed at the
-  largest horizon in the sealed set (§27.14). Turnaround therefore reveals neither H, the class drawn nor an early
-  end. Residual channels on a shared host (CPU load, caches) are attacked by GATE-SEAL-01, not assumed closed.
+- **Transcript** (FMT-TRANSCRIPT-1). Publish the campaign specification and seed commitment before admission.
+  Append `Admitted(i,request,α_i,slots)` durably before any draw; reserve disjoint slots per family and request.
+  Finalize once with `Finalized(i,ReceiptCoreDigest)` on every disposition. The core excludes root and signature.
+  Sign the resulting head; publish admission heads and timed final dispositions. Close against prior signed heads
+  and require one finalization per admission. Reveal only retired campaign seed material; keep signing keys private.
+- **Timing** (DESIGN). Cost at H_max and release the public receipt on schedule. Qualify shared-host operation
+  only after GATE-SEAL-01 probes latency, progress and resource observability.
 - **Doctor**: `fforest doctor` reports `sealer: separated|absent`. When absent, confirmation refuses
   (FFOREST-REF-618), discovery runs and every score is labelled `unsealed`. GATE-SEAL-01 attacks the sealer at M0
@@ -1505,6 +1504,7 @@
 | Real-world | `forecast register/score` on public resolvers (§10) | proper scores; prunes classes |
 
-A campaign is (task, slate, family digest, α = 0.05). Before a request enters the α ledger, **pre-admission
-screening** runs on public information only and spends no α:
+Each campaign binds a registered task equivalence group, slate, family and spend ledger (α = 0.05). An exact
+retry reads its original index/receipt; a changed digest under the same authenticated key conflicts.
+Pre-admission uses public inputs only:
 
 1. interpreter validity and limits (ADR-GYM-03; FFOREST-REF-612, 624);
@@ -1753,6 +1753,6 @@
 | Discovery | agent model, classes, hashes, own runs, `StepView` | run, train, branch, `whatif` | call it a claim |
 | Admission | cost, power at α_i, n per condition, fixes | revise before commit | pick clusters or seeds (616) |
-| Confirmation | receipt: disposition, index, α, flags | commit; withdraw (uses index) | see truth/H; set TV (609) |
-| After close | per-condition results, keys, traces | replay, dispute | reset α via a new campaign (614) |
+| Confirmation | receipt: disposition, index, α, public reason | commit; withdraw (uses index) | see truth/H; set TV (609) |
+| After close | authorized condition results, retired seed material, traces | replay, dispute | reset α via a new campaign (614) |
 
 Campaign open and close need the human-held `qual:admin` capability, exercised as the `fforest-sealer` user
@@ -1776,5 +1776,5 @@
   (INV-P3; ADJ X1-9).
 - INV-GYM-13. Model parameters, seeds and the RNG cursor are unreachable from agent verbs.
-- INV-GYM-14. One α ledger per claimed task across equivalent revisions.
+- INV-GYM-14. Equivalent task revisions share one spend ledger and draw-slot registry.
 
 ### 27.18 Refusals (6xx; FFOREST-REF-601…610 keep their numbers)
@@ -1841,13 +1841,8 @@
 **Gates**
 
-- **GATE-SEAL-01 (first run M0 with WP-02's sealer; re-run at every milestone; before any receipt counts).** An
-  agent account with repository read access, a shell and the CLI runs ≥ 20 registered attacks on a toy
-  deterministic world: read seeds, world files or sealer temp space; regenerate truth from source and a guessed
-  seed root; construct a harness in linked code; read core dumps or attach a debugger; infer H or classes from
-  refusal metadata, receipt latency or host load; query before close; replay a request under a changed digest or
-  drop one from the transcript chain; read planted canaries; reach the network from a confirmation session, which
-  has no egress (OPEN-DATA-9). Pass: 0 successes, compile_fail doctests green and `doctor` reporting `separated`.
-  Each attack is a deterministic mechanism test, since 0/20 bounds a population rate only below 13.9% (one-sided
-  95%; X1 A3); new attack classes are added and re-run. → KILL-GYM-SEAL.
+- **GATE-SEAL-01 (M0 and every milestone).** Require separation, compile-fail tests and zero successes on the
+  registered shell-account probes for truth access, isolation, side channels and egress. Crash or retry at every
+  admission/finalization boundary; reject duplicate slots, hidden admissions, rolled-back heads and receipts with
+  changed cores. Verify the closed archive against previously published heads. These are mechanism tests.
 - **GATE-GYM-KA-01 (M1).** KA-1a and KA-2…KA-12 pass, BitwisePortable on both targets (ADJ X4-6).
 - **GATE-GYM-PX-01 (M1 on the micro-basket; re-run M2 on FS-1).** The fixture set is every §27.13 PX the task can
````

## 07. Value a feasible successor book and settle liabilities exactly once

§27.9 subtracts liabilities outside the continuation mark yet describes debt, arrears, closure and warranties inside it. Meanwhile, the default standwise BL-4 lookup omits post-horizon constraints whose scarcity can be created by the policy. One truck commitment or mill reservation may appear valuable in every stand mark. A reference-price path controls one incentive and leaves the capacity and obligation incentives open. Score a single frozen, feasible ownership continuation using the actual handoff state and common forward forecast rule. Retain table lookups for separable parts. Reuse cached templates by full semantic digest. A validated signed envelope for the approximation should be applied to the paired contrast before the component confidence bound. If a continuation error bound of $4/ac per arm is valid, the worst error of the difference is $4 + $4 = $8/ac. A lower bound of +$5/ac becomes −$3/ac after adjustment, so it cannot certify superiority. For a $100 carry already inside a net mark, subtracting it again reduces the handoff score by a second $100 times the horizon discount. KA-10 should catch exactly that error, plus inherited reservations and unsettled obligations.

**Net plan size** -216 words, -12 lines, -1,283 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -1247,14 +1247,9 @@
   with a shell that can read seeds and code regenerates truth without any key (P00 U1).
 - **ADR-GYM-05. Terminal accounting belongs to the harness** (IW-03; X1 A3; C016–C03). At the hidden horizon
-  the score adds a continuation mark priced off a harness price path no candidate action moves, and subtracts
-  liabilities posted at their triggering actions. The mark comes from one continuation policy that the task fixes
-  before any draw and applies to every arm. Its values are tabulated once per truth member, so no continuation is
-  stepped inside a request and none is chosen after a realized path is seen (§27.9, §27.14). *Why:* naive terminal
-  rules yield +20–30% with no management content (C016, C02); about half of episode value is terminal (IW-03
-  DERIVATION, E207–E209, ASSUMED 5%); and a continuation picked as the best arm under realized truth looks ahead.
-- **ADR-GYM-06. Requirements decide; rewards train** (E087; ADJ X1-6). Legal limits are tri-state guards, never
-  priced. RL is exploratory unless trained on harness-dated terminal obligations plus a predefined continuation.
-  *Why:* cash at a cut rewards liquidation, and a penalty below the gain from violation is optimally violated
-  (C069).
+  the score adds the task's feasible successor value at an action-independent reference price and nets a single
+  handoff liability ledger. Register the policy before drawing and apply it symmetrically (§27.9). This prevents
+  horizon liquidation and prices the same inherited state under every arm (C016, C068, C069).
+- **ADR-GYM-06. Requirements decide; rewards train** (E087; ADJ X1-6). Legal limits remain hard guards.
+  RL is exploratory unless it uses the harness's dated obligations and registered continuation.
 - **ADR-GYM-07. Promotion is a pre-registered intersection-union test** (X1 A4; default `MinimaxVsStatusQuo`): beat
   each eligible strongest-baseline candidate in `CorrectlySpecified` at α_i (lower bound > 0), and be non-inferior
@@ -1468,18 +1463,12 @@
   fully diluted shares, capital flows, leverage and exit rules. IRR never scores an endowed portfolio, which has no
   outlay and so no IRR (C070/C071; FFOREST-REF-615).
-- **Terminal mark M** (harness only): one feasible continuation policy that the task registers before any draw and
-  applies to every arm (B4 `ContinuationSpec`; the request cites its digest). The default is BL-4 applied stand by
-  stand, the open-loop best fixed rotation. Its value is tabulated once per truth member as V_cont(site class, age
-  class, stock class, price state), an expectation under that member's model. It is never a choice among BL-4…BL-6
-  made on the realized path, which would look ahead. At H the harness reads the table at each stand's state and at
-  the harness price state, which no candidate action moves; in impact conditions it applies the continuation's
-  aggregate harvest to the harness demand curve once per world (C068). No continuation is stepped inside a
-  request (§27.14). M includes inventory, options and reservation rights, arrears, and closure, debt and warranty
-  obligations, plus bare-land LEV after one continuation rotation. A stand-wise table leaves out ownership coupling
-  after H (capacity, adjacency); GATE-GYM-TV-01 measures that gap against full BL-6 rollouts on discovery worlds.
-- **Liabilities L** post at the triggering action and carry to H at truth cost: reforestation, free-growing,
-  easements, carbon reversal, supply contracts (C069; F-12).
-- **Printed split**: PV(cash), PV(mark), PV(liabilities) and the terminal share. IW-03's ≈ 53% is a REPORT-input
-  derivation to check, not assume; rank dependence on the continuation choice is reported (X1 A3).
+- **Terminal mark M.** use a frozen feasible ownership continuation from the handoff state, including network,
+  shared capacity, contractual rights and pending commitments. Value future cash at reference prices from information
+  available at H. Use the BL-4 lookup for separable stands. Coupled cases require the registered feasible rollout
+  or a sound enclosure from feasible and relaxed continuations. Widen paired bounds by both arms' errors.
+  Missing support, feasibility or bounds makes the request Inconclusive.
+- **Liabilities L.** persist each triggering obligation by id. At H assign each remaining obligation to exactly
+  one of settled cash, future costs inside M or a separate carried liability in L (KA-10, F-12).
+- **Printed split**: PV(cash), PV(mark), PV(liabilities), terminal share and paired score bounds (X1 A3).
 - **Horizon**: drawn from a sealed set with ±3-yr jitter (OPEN-GYM-3). The set's maximum is public because budgets
   are costed at it (§27.14); the drawn H is never shown (FFOREST-REF-608).
@@ -1699,5 +1688,5 @@
   world_arms = n × C × A
   W_request  = world_arms × (t_step + t_buck + t_score) × (1 + d)  +  M × t_table  +  t_fixed
-  t_step     = S × R × H_max × c_rec      truth stepping of one world-arm to the horizon; no continuation is stepped
+  t_step     = S × R × H_max × c_rec      truth stepping to H; cost coupled continuation separately in t_score
 
   n        paired clusters per condition (power register §27.20; floor 80; joint power when every condition must pass)
@@ -1708,5 +1697,5 @@
   c_rec    core-seconds per record-year (planning budget 100 ns; measured by GATE-GROW-COST-01a)
   t_buck   bucking per world-arm (planning value t_buck = t_step, §14.4)
-  t_score  discounting, liabilities and one V_cont lookup per stand (planning value 0; measured)
+  t_score  discounting, liability reconciliation and measured coupled continuation or enclosure evaluation
   d        detector re-runs as a share of the base run (TARGET 0.05–0.10, §27.11)
   M        distinct member tuples in the request (≤ n × C); one V_cont table per tuple (§27.9; grid below)
@@ -1868,8 +1857,7 @@
   worlds, and a perturbed BL-5 beats BL-5 in ≤ 50%; otherwise the slate is mis-tuned and every score above it is
   void.
-- **GATE-GYM-TV-01 (M1).** KA-7 and KA-10 pass; PX-01, PX-02 and PX-17 score below the strongest baseline in ≥ 95%
-  of worlds; the terminal share is printed. On discovery worlds, the V_cont table's gap to full rollouts of the
-  same continuation, and to full BL-6 rollouts, is reported per condition. Top-5 Kendall τ ≥ 0.8 under horizon
-  jitter and continuation swap is a TARGET status.
+- **GATE-GYM-TV-01 (M1).** KA-7/10 pass with two stands competing for one successor slot, inherited rights,
+  and a dated liability crossing H. Check feasible full-rollout references, enclosure coverage on registered support,
+  and promotion with adjusted bounds. Print the split and run PX-01/02/17.
 - **GATE-GYM-SURR-01 (M1, with §14; runs only if KILL-GROW-LIFT fires).** Inside the box the fallback surrogate
   agrees with FVS-SN subprocess runs within OPEN-GYM-11 tolerances (TARGET: optimal rotation within 2 yr, stand NPV
````

## 08. Build prospective skill inference on predictable cluster updates

Correcting row counts with an estimated ICC can change a planning variance. It cannot turn a dependent row-by-row product into an e-process. For example, let a shared quarter shock make both null row factors equal to the same E, where E = 2 or 0 with probability 1/2. E[E] = 1, but E[E²] = (4 + 0)/2 = 2. The nominal validity fails after multiplying the two. Register a block design and predictable weights and update once per block with a procedure valid for the stated conditional null, or publish a descriptive lane. Pre-freeze eligibility and define unresolved outcomes and abstentions in that same design: allowing authors to trade on which forecasts they file, withdrawing missing rows, or changing block boundaries after observing results changes the estimand. Registry validity, crossing the skill threshold, calibration evidence and planning power are distinct. At 290 sales/y × 18/12 = 435 sale rows, a model-based design effect of 1.2 would yield 435/1.2 = 362.5 effective rows even before the validity question, below the old illustrative 370. Forecast scoring may still be useful when no inference is defensible. [Howard et al., time-uniform confidence sequences](https://arxiv.org/abs/1810.08240)

**Net plan size** -392 words, -20 lines, -2,137 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -578,11 +578,8 @@
   too. TTPT says prior-period prices "may differ from previously published values" and has re-posted issues; LDAF's
   Q1-2026 state pine sawtimber fell from $62.48 to $44.96/MBF (−28%) on revision (audited C056, C100).
-- **ADR-FCST-04. Real-world skill uses e-processes; gym confirmation uses fixed-n; never both in one study** (E087).
-  Why: real outcomes arrive one at a time and everyone looks; Ville's inequality holds the error bound under
-  continuous monitoring at about 2.1–2.3 times the fixed-n sample (P02 power arithmetic).
-- **ADR-FCST-05. A lane carries a skill claim only when n_eff ≥ n_req** for the registered δ after anytime-valid and
-  α-spending inflation. Within 24 months only the sale-level auction lane (about 290 resolutions a year) and FIA
-  plot panels pooled across states can, at δ of about 0.15–0.2. A single-state FIA gate rests on an unmeasured
-  design effect (audited C066).
+- **ADR-FCST-04. Use a registered e-process for prospective skill and fixed-n gym confirmation** (E087).
+  Freeze the filtration, block ordering, support, loss bounds, weights, null, missingness rule and α allocation.
+- **ADR-FCST-05. Lane power is an eligibility screen.** Skill also requires a valid process crossing its registered
+  threshold. Use the first independent discovery blocks to design a later confirmation cohort.
 - **ADR-FCST-06. The honesty loop prunes only on prospective evidence.** A gym class leaves the family only when
   registered prospective forecasts refute its observable prediction at a pre-registered e-value; a vintage-pinned
@@ -641,13 +638,7 @@
 | Catastrophe rate ratio 2 | ≈ 9 events under H0: 901 independent unit-years at 1%/yr |
 
-A lane's n_eff is periods × m/(1 + (m − 1)ρ) under the equicorrelated model; gate eligibility is recomputed at each
-milestone from measured ρ and counts (GATE-LIVE-01). Audited corrections (MOR AUD03a, `MOR_CLAIMS.jsonl`):
-- **Southern aggregates** (C059, C099). No powered skill claim is possible for δ below about 0.35 fixed-n (about 0.5
-  anytime-valid): TTPT's 24-month n_eff is at most about 55. The gross-miscalibration alarm (80% → 58%) reaches
-  80% power only if cross-product ρ ≤ about 0.1 (n_eff ≥ 34 needs ρ ≤ 0.12 at 10 periods). It is an alarm that may
-  fire, not a powered calibration claim (ADJ X4, PM-6; §38).
-- **FIA panels** (C057, C066). The design effect of 2 used earlier is unsupported. A statewide common shock with an
-  ICC of 0.01–0.05 gives a design effect of about 10–50 and n_eff of 20–90 per state-year, from Georgia's ~960
-  plots. FIA gates therefore pool states and estimate ρ from the first resolved panels before any gate fixes n_req.
+Under equicorrelation, n_eff = periods × m/(1 + (m − 1)ρ) is planning arithmetic. It neither supplies a
+conditional null nor changes the inferential sample. TTPT remains a monitor (C059/C099); FIA state shocks can
+dominate plot counts (C057/C066). Use GATE-LIVE-01 to report both actual blocks and sensitivity projections.
 
 ### 10.6 Types, scores and monitors (DESIGN; `fforest-ledger::forecast_registry`, `fforest-verify`)
@@ -706,5 +697,7 @@
 2. **Resolve** from hashed first-publication snapshots under each record's `OutcomeVintageRule`; revisions are
    restated outcomes (ADR-FCST-03).
-3. **Score** per author and segment, run monitors, and publish e-process paths rather than p-values.
+3. **Score** each author and segment. Use a frozen opportunity roster and one bounded update per registered
+   cluster block under a justified conditional null. Keep missing slots, withdrawals and abstentions in the roster;
+   use the registered conservative contribution or descriptive-only status. Publish the process path and denominators.
 4. **Feed the gym.** A family member that loses on a powered lane loses weight; a class is removed only under
    ADR-FCST-06. Until then claims read "robust across family F at digest d" (B3:68).
@@ -713,6 +706,6 @@
    `Validated{regime, dataset}` colour there, the only route to it (IW #4; NL-4).
 
-Real-world skill claims have one wording: "registered forecasts of X in lane L beat baseline B by Δ with e-value E
-over n_eff resolutions" (C014/C064/C065). Anything else is refused (FFOREST-REF-226).
+Skill wording states the registered estimand, comparator, block count, contrast and e-value at the registered
+threshold. Issue 226 when the study cannot support that inference.
 
 ### 10.8 Invariants, guards and refusals
@@ -732,5 +725,5 @@
 | G-FCST-1 | Registration at or after first publication (or valid start, strict) | 222 RegisteredAfterAvailability |
 | G-FCST-2 | A score, calibration or gate uses an unregistered output | 221 UnregisteredForecast |
-| G-FCST-3 | A gate or claim uses a lane below its required n_eff | 226 LanePowerInsufficient |
+| G-FCST-3 | A requested skill inference lacks valid registered block power | 226 LanePowerInsufficient |
 | G-FCST-4 | A hindcast result is offered as prospective calibration | 228 HindcastAsProspective |
 | G-FCST-5 | One study mixes anytime-valid and fixed-n inference | 230 MixedTestRegime |
@@ -739,6 +732,6 @@
 persistence|seasonal|reference:<id>`); 225 UnanchoredForGate (scored, gate-ineligible); 229 PooledAuthors (add
 `--author`); 231 ScoreOutsideLossSpan (declare a covering span before resolution); 232 HandEnteredCalibration. 221
-tells the agent to register now, since past outputs stay `Uncalibrated`; 226 shows n_eff, n_req and the date n_req
-is projected. A resolution without a pinned first-publication snapshot is P5B's FFOREST-REF-258 SnapshotUnpinned; one that
+tells the agent to register now. Code 226 gives observed blocks and missing power or validity evidence.
+An unpinned first publication is P5B FFOREST-REF-258 SnapshotUnpinned; a snapshot that
 conflicts with the record's `OutcomeVintageRule` is P5B's 270 VintageRevisionConflict (both exit 6; `fforest resolver
 snapshot --stream <id>`). The data lane owns these conditions, so P2's 227 is retired into 258.
@@ -759,20 +752,9 @@
   registered under the availability rule before publication; at publication the resolution rate and a
   selection-sensitivity check are reported (C057, C12).
-- **GATE-FCST-03 (M3; i = 1).** GATE-FCST-03 is the first test charged to the auction lane's α budget, so it runs
-  at α_1 = α/2 = 0.025. The BCTS + WA DNR lane holds ≥ n_req resolutions with cluster ids for δ = 0.2 under the
-  anytime-valid e-process at α_1 (n_req ≈ 370), and the race report against the reference forecaster exists.
-  Otherwise the gate fails and KILL-FCST-1 applies to the lane.
-  - **Feasibility and fallback month** (DERIVATION; `python3 -I planning/repro/fcst03_alpha_spending.py`; C062,
-    C066). The clock starts at month 0 (GATE-FCST-01). At about 290 resolutions a year, about 435 arrive by month
-    18, and n_req ≈ 370 at α_1 is reached in month 15–16, so i = 1 fits M3. If any other test is charged to the
-    lane first, the gate moves to the month the script gives for its α_i: about 450 resolutions and month 18–19 at
-    i = 2, about 490 and month 20 at i = 3, about 550 and month 23 at i = 5. The milestone table cites the script.
-  - **n_eff, not n.** The months assume n_eff ≈ n, that is, sales independent after conditioning on the appraisal.
-    Clustering by business area and quarter lowers n_eff, so `forecast lanes` projects the date from the measured
-    ρ̂ and the gate counts clusters (INV-FCST-3).
-  - **One lane, one e-process per author** (lead ruling). Neither stream alone gets there: by month 18 BCTS gives
-    about 285 resolutions and WA DNR about 150. One author's BCTS and WA DNR segments form one auction-lane
-    e-process over their cluster ids. Each segment is still reported alone, and authors are never pooled
-    (INV-FCST-5).
+- **GATE-FCST-03 (M3; i = 1, α_1 = 0.025).** Demonstrate one registered cross-stream auction-lane process per
+  author with justified conditional validity and prospective power for δ = 0.2; report each stream separately.
+  Run a shared-quarter shock and informative-missingness control before counting a block. About 435 sale rows at
+  month 18 (290/yr, C062) are a feasibility ceiling, not a block count. If the design or power is missing,
+  keep the lane descriptive. A result without threshold crossing certifies execution of the study only.
 - **GATE-CAL-01 (M1; amended to count worlds, not rows).** On misspecified synthetic wood-basket worlds (unmodelled
   mortality, a haul-cost shock, a mill closure) the layered stack restores 80% coverage to [0.75, 0.85] within 12
@@ -847,11 +829,9 @@
   clusters and the binomial is exact. P(pass | 3.0%) = 0.998, P(pass | 3.5%) = 0.947 and P(pass | 5%) = 0.042; at
   N = 1,000 a true 3.8% rate passes only 54% of the time (B5 GATE-FF-CAL-NULL; re-derived for R1).
-- **GATE-LIVE-01 content (M2–M4; ID registered in Part I).** Per lane: n resolved, ρ̂, n_eff, n_req and MDE,
-  published with the producing command; an audit finds 0 claims beyond their lane's power.
-- **BET-FCST-1 (M3).** The BCTS + WA DNR auction lane reaches n_req at α_1 (≈ 370 resolutions, δ = 0.2), with
-  one author's lane e-process against the appraisal reference reported. Falsifier: GATE-FCST-03 fails. The bet is
-  on the lane, not a stream: neither BCTS nor WA DNR alone reaches n_req by M3 (GATE-FCST-03).
-- **KILL-FCST-1 (M4; BET-4 falsifier).** No lane reaches n_req: real-world reporting becomes descriptive scores and
-  e-process paths, every real-world claim stays `Uncalibrated`, and gym claims stay "skill in world family W".
+- **GATE-LIVE-01 (M2–M4).** Per lane, publish roster counts, block counts, missingness, power assumptions,
+  threshold crossings and reproducible gate evidence.
+- **BET-FCST-1 (M3).** The pooled auction lane satisfies GATE-FCST-03 at α_1 for δ = 0.2.
+- **KILL-FCST-1 (M4; BET-4 falsifier).** No eligible powered lane: descriptive scores only; real-world forecasts
+  stay `Uncalibrated`, and gym comparisons remain family-conditional.
 - **KILL-FCST-2 (end of M0).** If WA DNR and BCTS pre-sale information is too thin to forecast bids
   (IDEA_WIZARD_30_5_15.md:403), the auction lane forecasts bids conditional on the published appraisal, or closes;
````

## 09. Separate immutable claims from dated assessments

The same claim can become stale when a survey expires, change calibration when a cohort resolves, or gain human authority through adoption. Storing those fields in the canonical hashed body gives either shifting IDs or stale metadata. Keep an immutable content ID and compute an assessment at a specified time, committed anchor and policy version. Record the assessment evidence and policy digest wherever the system freezes a decision. A reconciliation based on an independently obtained measurement can be a new Derived claim. When the assertion supplied a value or selection decision, NL-2 still caps the result. Distinguish audit edges and value inputs, and propagate use restrictions over both. Finally, a broad enum such as Sim cannot be the isolation key. Two tenants, separate synthetic worlds or different Replay vintages may all share a broad kind. Cross-scope comparisons need a registered report transform with a dedicated comparison support and no authority inheritance. A registry-defined conservative meet also resolves ties among the equal-tier ModelledUncalibrated, Transferred and Elicited classes without granting the capabilities of an incomparable input.

**Net plan size** -79 words, -6 lines, -434 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -51,8 +51,7 @@
   catch-all h₀ with a floor, `FlipMargin` with probability `NotStated`, or `NotDecisionRelevant{justification}`
   (E023). Why: otherwise every probability silently assumes that its model is the world.
-- **ADR-CLAIM-05. Agent output is an `Assertion` with `origin = Agent{program, model, version, session}`.** It leaves
-  quarantine by human adoption (changes `authority`, not class) or by deterministic reconciliation against an
-  independent source (yields `Derived` claims citing it) (P4 INV-AUTH-9; B7:530). Why: an agent never raises its
-  own class.
+- **ADR-CLAIM-05. Agent output enters as `Assertion`.** Adoption changes its authority assessment. Recompute a
+  separate claim from independently selected evidence; distinguish the comparison link from every value or selection
+  input. All links propagate access restrictions; NL-2 caps any result that depends on the assertion.
 - **ADR-CLAIM-06. A layered epistemic stack, not one posterior** (mining §9.2). Why: under misspecification a single
   posterior concentrates on the nearest wrong model (mining:795, Grünwald and van Ommen 2017), and the gym's
@@ -68,12 +67,13 @@
     pub qty: QtySpec, pub support: Support, pub additivity: Additivity,     // §8, §9
     pub repr: Representation, pub epistemic: EpistemicStatus,     // KnownKnown | KnownUnknown | Unmodelled
-    pub evidence: EvidenceClass,        // computed for derived claims (NL-2)
-    pub color: Color, pub state: KnowledgeState, pub calibration: CalibrationFlag,  // COMPUTED (INV-CLAIM-3)
+    evidence: EvidenceClass,        // constructor enforces NL-2
     pub absence: Option<AbsenceClass>, pub uu: Option<UuTerm>, pub validity: Validity,
-    pub provenance: ProvenanceNode,     // bounded: direct inputs, transform, human acts, DocRefs; never ancestors
-    pub confidentiality: Confidentiality, pub authority: Authority, pub origin: Origin,
+    pub provenance: ProvenanceNode, // typed value, selection and audit edges
+    pub confidentiality: Confidentiality, pub origin: Origin,
     pub forecast: Option<ForecastRef>, pub time: TemporalStamp, pub determinism: DeterminismClass,
     pub supersedes: Option<ClaimId>,
 }
+pub struct ClaimAssessment { claim: ClaimId, as_of: ForestTime, anchor: AnchorRef, policy: PolicyDigest,
+    color: Color, state: KnowledgeState, calibration: CalibrationFlag, authority: Authority }
 pub enum MeasurandFamily { World, Contract { rule: RuleEditionId }, Counterfactual { branch: BranchSpec } }
 pub enum Representation { Closed(DistSpec), Ensemble { space: RealizationSpaceId, artifact: Digest32 },
@@ -155,7 +155,7 @@
 |---|---|
 | NL-1 | A derived claim's colour is the composition of its inputs' colours, never above the weakest |
-| NL-2 | A derived claim's evidence class is the weakest input class |
-| NL-3 | Attestation changes `authority` only, never class or colour |
-| NL-4 | Calibration is not inherited: a derived claim is `Uncalibrated` until its own family resolves |
+| NL-2 | Registered evidence meet over value and selection inputs, capped by transform class |
+| NL-3 | Attestation appends authority evidence for assessment |
+| NL-4 | Calibration is computed at the requested anchor from the claim's own registered outcomes |
 | NL-5 | Knowledge states never upgrade under conjunction; `redacted` and `not_observable` persist |
 | NL-6 | `Refused` is absorbing unless a declared fallback exists (for example Manski bounds) |
@@ -163,5 +163,5 @@
 | NL-8 | Calibration scores come from the forecast record, never from hand entry |
 | NL-9 | Family changes only through a registered renderer; Counterfactual inputs are absorbing |
-| NL-10 | `WorldKind` is absorbing: any Sim, Replay or Shadow input makes the output non-Real |
+| NL-10 | Joins require identical world instance and authorized data scope; registered comparisons produce descriptive report scope |
 | NL-11 | A0/A1 never become "absent"; A2 decays to A1 under its `DecayLaw` and never upgrades |
 | NL-12 | Hindcast scores yield `HindcastOnly`, never `Calibrated` (C014/C064/C065; X1 A6) |
@@ -170,6 +170,6 @@
 
 - **INV-CLAIM-2.** A decision-facing claim carries exactly one `UuTerm`, and every ε cites a `RefClassId`.
-- **INV-CLAIM-3.** `color`, `state` and `calibration` are computed, never passed to a constructor; a `Category` is
-  never mapped to a probability or a number.
+- **INV-CLAIM-3.** Compute assessment at (claim, as-of, anchor, policy); gate every use against that view.
+  Store its digest with decisions. A Category never becomes a number.
 - **INV-CLAIM-4.** A `SealedWorld` support never names a real subject; a Real-support Counterfactual is never above
   `Elicited` (B6:453, G-CARB-1).
@@ -198,9 +198,8 @@
   <subject> --agent <id>` (extent, q, decay date); `fforest refclass list|show`. `fforest claim adopt` is for
   role-holding humans through `fforest-authd` (§28): an agent may propose, never adopt.
-- **GATE-CLAIM-01 (M0).** NL-1…NL-14 hold on ≥ 10⁵ random provenance DAGs, and passing colour, state or calibration
-  to a constructor fails to compile. Exact properties: pass = 100%.
-- **GATE-CLAIM-02 (M1).** Over every decision-facing claim the FS-1 micro-gym emits: 100% carry one UU term; 0 ε
-  lack a RefClass; 0 Real-support Counterfactuals sit above `Elicited`; 100% of ≥ 200 planted A0/A1 cells render
-  `not_observable`.
+- **GATE-CLAIM-01 (M0).** Check NL-1…NL-14 on ≥ 10⁵ DAGs and reject caller-set assessments. Across resolution,
+  adoption and expiry, preserve ClaimId and historical assessment; reject mixed tenant and world instances.
+- **GATE-CLAIM-02 (M1).** All FS-1 decision claims carry UU; every ε names its RefClass; no Real-support
+  Counterfactual exceeds Elicited; ≥ 200 planted A0/A1 cells all render `not_observable`.
 - **KILL-CLAIM-1.** If ≥ 3 GATE-AGENT-01 (§29) claim-reading tasks fail, the default rendering becomes the
   three-field card plus `claim why`; full claims stay one flag away.
@@ -2237,12 +2236,7 @@
 ### 28.12 Quarantine of uploads
 
-Every inbound file, whatever its source, passes `fforest-ingest::quarantine`: `ImportQuarantineRegion` → a bounded
-pure-Rust parser → a dialect row (unit, basis, support, CRS, time zone) or `UNREGISTERED` → CAS-cited evidence →
-the three axes (§28.11) → an import report in which nothing is silently dropped (B7 T9). `AgentUpload` is an
-origin, not an evidence class (fixes E072). Agent output is an `Assertion` with `origin = Agent{program, model,
-version, session}` and leaves quarantine only by human adoption (which changes authority, not class) or by
-deterministic reconciliation against an independent source (which yields `Derived` claims). Two copies of one
-source prove consistency only; a mixed load stays uncertain; release checks hold even if a controller follows
-untrusted text (INV-AUTH-8).
+Every inbound file passes the bounded quarantine parser, a registered dialect or `UNREGISTERED`, CAS evidence
+and the three axes (§28.11); the report accounts for every row (B7 T9). Agent output remains `Assertion`.
+Adoption and independent reconstruction follow §7; a copied source can establish consistency only.
 
 ### 28.13 Invariants (crosswalk B7 INV-B7-n)
@@ -2258,5 +2252,5 @@
 - INV-AUTH-8. Imported text is `Untrusted<Text>`, confined to `x-fforest-untrusted`, never in a command position
   (B7-8).
-- INV-AUTH-9. Agent output is an `Assertion` until adopted or reconciled (B7-9).
+- INV-AUTH-9. Adoption appends authority; only independent reconstruction yields a separate claim (§7).
 - INV-AUTH-10. Authors are first-class; scores are never pooled across authors (B7-10).
 - INV-AUTH-11. Shadow and Real batches publish their ledger head to an external witness before resolution (B7-11).
````

## 10. Require a partition proof before spatial aggregation or rebasing

Coverage area is an exact measure of geometry at the compiled resolution. It supplies neither a union certificate for overlapping totals nor an allocation rule for inventory. Example with a two-hectare stand and 100 tons, all in one hectare: scaling the whole 100 tons by a 1/2 area fraction gives 50 tons for either hectare, while the actual halves are 100 and 0. Integer conservation is still satisfied. Another case is two 60-ha total coverages with 20 ha of common area. The union is 60 + 60 − 20 = 100 ha; simple addition double-counts 20 ha. Compose weights on canonical disjoint Landbase atoms, preserve unknown-area masks and require declared change-of-support transforms when exact partitions are unavailable. An amendment that changes a boundary or a covariate should trigger re-estimation unless the map proves unchanged support and measurand, with old anchors still valid. Keep outside-oracle geometry at Transferred and denote exact arithmetic separately.

**Net plan size** -25 words, -2 lines, -78 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -468,19 +468,17 @@
 | From → to | Lawful when | Result class |
 |---|---|---|
-| Units → their union | Extensive: coverage-weighted sum; Intensive: declared weights | ≤ inputs |
-| Stand → cells | A registered `DisaggregationRule` reproduces the aggregate within its band | ≤ min(input, rule) |
-| Plots → stand | A design- or model-based estimator with its variance | `Derived`; model-based ≤ model (NL-13) |
+| Units → their union | Disjoint atoms and matching time/basis; sum extensive totals or intensive set weights once | ≤ inputs |
+| Stand → cells | Registered allocation with uncertainty and conservation; otherwise refuse partial intersection | ≤ min(input, rule) |
+| Plots → stand | A registered estimator with its variance | ≤ estimator and inputs |
 | A `FuzzedPoint` below its coarse support | Never | 120 |
 | An FIA plot matched to imagery, lidar, a pixel or a parcel | Never | P5B 252 (exit 7), never also 120 |
 | FIA tree rows summed across evaluations, or queried without an EVALID | Never | P5B 257, never also 102 |
 | Per-stand quantiles → ownership quantile | Never; joint draws on r only | §21 (FFOREST-REF-123) |
-| Landbase A → Landbase B | Through a `LandbaseAmendment` map | Same class |
-
-**Coverage algebra as claims see it.** Per cell, each partitioning layer's coverage areas sum to the cell area minus
-declared no-data, in integer cm², with largest-remainder rounding at compile time (P3A INV-LB-1, owned by §13).
-Unions and intersections are computed when the Landbase compiles, never at claim time, so a roll-up is an integer
-sum of class Exact. GIS area and legal area are separate claims, never merged or silently reconciled (P3A
-INV-LB-2). While the Landbase comes from the external oracle lane, every geometry-derived claim is `Transferred`
-(ADJ X4 ruling 7).
+| Landbase A → Landbase B | Prove unchanged measurand/support or re-estimate via an amendment | Capped by inputs and map |
+
+**Coverage algebra.** §13 compiles integer cm² and canonical coverage atoms. Roll-ups prove non-overlap, completeness
+or explicit gaps and compatible time. Extensive observations cannot be split by area without an allocation rule;
+an overlap uses common atoms or refuses 102. Largest-remainder rounding reconciles areas only. GIS area, legal area
+and exact arithmetic are separate; external-oracle geometry stays `Transferred` (ADJ X4).
 
 ### 9.5 Invariants, guards and refusals (exit 3 unless stated)
@@ -519,6 +517,6 @@
 - **Verbs.** `fforest support show <claim>` (support, Landbase id, additivity, cluster); `fforest support check <a>
   <b> --op sum|mean|join [--to <support>]`, a dry run returning the refusal and the lawful path in `next_actions`.
-- **GATE-SUP-01 (M1).** On the compiled wedge Landbase, 100% of ≥ 50 planted cross-support operations refuse with the
-  right code, every roll-up equals the integer coverage sum, and 100% of sub-radius fuzzed-plot joins refuse.
+- **GATE-SUP-01 (M1).** Verify the ≥ 50 cross-support refusals, overlap, partial coverage, missingness, a boundary
+  amendment and a two-cell uneven-stock case. Check conservation and equality across equivalent roll-up orders.
 - **OPEN-SUP-1** Disaggregation rules for intensive attributes (site index, stand age) to cells. Owner: §14. M1.
   Fail-closed default: refuse; cells carry the stand claim by reference only.
````

## 11. Put portability on canonical outputs and qualify every replay dependency

§12 includes the target triple and toolchain in the certificate yet requires equal certificate digests across x86_64-linux and aarch64-darwin. A cryptographic hash over both certificate bodies cannot intentionally be the same when their target strings differ. Compare canonical output and trace digests across builds that implement the same pinned semantics. Each full certificate attests precisely which build and target produced those bytes. Portable floating-point reductions and transcendentals need a shared execution profile including FMA behavior, finite-encoding policy, rounding mode and stable ties. Distinguish recalculation from checking stored bytes for a per-ISA or external result. Also keep cancellation outside a successful kernel's semantics: choose fixed logical work units, make a cancelled result explicitly partial, and verify that resume gives the same eligible output. This preserves deterministic horizontal batching in §27 without asking the host cancellation probe to be deterministic.

**Net plan size** -12 words, +0 lines, -32 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -1065,6 +1065,7 @@
 pub enum DocRef { Stored { cas: Digest32, locator: Url, licence: LicenceTier },
     ReferenceOnly { sha256: Sha256, locator: Url, licence: LicenceTier } }  // when terms forbid a copy
-pub struct Certificate { inputs: Vec<Digest32>, code_rev: GitRev, toolchain: ToolchainId, target: TargetTriple,
-    seed_plan: SeedPlanId, class: DeterminismClass, kernels: Vec<KernelRef>, output: Digest32 } // FMT-CERT-1
+pub struct Certificate { inputs: Vec<Digest32>, semantics: SemanticsDigest, build: BuildDigest,
+    toolchain: ToolchainId, target: TargetTriple, seed_plan: SeedPlanId, class: DeterminismClass,
+    kernels: Vec<KernelRef>, output: Digest32, trace: Digest32 } // FMT-CERT-1
 pub struct WitnessReceipt { head: Anchor, witness: WitnessKind, token: Vec<u8>, at: ForestTime } // FMT-WITNESS-1
 pub struct Snapshot { source: SourceId, vintage: VintageRef, sha256: Sha256, fetched: ForestTime,
@@ -1095,9 +1096,8 @@
   INV-GROW-1; R1 R-14). Its receipt records the class and target triple.
 
-- **Numerics** (mining §29): BitwisePortable modules call transcendentals only through `det` (the lift includes
-  `det/extended.rs`); reductions use fixed chunks in fixed order by replicate id (P5A INV-CX-3); no `HashMap`
-  iteration feeds an output; ties break by key. A stochastic output that cannot be BitwisePortable is stored, not
-  regenerated ("One ulp is harmless to a decision and fatal to a digest", mining GB-37). Sobol stops at 10
-  dimensions; larger designs use Philox Monte Carlo or a direction table added by bead.
+- **Numerics.** Pin the portable arithmetic profile (det math, FMA, rounding, finite encoding) and reduction
+  and tie order (INV-CX-3). Certificate class is capped by transitive dependencies; stored results verify by digest.
+  Checkpoint by logical work units; cancelled outputs are uncertified. Sobol stops at 10 dimensions; larger
+  designs use Philox or an admitted direction table.
 - **Provenance DAG.** It is the union of the claims' bounded `ProvenanceNode`s (§7.4), walked lazily by content
   address in `CELL-CLAIM`, never stored inside a claim: inputs (claim ids, or a CAS input-set digest past the
@@ -1124,5 +1124,5 @@
   (INV-P1; GATE-SEAL-01 attacks it, §27).
 - **INV-LEDGER-5.** Sim, Replay and Shadow segments are never merged into a Real ledger (INV-P3).
-- **INV-DET-1.** Same inputs, same build and same class give the same output digest (INV-P5).
+- **INV-DET-1.** Pinned semantics and inputs replay to identical canonical output within the certified class.
 - **INV-DET-2.** No certificate records ThreadVariant; confirmation certificates are at least DeterministicPerIsa.
 
@@ -1147,7 +1147,7 @@
 - **GATE-ANCHOR-01 (M0).** 100% of non-Sim registration batches carry a witness receipt earlier than the batch's
   earliest expected availability; one late receipt fails the gate.
-- **GATE-DET-01 (M1).** Every BitwisePortable known-answer world gives identical certificate digests on x86_64-linux
-  and aarch64-darwin; `xtask check-det` finds 0 banned transcendentals in BitwisePortable modules; 0 certificates
-  record ThreadVariant.
+- **GATE-DET-01 (M1).** Both targets reproduce canonical output and trace digests for portable known answers,
+  including cancel/resume and serial/parallel variants. Each target retains its own certificate and build. Audit
+  dependencies, forbidden math and the absence of ThreadVariant certificates.
 - **KILL-LEDGER-1.** Segment files failing GATE-LEDGER-01 by M1 → one append-only journal file per cell with a CRC
   per record and full-scan recovery. No database becomes authority.
````

## 12. Run a fixed independent-world calibration gate that counts every challenge

The beta-binomial checks describe a particular joint model. An ICC or a bootstrap upper bound on estimated ICC alone cannot establish those tail probabilities for serial recalibration, and conditioning on which worlds alarm discards exactly the coverage failures of an insensitive detector. Freeze the three challenge strata and use paired worlds for the foil, all with a known alarm onset to test restoration. Count the twelve scheduled forecasts in every world; a missing forecast fails the restoration gate or follows a registered adverse rule, rather than disappearing. Null alarm evaluation uses the real monitor with a frozen horizon. Avoid resizing after a confirmation look. This raises synthetic evaluation cost and replaces a lengthy pilot procedure with an auditable bounded-world calculation. If the full campaign does not fit, the gate remains Pending.

**Re-derivation.** Each complete world's 12-indicator average lies in [0,1]. With independent worlds, a true mean of 0.80 falls outside [0.75,0.85] with probability ≤ 2 exp(−2R × 0.05²). Enforcing ≤ 0.05 gives R ≥ ceil(ln(40)/0.005) = 738 per challenge. For a 0.70 world mean, passing the lower edge has probability ≤ exp(−0.005R) = 0.024972 at R = 738. For three challenges this is 3 × 738 = 2,214 paired challenge worlds. The first bound is per challenge. If all three are good, the union bound guarantees at least 1 − 3 × 0.05 = 0.85 probability all three stack bands pass, before foil and missingness requirements. For the null gate, at N = 2,000, summing Σⱼ₌₀ᵏ C(2000,j) × 0.05ʲ × 0.95^(2000−j) yields 0.042315 at k = 83 and 0.053037 at k = 84. Thus 83 is the cutoff for that N. A larger registered N requires its own inversion. The earlier 246-world illustration at ρ = 1 really does give about 0.954/0.042 under its stated model: sum the binomial masses for k from ceil(0.75 × 246) = 185 through floor(0.85 × 246) = 209 at p = 0.8 and 0.7, respectively. What changes is its use as a general guarantee.

**Net plan size** -997 words, -68 lines, -5,613 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -775,76 +775,16 @@
     e-process over their cluster ids. Each segment is still reported alone, and authors are never pooled
     (INV-FCST-5).
-- **GATE-CAL-01 (M1; amended to count worlds, not rows).** On misspecified synthetic wood-basket worlds (unmodelled
-  mortality, a haul-cost shock, a mill closure) the layered stack restores 80% coverage to [0.75, 0.85] within 12
-  post-alarm resolutions, pooled over R worlds sized by the rule below (R ≥ 50), while a single global posterior on
-  the same worlds falls below 0.70. One world's 12 coverage indicators are not independent, because the
-  recalibrator converges across them (X4 §3.8). Pooling them as 600 independent rows broke this part's own rule that
-  denominators count clusters (INV-FCST-3). With within-world correlation ρ the design effect is 1 + 11ρ. Pass
-  probabilities (DERIVATION, this part):
-  - The exact figures come from a beta-binomial convolution over R independent 12-resolution worlds with ICC ρ.
-  - The normal approximation with design effect 1 + 11ρ is the one used by X4 §3.8 and P4 §27.20.
-
-| Within-world ρ | R = 50 | R = 150 | R = 250 |
-|---|---|---|---|
-| 0 (B5's implicit assumption) | 0.998 / 0.004 | 1.000 / 0.000 | 1.000 / 0.000 |
-| 0.1 | 0.969 / 0.033 | 1.000 / 0.001 | 1.000 / 0.000 |
-| 0.2 | 0.919 / 0.068 | 0.997 / 0.004 | 1.000 / 0.000 |
-| 0.5 | 0.778 / 0.151 (normal: 0.770 / 0.146) | 0.964 / 0.033 (normal: 0.962 / 0.035) | 0.993 / 0.009 |
-| 1 (each world counts once) | 0.624 / 0.216 | 0.875 / 0.089 | 0.952 / 0.040 |
-| Measured ρ̂ and its bound ρ_U | stated in the gate record before the run (rule below) | | |
-
-Each cell is P(pass | true coverage 0.80) / P(pass | 0.70).
-- The normal approximation reproduces P4 §27.20 and X4 §3.8 exactly: 0.770 / 0.146 at R = 50 and 0.962 / 0.035 at
-  R = 150 for ρ = 0.5, and 0.965 / 0.033 and 0.913 / 0.068 at ρ = 0.1 and 0.2.
-- The exact model differs from it by at most 0.008.
-- B5's 0.998 / 0.004 holds only at ρ = 0. `planning/brenner/deliverables/scripts/b5_gate_arithmetic.py` §1
-  reproduces that cell, and the fact that one 12-resolution run would pass a calibrated stack only 52% of the time
-  even at ρ = 0 (B5 GATE-FF-CAL-RESTORE).
-
-- **Choosing R for GATE-CAL-01 (DESIGN).**
-  1. **Pilot.** Run R_p ≥ 30 discovery worlds, never reused in the gate.
-  2. **Estimate the design effect.** Take it from the spread of world-level post-alarm coverage:
-     d̂ = 12·s²_w / (p̄(1 − p̄)), with s²_w the unbiased variance (denominator R_p − 1) of the R_p world means,
-     and ρ̂ = (d̂ − 1)/11 clipped to [0, 1]. Because it works through the variance of the world mean, this
-     estimator holds for autocorrelated as well as exchangeable indicators. A degenerate pilot, p̄ ∈ {0, 1}, makes
-     d̂ = 0/0; it fails closed to ρ_U = 1 and R = 246 (R1 R2-22).
-  3. **Upper bound.** Let ρ_U be the one-sided 95% upper bound on ρ̂ from a bootstrap that resamples whole worlds.
-     A bootstrap replicate with p̄* ∈ {0, 1} counts as ρ̂* = 1, so a near-degenerate pilot also fails closed.
-  4. **Set R = max(50, ⌈20.5 (1 + 11 ρ_U)⌉).**
-     - The constant is 20.5 = (1.96/0.05)² × 0.16/12: it gives P(pass | 0.80) ≥ 0.95 under the normal
-       approximation.
-     - The 0.70 condition, P(pass | 0.70) ≤ 0.05, needs only 18.9 per unit of design effect, so the 0.80 condition
-       binds.
-     - The floor of 50 binds for ρ_U ≤ 0.13.
-     - Checked against the exact model at ρ = 0, 0.1, 0.2, 0.3, 0.5, 0.75 and 1, the rule always meets both
-       conditions and is never below the exact minimum. For example, ρ_U = 0.5 gives R = 134 (exact 0.951 / 0.042,
-       exact minimum 132), and ρ_U = 1 gives R = 246 (0.954 / 0.042).
-  5. **No pilot.** Use ρ_U = 1. R = 246 suffices for every ρ, the conservative upper bound.
-  6. **What the record states.** The gate record gives the pass probabilities at ρ = 0, at ρ_U and at the ρ̂
-     re-estimated from the gate's own worlds.
-  7. **If ρ̂ comes in high.** If the gate's ρ̂ exceeds ρ_U and P(pass | 0.70) at that ρ̂ is above 0.05, the verdict
-     is Pending. The gate is re-run on fresh worlds with R re-sized. A pass is never kept on an understated ρ.
-
-- **The gym gates are aliases of the §10 gates: one run, one record each** (INTEGRATION_NOTES item 19; P4 §27.20
-  registers GATE-GYM-RESTORE-01 as an alias of GATE-CAL-01 and GATE-GYM-NULL-01 as an alias of GATE-CAL-02).
-  - **Same test.** Both descend from B5 GATE-FF-CAL-RESTORE, apply the §10 recalibrator to the same three
-    misspecification families in sealed gym worlds and use the same band. P4 §27.12 says its gate tests "the §10
-    recalibrator".
-  - **§10 owns the claim and its arithmetic.** The claim is a known-answer claim (§35.1): the layered stack
-    restores coverage against sealed truth and beats a single global posterior. The arithmetic includes the R rule
-    above.
-  - **§27 owns the instrument.** That means the world families and their parameters (such as P4's +25% haul
-    shock), the sealer campaign and the pilot worlds.
-  - **One record.** One campaign writes one gate record, under GATE-CAL-01, and it includes the single-posterior
-    foil.
-  - **Limits.** A pass licenses no real-world calibration wording; only §10.7 does.
-  - **The null pair is one test too.** §27's sealer runs the ≥ 2,000 independent null worlds and hands the campaign
-    to §10's record under GATE-CAL-02; §10 owns the false-alarm claim and its arithmetic. This supersedes
-    INTEGRATION_NOTES 17d, which had kept two gates on one shared harness.
-- **GATE-CAL-02 (M1; GATE-GYM-NULL-01 is its alias).** In correctly specified control worlds the one-sided 95%
-  Clopper–Pearson upper bound on the false-alarm rate is ≤ 0.05 over N ≥ 2,000 null runs (≤ 83 alarms; the bound
-  is 0.0496 at 83 and 0.0501 at 84), sharpness loss < 10%. Each run is one independent world, so the runs are the
-  clusters and the binomial is exact. P(pass | 3.0%) = 0.998, P(pass | 3.5%) = 0.947 and P(pass | 5%) = 0.042; at
-  N = 1,000 a true 3.8% rate passes only 54% of the time (B5 GATE-FF-CAL-NULL; re-derived for R1).
+- **GATE-CAL-01 (M1; alias GATE-GYM-RESTORE-01).** For each of §27's three frozen challenges, run 738 independent
+  sealed world pairs through the layered stack and single-posterior foil with the same harness alarm onset.
+  Freeze the next 12 forecast slots. Missing required forecasts make the gate Pending; world means include every
+  slot. Require stack coverage in [0.75, 0.85], foil coverage below 0.70 and record the paired gap. Log natural
+  alarm latency separately using the same challenge design.
+  Sizing uses bounded world means. At true coverage 0.80, P(outside) ≤ 2 exp(−2R·0.05²) ≤ 0.05. At 0.70,
+  P(pass) ≤ exp(−2R·0.05²) ≤ 0.025. These are per-challenge stack bounds. No post-look resizing; if unaffordable,
+  record Pending. §27 owns the instrument; §10 owns the one synthetic gate record.
+- **GATE-CAL-02 (M1; alias GATE-GYM-NULL-01).** Fix N ≥ 2,000 independent null worlds and a monitor horizon
+  before the run. Count worlds with any false alarm. Require the one-sided 95% exact upper bound ≤ 0.05 and
+  sharpness loss < 10%. At N = 2,000 the alarm cutoff is 83; compute it from N in other registered runs.
+  §27 runs the instrument; §10 owns the one gate record.
 - **GATE-LIVE-01 content (M2–M4; ID registered in Part I).** Per lane: n resolved, ρ̂, n_eff, n_req and MDE,
   published with the producing command; an audit finds 0 claims beyond their lane's power.
@@ -1875,14 +1815,6 @@
   agrees with FVS-SN subprocess runs within OPEN-GYM-11 tolerances (TARGET: optimal rotation within 2 yr, stand NPV
   within 3%; IW-01 F2); outside it refuses.
-- **GATE-GYM-RESTORE-01 (M1): alias of GATE-CAL-01** (§10; B5 GATE-FF-CAL-RESTORE, world-clustered). One campaign
-  writes one record. §10 owns the claim and its arithmetic, including the R rule: a ≥ 30-world pilot, then
-  R = max(50, ⌈20.5(1 + 11ρ_U)⌉), or 246 worlds without a pilot. §27 owns the instrument: the misspecified world
-  families (unmodelled mortality, a +25% haul shock, mill closure), the pilot worlds and the sealer campaign. The
-  record includes the single-posterior foil. R is sized from the measured ρ because at ρ = 0.5 and R = 50 the
-  normal approximation gives P(pass | 0.80) = 0.770 and P(pass | 0.70) = 0.146 (X4 §3.8); B5's 0.998 / 0.004 holds
-  only at ρ = 0.
-- **GATE-GYM-NULL-01 (M1): alias of GATE-CAL-02** (§10; B5 GATE-FF-CAL-NULL). The sealer runs ≥ 2,000 independent
-  correctly specified null worlds and hands the campaign to §10's record: k ≤ 83 false alarms (CP95 upper bound
-  ≤ 0.05); P(pass) is 0.9983 at 3.0%, 0.9467 at 3.5% and 0.0423 at 5% (`b5_gate_arithmetic.py` §2; X4 L5).
+- **GATE-GYM-RESTORE-01 / GATE-GYM-NULL-01 (M1).** Run §10's GATE-CAL-01/02 instruments and write each record
+  once in §10. Freeze the unmodelled mortality, +25% haul shock and mill closure challenges, and null horizon.
 - **GATE-GYM-COST-01 (M2, TARGET).** The reference FS-1 request (i = 1, joint power n = 391, C = 4, A = 6,
   H_max = 43) costs ≤ 22.4 core-h end to end, twice its 11.21 core-h of physics (§27.14). Every request's measured
````

## 13. Score auction status and realized sale value as distinct observations

An award exactly at the reserve and an unsold lot both map to y* = u. The transformed CRPS is proper for y*, but the probability mass at u is P(no sale) + P(sale at u), and the projection cannot recover either term. It also assumes a particular decision rule between bids and awards, despite the WA DNR reserve being [U]. Forecast the observed status and a sale price distribution conditional on the explicitly defined award-with-published-price outcome. Score status always and price only in that outcome. The expected combined loss separates into a proper categorical score plus the probability of an award with a published price times a proper conditional score, so status probabilities and the conditional price are both elicited when identifiable. Include withdrawal as a defined status only if it is in the estimand; a missing publication remains missing. For binary lanes, use Brier in bounded races and keep exact log score as a diagnostic. A floor applied to realized probability can destroy propriety.

**Re-derivation.** In an illustrative binary event with true p = 0.005 and a floor of 0.01 on the scored probability, truthful expected loss is −0.005 ln(0.01) −0.995 ln(0.995) = 0.028013 nats. Reporting zero gives −0.005 ln(0.01) −0.995 ln(1) = 0.023026 nats, which is lower. If instead the plan restricts forecasts to [0.01,0.99], the score is proper only on that restricted class. For an auction example, P(no sale) = 0.3 and P(sale at reserve) = 0.2 produce a 0.5 atom at u. A rival assigning 0.5 and 0 produces the same censored distribution when its above-reserve mass agrees. The new categorical term distinguishes them. [Gneiting and Raftery, proper scoring rules](https://sites.stat.washington.edu/raftery/Research/PDF/Gneiting2007jasa.pdf)

**Net plan size** -120 words, -4 lines, -472 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -667,7 +667,7 @@
 }
 pub struct Resolution { question: QuestionId, snapshot: SnapshotId /* FMT-SNAP-1 */, outcome: ClaimId,
-                        kind: ResolutionKind }  // First | Restated(n) | Censored (no sale at u) | Void
-pub enum ScoringRule { Crps { span: LossSpan }, Interval { level: Ratio }, LogFloored { p_min: Ratio }, Brier,
-                       CensoredAuction { span: LossSpan } }   // CRPS of F censored at the upset u (R1 R2-17)
+                        kind: ResolutionKind } // First | Restated(n) | AuctionStatus | Void
+pub enum ScoringRule { Crps { span: LossSpan }, Interval { level: Ratio }, Brier, LogDiagnostic,
+                       AuctionOutcome { terms: AuctionScoreSpec } }
 pub enum Monitor { Coverage(BernoulliMixtureCs), Race(PairwiseRace), Cusum { s: f64, h: f64 },
     SequentialPit { order: ResolutionOrder, loc: BettingEProcess, disp: BettingEProcess },   // HYPOTHESIS
@@ -675,16 +675,12 @@
 ```
 
-- **Scores.** CRPS (range-normalized for races) for bids, stumpage and growth, with PIT histograms and 50/80/95%
-  coverage; interval score for quantile bands; Brier and a log score floored at a recorded p_min for events.
-  Cohorts are frozen at registration; overdue and missing outcomes are shown with best and worst bounds.
-- **Auction lots are scored as one censored outcome, never conditional on sale** (C062; R1 R2-17).
-  - u is the published reserve: the BCTS upset rate, or WA DNR's published appraisal taken as its reserve [U]
-    (C062). It is read from the hashed sale-notice snapshot, never from the forecaster.
-  - The outcome is y* = max(bid, u), so an unsold lot resolves at u. The score is the CRPS of the forecast censored
-    at u: ∫ from u to ∞ of (F(z) − 1{y* ≤ z})² dz, with F's mass below u collapsed to a point mass P(no sale) at u.
-  - It is strictly proper for the censored outcome and needs no weight between a Brier term and a CRPS term. It
-    cannot see F below u, and no data can. Brier on 1{no sale} is reported beside it as a diagnostic.
-  - A lot withdrawn before bidding resolves `Void`. It stays in the cohort table and is never scored, and its rate
-    is shown per lane, because a withdrawal is not a bid below u.
+- **Scores.** Use CRPS, interval score and Brier on registered observable targets. Exact log loss is diagnostic;
+  bounding a race uses a declared scored target and loss span, with no outcome-dependent clipping (231).
+- **Auction outcome** (C062). Freeze the status ontology, notice vintage, observation rules and positive score
+  weights. Score categorical Brier over observed statuses (including award with price, award without price, no award and applicable withdrawal).
+  Add conditional price CRPS only when an award price is observed, on the registered unit and support. Retain
+  overdue and missing slots under the study policy. An award at the published upset remains an award, and the
+  appraisal is a predictor unless the resolver establishes it as a reserve. KATs separate award-at-upset, no award,
+  pre-bid withdrawal and unavailable result.
 - **Monitors** come from the lifted `fs-eproc` crate (1,303 non-blank lines, depends only on `fs-math`; X2 A-15):
   `BettingEProcess` (`src/lib.rs:60`), `PairwiseRace` with a declared `LossSpan` (`:171`, `:179`),
````

## 14. Carry money basis through kernel arithmetic and allocate rounded totals coherently

The Money struct holds the FA unit and mantissa, although §8 says basis is part of the type. Two same-currency values may still differ in inflation base, tax/entity basis, leverage or timing. A separate descriptive field cannot stop their accidental addition. Preserve an immutable basis reference on values and separate price observation, cash settlement and valuation dates. Validate the pinned FA unit version and scale at the bridge. Use checked exact intermediate arithmetic, or return a declared overflow/out-of-range result, then round at the registered posting site. Rounding before aggregation breaks the stated split/merge property. For example, two lines each worth 0.5 cent round separately under HalfEven to 0 + 0 = 0 cents, while their exact total rounds to HalfEven(1 cent) = 1 cent. For a single posting obligation, round its exact total once and use a deterministic, signed remainder-allocation rule for the two legs. If a tax authority mandates separate line rounding, that is a different measurand with a declared rule and a recorded residual.

**Net plan size** -94 words, -5 lines, -578 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -281,13 +281,12 @@
     form: CardForm,         // Constant | Table | Curve(size); edition-pinned
     dispersion: Option<DistSpec>, evidence: EvidenceClass, validity: ValidityBox, source: DocRef }
-pub struct Money { unit: FaUnitRef /* code + version; scale from FA */, mantissa: i128 }
+pub struct Money { unit: FaUnitRef, basis: MoneyBasisId, mantissa: i128 } // checked, canonical unit scale
 pub enum RoundingRule { HalfUp = 1, HalfDown = 2, HalfEven = 3, HalfAwayFromZero = 4, HalfTowardZero = 5,
     Ceiling = 6, Floor = 7, TowardZero = 8, AwayFromZero = 9 }   // ids = FA rounding law ids (R1 R2-21)
 pub struct Rounding { rule: RoundingRule, scale: u8, site: RoundingSiteId }   // logged once per value (121)
-pub struct MoneyBasis { level: PriceLevel,   // Nominal | Real { base, deflator }
-    tax: TaxBasis,                           // PreTax | AfterTax { entity, regime: RuleEditionId }
-    financing: Financing, price_date: ForestTime }   // Unlevered | Levered
-pub struct RateClaim { value: Ratio, basis: MoneyBasis, compounding: Compounding, // Annual | Continuous
-    day_count: DayCount, source: RateSource }  // Act365Fixed default; OwnerHurdle | Market | RefClass | Assumed
+pub struct MoneyBasis { level: PriceLevel, tax: TaxBasis, financing: Financing } // Real includes base/deflator
+pub struct DatedCash { amount: Money, settlement_at: ForestTime }
+pub struct RateClaim { value: Ratio, basis: MoneyBasisId, compounding: Compounding, day_count: DayCount,
+    valuation_at: ForestTime, source: RateSource }
 pub struct FxClaim { pair: (FaUnitRef, FaUnitRef), rate: ExactQty, date: ForestTime, source: DocRef }
 ```
@@ -304,14 +303,10 @@
 - **Imports and rounding.** Untyped numbers enter only through a dialect row (§33) declaring unit, basis, support,
   zone and, for board feet, the rule; otherwise the column is `UNREGISTERED`, viewable and never combinable (107).
-  Engine f64 values reaching the ledger, money or a Contract output become `ExactQty` through one logged `Rounding`
-  with a declared rule (121); no rule is a default. `RoundingRule` mirrors FA's law ids one to one
-  (`franken_accounting/registries/rounding_laws.toml:10–53`), so the bridge passes an id, never a reinterpretation.
-  Money posted to FA takes the rule of its FA conversion law (`HalfEven` in all 8 rows of `conversion_laws.toml`,
-  e.g. `:25`); a tax pack's rule edition declares its own (§25); an interval or bound rounds outward, `lo` by
-  `Floor` and `hi` by `Ceiling`, so the rounded enclosure still contains the exact one (§16 dual bounds).
-- **Money.** Currencies never add without an `FxClaim`. After-tax amounts are Contract outputs of the tax pack
-  (§25). Annual discounting over integer years replays exactly in rationals (X3:145); continuous exp(−ρt) uses
-  `det::exp` (BitwisePortable). FA receives money-only legs with memo quantities; volumes and tCO₂e stay in the
-  forestry subledger (E077, E081).
+  Use explicit FA law ids and register each posting or tax rounding site (121). Preserve input precision through
+  checked intermediates, round consolidated postings once and allocate residuals deterministically. A prescribed
+  line-rounding law is an explicit operation. Bounds round outward. FA receives money-only legs with memo quantities.
+- **Money.** Addition checks full basis and unit; rebasing needs a dated Fx, deflator or tax claim. A rate matches
+  the cash basis. Discount dated settlements to the valuation date with the registered day count, using checked
+  rationals for integer-year annual compounding and `det::exp` for the portable continuous path.
 
 ### 8.5 Types: time, stamps, calendars and vintages (DESIGN; `fforest-core::time`)
@@ -366,6 +361,6 @@
 - **INV-TIME-2.** `as_of_decision(t)` never returns a record with `available > t`, even when `valid ≤ t` (INV-P4).
 - **INV-TIME-3.** Records in different cells are ordered by anchors, never by wall clock (E030).
-- **INV-MONEY-1.** Currencies never add; a rate's basis equals its flows' basis; money reaching the ledger or FA is
-  an exact mantissa from one logged `Rounding` under a declared `RoundingRule`.
+- **INV-MONEY-1.** Checked arithmetic enforces unit, basis and rounding site. A posting's legs reconcile to its
+  declared exact or rounded total; the FA bridge validates the unit version and scale.
 
 | Guard | Fires when | Refusal; fix |
@@ -389,7 +384,7 @@
   --basis`; `fforest money rate show <rate>`; `fforest time show <claim>`; `fforest calendar show --site|--source`.
   The system suggests a card and never converts silently.
-- **GATE-UNIT-01 (M0).** (a) Each definitional constant round-trips within one unit of its declared scale; (b) ≥ 50
-  planted cross-basis, cross-rule and cross-currency operations refuse 100% with the right code; (c) each log-rule
-  renderer matches its pinned table on every entry; (d) split/merge metamorphic tests pass. Pass = 100%.
+- **GATE-UNIT-01 (M0).** Check definitional constants, pinned rule tables, ≥ 50 mismatch cases and split/merge
+  on unrounded quantities. Test half-cent splits, negative allocations, currency and price-base mismatches, and
+  overflow at the FA scale.
 - **GATE-TIME-01 (M0).** Calendar algorithms match a pinned oracle table over 1900–2200 (mining PO-TIME-1), the
   §8.5 bound and worst-denominator KATs pass, and `as_of_decision` leaks 0 records under synthetic lags spanning
````

## 15. Keep authorization and redaction identical across the CLI, MCP and cached briefs

The MCP adapter is described as using the server's configured authority. That can grant a connector client a different world, tenant or access level from the same caller at the CLI. Hiding flags and admin tools does not make resource authorization equivalent. Bind a verified principal and world at the front door, use a minimally scoped server process, and expose only operations that can be authorized under that binding. Check cache/delta access under the current scope as well as the original visibility anchor. A digest learned while access was valid must not disclose additions, deletions or existence after clearance expires. Typed command vectors eliminate the ambiguity between a machine-invocable command and display text. A fixture that only parses strings cannot establish that the generated recovery sequence is lawful or succeeds under the actual principal. Treat this as a parity and envelope gate using existing fixtures, with a low-risk read-only fallback.

**Net plan size** -216 words, -13 lines, -1,590 bytes.

````diff
diff --git a/planning/reviews/R2_inputs/R2_PartII_PartIV.md b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
--- a/planning/reviews/R2_inputs/R2_PartII_PartIV.md
+++ b/planning/reviews/R2_inputs/R2_PartII_PartIV.md
@@ -920,6 +920,6 @@
 pub struct Refusal { pub code: RefusalCode,   // FFOREST-REF-nnn; exit comes from the registry row
     pub what: String, pub where_: Locator, pub why: RegistryRef,
-    pub fix_cmd: Option<CommandTemplate>,     // registries/verbs.toml template, or None; never prose (R1 R-06)
-    pub fix_hint: String,                     // prose for the cheapest lawful path; never executed
+    pub fix_cmd: Option<CommandTemplate>, // registry verb + typed argv, or None
+    pub fix_hint: String,                // display only
     pub alternatives: Vec<CommandTemplate>, pub docs: DocAnchor }
 pub struct NoClaimFlags;                      // zero-sized; serializes six constant `false` fields; no setter
@@ -958,11 +958,10 @@
           "consultation_adequacy_claim":false,"inventory_disclosure_claim":false},
  "refusal":null,"warnings":[],"receipts":[],
- "next_actions":[{"command":"fforest claim why C-…","why":"weakest input is a Transferred card","requires":"none"}]}
+ "next_actions":[{"verb":"claim why","argv":["C-…"],"why":"See evidence inputs","requires":"none"}]}
 ```
 
-Every number in `data` is a serialized Claim or a reference to one (E019); a state other than `known` or
-`estimated` replaces the number. Imported text appears only in `x-fforest-untrusted` fields, never in
-`next_actions`, verb arguments or paths (P4 INV-AUTH-8). A human signature is recorded in `receipts`, apart from the
-flags. On a refusal, `refusal` carries `fix_cmd` and `fix_hint` as in P4 §29.6's example.
+Every quantitative data value is a claim or claim reference (E019). A nonnumeric state replaces its value.
+Imported text stays under `x-fforest-untrusted`. Machine remedies use a verb ID and validated typed argv; rendered
+shell text is display only. Human signatures appear in receipts.
 
 ### 11.5 Guard register, invariants, verbs, OPEN and what it does not claim
@@ -2445,6 +2444,5 @@
 - **ADR-SURF-04. `next_actions` come only from registry templates** with redacted typed values, never caller or
   imported text. *Why:* agents execute suggestions, so command positions are injection targets.
-- **ADR-SURF-05. Briefs are deterministic** (IW-11): the same (subject, budget, as-of, build) gives the same bytes.
-  *Why:* equal budgets must mean equal views, or paired comparisons are unfair.
+- **ADR-SURF-05. Briefs are deterministic** (IW-11) in subject, budget, as-of anchor, build and authorized view.
 - **ADR-SURF-06. One ergonomics gate, security split from usability** (ADJ X4-10; X5 F); the CLI arm runs first,
   the MCP arm after installation. *Why:* 18/20 cannot separate 0.85 (P = 0.405) from 0.95 (P = 0.925) (B7 T4),
@@ -2493,18 +2491,16 @@
  "mandate":{"id":"M-…","remaining_budget":{"claim":"…"},"pending_exposure":{"claim":"…"},"expires":"…"},
  "anchor":{"as_of":"…","build":"…","ledger_head":"…"},"data":{},"certificate":null,
- "epistemic":{"weakest_class":"ModelledUncalibrated","weakest_color":"Estimated","states":["estimated"],
-              "uu":["FlipMargin"],"calibration":["Uncalibrated"],"families":["World"],"absence":[],
-              "provenance":{"synthetic":true,"mvc_tier":"Mvc0Wedge","license_ceiling":"T1",
-                            "confidentiality_join":"…","notice_digest":null,"coverage_gaps":[]}},
+ "epistemic":{"weakest_class":null,"weakest_color":null,"states":[],"uu":[],"calibration":[],
+              "families":[],"absence":[],"provenance":null},
  "flags":{"execution_authorized":false,"regulatory_compliance_claim":false,
           "certification_conformance_claim":false,"carbon_verification_claim":false,
           "consultation_adequacy_claim":false,"inventory_disclosure_claim":false},
- "effect_state":{"occurrence":"OCC-…","state":"unknown","attested_by":"fforest-effects"},
+ "effect_state":{"occurrence":"OCC-…","state":"prepared","attested_by":"fforest-effects"},
  "refusal":{"code":"FFOREST-REF-305","what":"…","where":{"effect":"EFF-…"},
             "why":"registries/action_classes.toml#timber_sale",
-            "fix_cmd":"fforest effect request-authority EFF-… --card",
-            "fix_hint":"the sale's tail exceeds the mandate ceiling; a human token or a ratified line releases it",
-            "alternatives":["fforest plan request-ratification PLAN-…"],"docs":"robot-docs#mandates"},
- "warnings":[],"next_actions":[{"command":"…","why":"…","requires":"human|mandate|none"}],
+            "fix_cmd":{"verb":"effect request-authority","argv":["EFF-…","--card"]},
+            "fix_hint":"request a class-appropriate approval",
+            "alternatives":[],"docs":"robot-docs#mandates"},
+ "warnings":[],"next_actions":[],
  "receipts":[],"x-fforest-untrusted":{}}
 ```
@@ -2524,10 +2520,8 @@
 ### 29.7 Refusals that teach, dry runs and idempotency
 
-Every refusal carries `what`, `where`, `why` (a registry anchor), `fix_cmd`, `fix_hint`, `alternatives` and
-`docs`, and together they name the cheapest path. `fix_cmd` is a command template from `registries/verbs.toml`,
-using only that verb's declared flags and typed placeholders such as `<digest>`, or null; `fix_hint` is prose and
-is never executed. A `fix_cmd` whose verb is above the active milestone is emitted as null, and its hint names the
-milestone. `effect prepare` always returns the plan; R2 `execute` needs `--confirm <effect_digest>`; if a
-cited claim was superseded, the result is `PlanInvalidated{changed}` with exit 6 and a fresh plan, never a silent
+Every refusal carries its registry reason, typed remedy, hint, alternatives and docs. A remedy is a registered
+verb with schema-checked argv for the current principal and milestone, or null with a display-only hint.
+`effect prepare` returns the plan; R2 execute requires its digest. A superseded input gives exit 6 and a
+fresh plan (`PlanInvalidated{changed}`), never a silent
 re-plan (FA `:757`). An exact retry under the same `OccurrenceId` returns the recorded receipt; a conflicting retry
 exits 6 (FFOREST-REF-314). Correction may suggest an `execute` or `admin` verb but never runs one (FA `:996`). False
@@ -2542,7 +2536,6 @@
   canonical-JSON bytes; tokens need a registered tokenizer id (OPEN-SURF-2).
 - **`fforest brief … --since <brief-digest>`** [M1] returns the delta from an earlier brief of the same subject:
-  changed Claims, new and cleared refusals, and moved constraints and obligations, in the same priority order and
-  byte budget. It is deterministic in the same inputs plus the base digest; an unknown base returns the full brief
-  with a warning.
+  ordered changes at the same byte budget. Bind the digest to subject, anchor, build and access-view identity.
+  Reauthorize both views before diffing. Missing and inaccessible bases return an identical scoped brief and warning.
 - **`fforest claim why <claim>`** [M1] walks the provenance DAG to sources and evidence classes.
 - **`fforest whatif <plan-diff|policy-diff>`** [M1] forks a discovery world on CRN (frankenlife pattern, E099) and
@@ -2554,14 +2547,9 @@
 ### 29.9 The MCP projection
 
-`fforest-mcp` (M2, own closure and pins) projects registry clusters, ≤ 7 tools per cluster and ≤ 40 by default
-(FA). Calls dispatch through the CLI front door with the server's configured authority; caller grants are never
-forwarded, and `--grant`, `--token`, `--yes` and `--sign-key`-style flags are hidden (X5 L07). It never exposes
-`qual:admin`, `authority …`, mint or campaign open/close, and it is never in the main closure. Imported text
-appears only in delimited data blocks; tool descriptions are registry text. Transport refusals use Part V's 5xx
-block; 3xx and 6xx codes pass through unchanged. An optional frankentui console is read-only for agents: approval
-happens only in `fforest-authd`'s user-presence flow, never by keystrokes a tmux-driving agent could send.
-fastmcp and the sibling crates carry the substrate rider, so hosted or external distribution of the sidecar
-follows the owner's OPEN-SUB-RIDER disposition (D-14, §30.7). FFOREST-REF-269 (§33.6) refuses only an omitted or
-altered rider or a target off `distribution_targets.toml`, and `doctor` reports the status.
+`fforest-mcp` (M2, own closure and pins) projects the allowed registry subset. A verified session binds principal,
+world and resource scope before invoking the same CLI authorization under a minimally privileged account. Omit
+verbs the adapter cannot authorize per caller. Never expose mint, authority administration or campaign open/close.
+Typed arguments use argv; imported bytes stay delimited. Transport refusals use 5xx, domain codes pass through.
+Approval stays in `fforest-authd`'s user-presence flow. Distribution follows OPEN-SUB-RIDER (D-14, §30.7; 269).
 
 ### 29.10 Invariants
@@ -2571,7 +2559,7 @@
 - INV-SURF-3. Flags are compile-time constants; effect states are authenticated; neither derives from the other.
 - INV-SURF-4. `next_actions` and tool descriptions hold only template text and typed, redacted values.
-- INV-SURF-5. No transport carries authority; MCP never forwards caller grants.
+- INV-SURF-5. All transports apply the same principal, world and resource authorization; sidecar identity grants no effects.
 - INV-SURF-6. Every prepare verb offers a dry run; every R2 execute needs a confirm digest.
-- INV-SURF-7. Briefs are deterministic in (subject, budget, as-of, build), and deltas also in their base digest.
+- INV-SURF-7. Briefs bind as-of anchor and authorized view; deltas also bind the authorized base digest.
 - INV-SURF-8. A verb above the active milestone is absent from the build, not hidden (FFOREST-REF-322).
 
@@ -2615,10 +2603,9 @@
   families pass by M3. Runs are internal; an MCP arm on an external host follows OPEN-SUB-RIDER (D-14).
 
-**GATE-PARITY-01 (M1 for CLI and robot-docs; M3 with MCP).** Generated surfaces equal the registry; the MCP list
-equals the non-excluded clusters. **GATE-ENV-01 (M1).** All six false flags, spelled as in §11, appear in every
-envelope schema, and every data-lane envelope carries the six provenance fields inside `epistemic`; exit 1 never
-appears under fuzzing; an Indeterminate claim exits 0 or 4; every refusal's `fix_cmd` parses against
-`registries/verbs.toml` (verb and declared flags) or is null. **KILL-SURF-ERGO**: if the full surface does not
-beat the bare arm (95% lower bound ≤ 0), strip the unearned features (briefs, hints), not the product.
+**GATE-PARITY-01 (M1 CLI; M3 MCP).** Compare data, refusals and effects for the same principal/world/anchor.
+Exercise different tenants, expired clearance, foreign delta digests and concurrent sessions. Fail closed to scoped
+reads if identity mapping is unavailable. **GATE-ENV-01 (M1).** Check flags, the provenance fold (empty on no
+claims), registry exits and typed remedy argv. Execute remedies as their intended principals; cover exit 9 and
+successful Indeterminate results. **KILL-SURF-ERGO:** retire features whose paired lift has lower bound ≤ 0.
 
 ### 29.13 OPEN
````
