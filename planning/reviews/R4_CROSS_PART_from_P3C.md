# R4 P3C cross-part handoffs

P3C applies its source changes here. The following replacement text is for owners to integrate in their own files.

## P2 — §7.4, §8.4 and §12.4

- Add in §7.4: `pub enum AbsenceClass { A0, A1, A2, A3, A4 }`. Follow it with “Negative survey evidence uses
  the registered detection threshold, default q_min = 0.5 for disturbances (§21.5), inside extent and season
  and before per-agent decay.” This gives the A0–A4 type one home and aligns OPEN-CLAIM-1 with OPEN-RISK-2.
- Add under shared types: “Use §21.6 for S0 TimeInterval, PackedDamage and HazardShift, §23.4 for RequirementId,
  §24.4 for PrincipalId and §25.4 for CivilDate. These DTOs live in core, so users do not import a domain crate.”
  Keep the existing definitions in their cited sections unless moving them with all cites in one reconciliation.
- Add in §12.4: `pub enum DeterminismClass { Exact, DeterministicFloat, SeededStochastic }`. “Exact describes
  a repeatable exact transform. Evidence and calibration follow the weakest input under §7.4.” Add
  `pub struct EvidenceRef { digest: Digest32 }` with “The digest addresses the retained evidence envelope.”
  “A HumanAct is the §12.4 ledger record with kind HumanAct, verified principal and signature, and a payload
  binding the scope, subject, effective interval and act.” Define the Rust form via the canonical ledger type
  so evidence and signature verification are shared across P3C and P4.

## P3B — §17.5 and §26.8

- Add in §17.5: “RoadCostCard.maint_per_km_yr is sustaining expenditure per kilometre-year in the card's basis.
  §25.3 QoE class 4 uses it with the §23 schedule.” The field already exists.
- Add to CompanyPeriod in §26.8: `cash_bridge: Option<Digest32>`. “The digest addresses the §25.4 CashBridge in the
  same period and basis (absent until M4). A missing or as-of-incompatible bridge rules version refuses 512 when
  a bridge is requested.” This avoids a crate dependency on the accounting implementation.

## P4 — §27.3–§27.4, §28.8 and §28.11–§28.13

- Replace the ADR-GYM-10 decision with “Confirmation-world freshness and held-out lineage follow P3C §21.3
  ADR-RISK-01.” Register line:
  `ADR-GYM-10 | Retired alias of P3C §21.3 ADR-RISK-01 | 27.3`
  The differing PX-12 seed-memorization rationale is now under ADR-RISK-01. Update active cites such as Joint
  scenario spec to ADR-RISK-01 and point the DisturbanceRegime payload to §21.6.
- Replace INV-AUTH-7 with “No code path writes to a machine, controller or vendor API that commands equipment.
  Field dispatch releases contractor documents as human-directed effects. Machine command requests refuse 420
  (§24.5).” This preserves the explicit equipment/API boundary from retired INV-FIELD-1.
- Add in §28.12: `pub struct Untrusted<T>(pub T);`. State the §28.11 `Label` type beside its existing label
  taxonomy, with confidentiality and ocap scope/rights. §23 and §24 use both at the shared boundary.
- Append to the §28.8 FA handoff: “A verified §25.4 absence proof can reopen the same key for a new dry run only
  after the prior owner has been fenced and its process proven stopped or never started. No automatic dispatch
  follows absence. A new plan digest needs its own §28 release. Pin evidence is required by OPEN-ACCT-4.”
  This reconciles the P4 attempt lifecycle with P3C recovery.

## P5A — §34.3–§34.4

- Case 3: “FA-REF-034 with a validated fresh_plan for the same intent maps to 507/Replan and needs a new §28
  release. After Sent, a null or missing fresh_plan maps to 506/Unknown. Check book, history and outbox.”
- Case 6: “Closed Original → FA-REF-010/7 without publication. Keyed Reversal uses §25.4's dedicated reverse plan.
  Adjusting remains OPEN-ACCT-6 until a separately reviewed native route has a positive certificate. b91345bc
  external detail is Original-only.” UA-FA-10 is the route if native Adjusting external detail is required.
- Case 12: “Automated absence, unsupported lookup or conflicting evidence leaves 506 and zero redispatch. A
  verified human may replan the same key under §25.4 only from fenced/exited-owner proof and same-head absence
  of the key and, for Original, batch identity. Exact-repeat conformance remains separate from read-only recovery.”
- UA-FA-9 question: “Supported same-book outcome lookup returning intent evidence, entry and retained plan
  certificate, with verifiable same-head absence for the wire key and, for Original, batch identity.”
  Fallback is 506 held with signed outbox/Workpaper and Real release held.

## P5B — §33.3 and §33.5

- At ADR-DATA-09 add: “Vendor exports change column meaning and units without notice. A pinned dialect keeps
  unknown columns out of calculations until a reviewed row binds their measurand.” Add to Rejected:
  “Per-vendor parsers outside the registry, which silently admit schema drift.” The prompt-injection Why stays
  under ADR-DATA-09. That ADR owns P3C's former quarantine rationale.
- Replace active ADR-GYM-10 cites with “P3C §21.3 ADR-RISK-01” after P4 retires the alias.

## Lead — §36, §37 and §40.5

- §36 and §37 already generate the arm and M3 checked-at cell from P3C's register row and the assembler mapping.
- §40.5 exit bullet: “GATE-CARB-01 passes or closes with recorded Fail and KILL-CARB-RENDER. Check GATE-CARB-02
  separately under its own disposition rules and require GATE-CARB-03.” This prevents the rendering kill from
  waiving the independent paired-branch gate in the concurrent milestone wording.
- M4 credit-renderer readmission needs its own bead if the M3 kill fires. The bead outcome is “OPEN-CARB-1 has
  admitted v5.1 rule rows, all §22.9 positive and negative oracle cases pass and render is reopened for that
  edition alone.” The integration report lists the bead text and edge changes.
