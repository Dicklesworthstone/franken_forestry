## Prompt 2 — Bounded Reasoning Operator

Replace every placeholder. Give one pivotal subquestion, not “analyze the whole project.”

```text
[SHARED INTEGRITY BLOCK]

RUN ID
[RUN_ID]

ASSIGNMENT ID
[ASSIGNMENT_ID]

RAW OUTPUT PATH
.mor/run-[RUN_ID]/raw/[ASSIGNMENT_ID].md

PRIMARY QUESTION
[PRIMARY_QUESTION]

PIVOTAL SUBQUESTION
[PIVOTAL_SUBQUESTION]

REASONING OPERATOR
Name: [MODE_NAME] ([MODE_CODE_OR_WORKFLOW_OPERATOR])
Input: [EVIDENCE_OR_CLAIMS_THIS_OPERATOR_MAY_USE]
Operation: [EXACT_TRANSFORMATION]
Valid output: [JUSTIFIABLE_OBJECT_OR_CLAIM_TYPE]
Characteristic overreach: [HOW_THIS_OPERATOR_REWARD_HACKS]
Competent null: [WHEN_NO_MATERIAL_INCREMENT_IS_CORRECT]
Downstream consumer: [WHAT_USES_THE_OUTPUT]

Read MOR_CASE.md and direct sources independently. Do not read other raw agent outputs.
Apply only the bounded operation. Your assignment does not imply that a problem, contradiction, recommendation,
creative idea, competing value, or disagreement exists.

Write the raw output path above. Its first non-empty line must be exactly one of:

RESULT_STATUS: MATERIAL_INCREMENT
RESULT_STATUS: NO_MATERIAL_INCREMENT
RESULT_STATUS: BLOCKED_BY_MISSING_EVIDENCE

Then include only useful sections:

WHAT I CHECKED
Sources, searches, executions, examples, derivations, or value authorities actually examined.

CANDIDATE CLAIMS
Zero or more atomic provisional claims using:
- provisional source claim ID;
- claim type: observation | deductive | causal | forecast | value | recommendation | design_option | question;
- statement;
- scope / definitions / time horizon;
- evidence refs;
- inference;
- assumptions;
- bounded alternative/defeater check; NONE_IDENTIFIED_AFTER_BOUNDED_CHECK is valid;
- claim-type-specific resolution or reversal condition;
- materiality;
- uncertainty basis.

NULL OR BLOCKED RESULT
When applicable, state what was checked or the exact missing fact/environment/authority and cheapest resolving step.

Repeating MOR_CASE.md is not an increment unless you independently validate it through a different method.
Different wording is not independent evidence.
```

