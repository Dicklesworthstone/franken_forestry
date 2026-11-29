# Review round 2 — lead rulings

These bind every R2 integrator, together with `R2_RULES.md`. The default for every change is **accept after
re-deriving its numbers**. An integrator may reject a change or modify it, giving the reason in their report. The
rulings below are the exceptions and clarifications.

## GPT review of Parts II and IV (`R2_cod_PartII_PartIV.md`)

| Change | Owner | Ruling |
|---|---|---|
| 01, 02, 04, 06, 07, 15 | P4 | Accept |
| 03, 05, 08, 09, 10, 11, 13, 14 | P2 | Accept |
| 12 | P2; the worlds are P4 §27 | **Accept the principle.** GATE-CAL-01's pass probabilities must not rest on a beta-binomial or ICC model of within-world dependence. Use independent worlds and the tightest valid distribution-free bound, then state the world count and its compute cost against M1 and GATE-GYM-COST-01. The aliases RESTORE-01 and NULL-01 stay |

## Gemini agent-ergonomics review (`R2_agy_agent_ergonomics.md`)

This review speaks for the owner's top goal, so its changes carry weight. Their net size, +5,958 B, is paid for by
the duplication clusters and by GPT's net-negative changes.

| Change | Owner | Ruling |
|---|---|---|
| ERGO-01 triage and next | P4 | Accept |
| ERGO-02 one `FMT-ENV-1`; epistemic and fallback fields; stdout/stderr split | P2 owns the envelope type (§11.4); P4 §29.6 cites it | Accept. §11.4 is the single definition, and §29.6 shows an example that must validate against it |
| ERGO-03 context budgeting | P4 owns the flags, P2 owns the claim views | Accept |
| ERGO-04 list and lifecycle verbs | P4; P3B for decision cards | Accept |
| ERGO-05 intent inference and non-TTY discipline | P4; P2 for the exit-2 usage refusal code | Accept |
| ERGO-06 fix_cmd hygiene and retryable/stale_refs | Each part for its own refusals; P2 for the `Refusal` fields | Accept. A fix_cmd must be runnable by the role that receives the refusal; otherwise give a `requires_input` hint that names the role |
| ERGO-07 capabilities, guide and help footers | P4 | Accept |
| ERGO-08 consolidate CLI roots into domain clusters | P4 owns the registry and the map | Accept. P4 (cc_3) publishes the map first as `reviews/R2_VERB_MAP.tsv` (old spelling, new spelling, owning section). Integrators do **not** rename verbs piecemeal. After all R2 integrations land, the lead applies the map across every part in one mechanical pass, and checks it with check_xrefs. Retired spellings become aliases that emit a deprecation hint; they never fail silently |
| ERGO-09 world and session binding precedence | P4 | Accept. There is never an implicit Real world |
| ERGO-10 MCP role profiles and resources | P4 | Accept within ADR-SURF-02: the sidecar stays out of process, and mint, admin and campaign actions stay excluded |
| ERGO-11 async job contract | P4 owns the contract; parts mark their long verbs | Accept |
| ERGO-12 exit 0 vs 4 | P2, with App. I following | Accept. Exit 9 is "outcome unknown" (spine §S10) |
| ERGO-13 NDJSON batch mode | P4 owns the contract; parts mark verbs | Accept |
| ERGO-14 DecisionCard fields | P3B | Accept |
| ERGO-15 doctor | P4 | Accept |
| ERGO-16 typed ID prefixes and `explain <typed-id>` | P2 owns the id grammar (`fforest-core::ids`); P4 owns `explain` | Accept |
| ERGO-17 GATE-AGENT-01 and GATE-ENV-01 hardening | P4 | Accept. State each new check's pass probability, or mark it deterministic |
| ERGO-18 Journeys A and B | Lead (P01) | Accept. The journeys must use only registered verbs after ERGO-08 |

## cc_2 review of Part V (`R2_cc2_PartV.md`)

| Change | Owner | Ruling |
|---|---|---|
| All (C1–C18) | P5A for §30–§32 and §34; P5B for §33 and App. E–F | Accept after re-deriving each one. C1 implements the lead's `AnalogMillUniverse` ruling (R2_RULES §3), and §18 and §19.3 consume it. C2 is binding R2_RULES §2. For C6, agents stage, the mirror role promotes into `exchange/`, and `fforest corpus build` writes to staging only |

## cc_3 review of P3A and P3C (`R2_cc3_P3A_P3C.md`)

| Change | Owner | Ruling |
|---|---|---|
| RV-01…RV-20 | P3A for §13–§16; P3C for §21–§25 | Accept after re-deriving each one. RV-01 implements the VOI ruling (R2_RULES §3); REF-714 sits in the 700–799 block. RV-14's verdict-table fold applies to every verdict table in both parts (R2_RULES §2), and is the main size offset. The byte counts in this review are hand tallies (the shell was down), so measure them |

## Gemini review of P3B (`R2_agy_P3B.md`)

| Change | Owner | Ruling |
|---|---|---|
| P3B-01…P3B-20 | P3B | Accept after re-deriving each one. Exceptions: **P3B-14** lands ERGO-04, -11 and -13 but **not the ERGO-08 renames** (the lead applies `R2_VERB_MAP.tsv` in one pass). **P3B-06** calls P3A §14.7's `VoiEstimate` and does not define a second engine. **P3B-01**'s after-tax bridge cites P3C §25 for the tax rules; it does not restate them. The P3B-01 reservation-price timing kernel is DESIGN. Its gain over fixed rotation is a HYPOTHESIS that the gym measures (KA-12: ≈ 0 in the random-walk control world, and small under mean reversion), so the plan must never assert it as an expected uplift. **P3B-19 and P3B-20** are P2-priority and are applied only if P3B still ends net-neutral or smaller |

## Review of the lead parts (`R2_cc_lead_parts.md`)

| Change | Owner | Ruling |
|---|---|---|
| C1, C6, C11, C14 (the §10 side) | P2 | Accept. The definitions land in §10; the lead side cites them. BD-116 (the bootstrap registrar) is a new bead |
| C2, C9, C10, C13, C12 (the §27 α ledger) | P4 | Accept after re-derivation. P4 decides whether the per-task α ledger fits §27's ConfirmationRequest design, and says why |
| C3–C5, C7, C8, C12 (D.2/D.3), C14–C20 | Lead | Accept after re-derivation. The lead files must end net-neutral or smaller in assembled bytes; C20 and further cuts pay for the additions |
