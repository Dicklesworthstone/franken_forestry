## Prompt 1 — Baseline Claim Mapper

```text
[SHARED INTEGRITY BLOCK]

RUN ID
[RUN_ID]

ASSIGNMENT ID
P00-BASELINE

Read MOR_CASE.md and inspect the cited materials. Map the minimum load-bearing claims and pivotal unknowns needed
to answer the primary question. You are neither critic nor advocate.

Write .mor/run-[RUN_ID]/raw/P00-BASELINE.md. The first non-empty line must be exactly one of:

RESULT_STATUS: MATERIAL_INCREMENT
RESULT_STATUS: NO_MATERIAL_INCREMENT
RESULT_STATUS: BLOCKED_BY_MISSING_EVIDENCE

Then include only useful sections:

DECISION MODEL
- load-bearing factual propositions;
- attributed values, constraints, and loss asymmetries;
- unknowns capable of reversing the answer.

CANDIDATE CLAIMS
Write zero or more atomic provisional claims. Do not target a count. For each include:
- provisional source claim ID;
- claim type;
- atomic statement;
- scope, definitions, and time horizon;
- evidence refs;
- inferential bridge;
- assumptions;
- bounded alternative/defeater check or NONE_IDENTIFIED_AFTER_BOUNDED_CHECK with search scope;
- claim-type-specific resolution or reversal condition;
- materiality;
- uncertainty basis.

NULL OR BLOCKED RESULT
When applicable, state what you checked or the exact missing evidence/authority and cheapest resolving step.

Do not make recommendations until belief, value, and action are separated.
```

