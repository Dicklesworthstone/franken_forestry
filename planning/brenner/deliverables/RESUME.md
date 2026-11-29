# RESUME — RS-20261127-how-should-frankenforestry-be

```yaml
session_id: RS-20261127-how-should-frankenforestry-be
session_label: FrankenForestry architecture and build order (timberland simulation + agent gym)
# Research loop closed; reopen only for a new question of record. Phase 10 wrote DRIFT-CHECK.md.
mode_to_resume: drift-check
last_phase_completed: 10
created_at: 2026-11-29T00:00:00Z
operator_signature: lead operator (Claude Code session, franken_forestry)

question_of_record_path: intake/question_of_record.md
question_of_record_hash: dc82c17a50c5b2538adf74da21300d9922d44bab87e6e2aaba7b4d4476c54548

# The session's corpus is MOR_CASE.md (E-ids) at the project root; corpus/ingested is empty.
corpus_index_path: ../../MOR_CASE.md
corpus_index_hash: 33fc41c296bbfc485323cb795519a7a7364896a1184b60fc79abb368b7a41fb5

disagreement_register_hash: 30b85bf0a457024169dcd734744b405c73ddbf3bb132fbeee20d23153e49ad4f

# Workspace git has no commits (.beads/issues.jsonl is the durable ledger); no ntm checkpoint was exported.
beads_head_sha: none
ntm_checkpoint_archive: none
ntm_checkpoint_id: none

distillations:
  per_model:
    - by: cc
      path: distillations/by_cc.md
      hash: 3f0b91ce6b7cb575c50a8f8b1a71b6f2632e09e81afc329ce782ba763ee08e29
    - by: cod
      path: distillations/by_cod.md
      hash: c98596be7411fcdf830bdc7d8f06202486843fc5e699542d57f474d5e6d7d31c
    - by: agy
      path: distillations/by_agy.md
      hash: f8dd1a9b2ac2b91d139a2c9a4208dfe8babc029026a6c2d12aa9fd829e85daf1
  meta:
    path: distillations/meta_synthesis.md
    hash: 40896e8b9b5e9c1ca97b434099be22e5402d5d597bfb4ac6fbb48702335d0272
  disagreement_register:
    path: distillations/disagreement_register.md
    hash: 30b85bf0a457024169dcd734744b405c73ddbf3bb132fbeee20d23153e49ad4f

ledger:
  path: deliverables/H_LEDGER.md
  hash: 91ad5b95426f07de9e5edad0a6efd7c60db991290ccd8bc95acddec27c37fe12
  hypotheses: 44                     # survive 13, downgrade 15, kill 15, merged 1, unresolved 0
  question_beads: 1                  # Q-001 (bb-h4y) closed: answered by the comprehensive plan

roster:                              # tmux session franken_forestry--brenner
  - {pane: 0, model: cod, id: cod_2, role: investigator (B-pass), state: parked (weekly quota)}
  - {pane: 1, model: agy, id: agy_2, role: investigator / plan lanes, state: idle}
  - {pane: 2, model: cc,  id: cc_3,  role: investigator (B5) / cross-exam X4, state: parked}
  - {pane: 3, model: cod, id: cod_1, role: cross-exam X1, X5, state: parked (weekly quota)}
  - {pane: 4, model: agy, id: agy_1, role: cross-exam X2, X6, X7 / plan lanes, state: idle}
  - {pane: lead, model: cc, role: operator, adjudicator (ADJ_lead_X1-X7), synthesizer (meta_synthesis)}

agent_mail:
  available: false                   # coordination ran through ntm send + files (phase0: ntm-inbox)

open_threads: []                     # every H bead closed with verdict + evidence; see H_LEDGER.md

downstream:                          # where the session's answer now lives
  plan_root: ../../COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md
  plan_parts: ../plan_parts/
  plan_snapshots: ../snapshots/      # plan_after_R2 … plan_after_R8
  review_record: ../reviews/         # rounds R2–R8, validation probes R2–R8
  beads_draft: ../beads/beads.tsv    # 607 plan beads; br conversion per ../beads/BR_CONVERSION_PLAN.md
```

To resume: `<brennerbot-with-ntm>/scripts/resume-session.sh --dry-run --resume planning/brenner/deliverables/RESUME.md`
verifies the hashes above. A new research question needs a new question of record; this session's Q-001 is closed.
