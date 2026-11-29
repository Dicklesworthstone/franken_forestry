# R2 P4 integration (§27 gym, §28 agency, §29 agent surface)

P4.md went from 132,603 B to 132,536 B (**−67 B**). Every line is ≤ 118 columns.

Checks:
- `gen_registers.py`: problems=0 (1,195 ids).
- `assemble_plan.py --check`: problems=0.
- `check_xrefs.py` on the assembled plan: 0 problems overall, so P4 stays at 0 against its baseline of 0.

Repro: `python3 -I planning/repro/p4_r2_arith.py` re-derives every figure P4 states and prints PASS. It covers:
- the power register;
- COST-01;
- V_cont;
- the GATE-CAL-01/02 run, using P2 §10.9's R = 370;
- POSCTL and FAM-01;
- BASE-01;
- Σα;
- a cross-check of P3A's KILL-GROW-COST.

## Dispositions

**GPT review (`R2_cod_PartII_PartIV.md`)**

| Change | Disposition | Reason |
|---|---|---|
| 01 | Wholeheartedly | Admitted/Finalized transcript, signed heads, retry by authenticated key, acyclic `ReceiptCore`. A changed digest under the same key gets a new code, 625 (exit 6), because 605 means something else. |
| 02 | Wholeheartedly | Dispatch claim, business-key `OccurrenceId` plus `intent_digest`, `effect prepare --dry-run/--reserve`, `effect revoke`. |
| 04 | Somewhat | Adopted the per-ADR register and "real-world skill qualifies only through §10". The proposed diffs deleted ADR *Why* text, so I kept every *Why* and added *Rejected* (R2_RULES §2). |
| 05 (OPEN-AUTH-10) | Wholeheartedly | Default: M0 Git witness only with a signed receive receipt, else 225. |
| 06 | Wholeheartedly | Single release rule: common checks plus one registered path. |
| 07 | Wholeheartedly | The terminal mark is a feasible successor of the whole ownership, with an enclosure, error-widened paired bounds, and liabilities assigned exactly once. TV-01 checks the continuation gap. |
| 09 | Wholeheartedly | §28.12 and INV-AUTH-9: adoption appends authority, never class; reconstruction under ADR-CLAIM-05 (215/236); NL-2 caps. |
| 12 | Wholeheartedly | RESTORE-01 and NULL-01 are aliases citing §10.9. §27 supplies the instrument. |
| 15 | Wholeheartedly | MCP binds the principal, the sidecar grants nothing, and PARITY-01 is deterministic. |

**Gemini ERGO items (`R2_agy_agent_ergonomics.md`)**

| Item | Disposition | Reason |
|---|---|---|
| 01 | Wholeheartedly | Triage in two phases with `--focus` and `--actionable`; `next`. |
| 03 | Wholeheartedly | Usage recovery through P2's 110: edit distance 1, alias hints, `id_discovery`, `FFOREST_*` warnings. |
| 04 | Wholeheartedly | `fix_cmd` is a typed `CommandRef` that the receiving role can run, otherwise null with `requires_input`. |
| 05 | Wholeheartedly | Help footer and a robot-docs guide under 80 lines; `schema <FMT-id\|verb>`. |
| 06 | Wholeheartedly | Refusal table rebuilt with runnable fixes; 304/305/312 merged; 308 now also covers implicit Real. |
| 07 | Wholeheartedly | `capabilities` fields and limits. |
| 08 | Wholeheartedly | Cluster map and alias rule in §29.4. Verbs are not renamed in the body. |
| 09 | Wholeheartedly | World binding `--world` > `FFOREST_WORLD` > session; Real is never implicit. |
| 10 | Wholeheartedly | MCP profiles, a discover tool, `macro_start_shift`, resources, `idempotency_key`. |
| 11 | Somewhat | A pending job exits 0 with a `JobView` and `job status`, not `status: pending`, which would break §11.4's `Status` enum. |
| 13 | Wholeheartedly | NDJSON `--from-stdin` batches (ADR-SURF-08). |
| 15 | Wholeheartedly | `doctor` components, `fallbacks_active`, and the rider per §30.7. |
| 16 | Somewhat | `authority pending` was not added as a new root. Triage's authority queue plus `effect list --state awaiting-human` cover it. |
| 17 | Somewhat | The checks became deterministic (frozen corpus of ≥ 50 probes, ≥ 90% reach the intended verb; byte-identical re-runs). Median bytes are reported, not gated. GATE-AGENT-01 keeps its P(pass) arithmetic. |

**Verb map.** The cluster structure and alias rule are in §29.4, and no verbs were renamed. `explain` now answers refusal codes itself, consistent with the map's `refusal explain` → `explain`.

**Dedup clusters (`DEDUP_AUDIT_R1.md`)**
- D-01: §27.2, §28.2 and §29.2 verdicts now cite App. A.2/B; local rows kept.
- D-05 and D-39: the §29.6 prose was removed and §11.4 is the type home. This is now a P2 ownership change; see the item below.
- D-12: §27.14's old table was removed and the COST-01 restatement trimmed.
- D-14: determinism now cites P2 §12.4 and P5A §30.8.
- D-15: KA entries cite App. D.1, and KA-1a cites §15.1.
- D-17: the quarantine rules cite P5B §33.3–33.5.
- D-21: ADR-GYM-14 cites ADR-GROW-11.
- D-23: horizon, pulse and V_cont figures cite §27.1 or §27.9.
- D-25: the aliases cite §10.9.
- D-30: §29.4 cites App. H.1.
- D-33: the digest chain cites ADR-DEC-01.

**Validation probes**
- BD-236 (probe 3): `ScenarioIndex`, `LeagueSpec`, `MarketCondition`, and η drawn from §19.9's `ImpactElasticityFamily`.
- BD-310 (probe 10): brief class order, flip-margin-then-id sort, the overflow rule, CAS `--since`, and the authorized view.
- BD-401 (probe 11): §28.12.

**INTEGRATION_NOTES**
- 32: kill triggers are measured in the KA-01 record; KILL-5 is deterministic; KILL-6 runs on the FAM-01 worlds.
- 33: registries plus `exchange promote` are in §29.4.
- 34: the digest chain, and `tail_ceiling` compared with CVaR95.

**R2_RULES §3**
- `PriceKind` was removed in favour of §19.9 `PriceProcess`, which world families select from.
- `Tier` in §27.4 became `DecisionTier`; §28.6's `Tier` remains the autonomy ladder.

**Lead items**

| Item | Disposition | Result |
|---|---|---|
| C2 | Accepted after re-derivation | KILL-GYM-7 fires on exploit recurrence or a POSCTL failure; no promotion is a BET-6 finding. GATE-GYM-POSCTL-01 passes at ≥ 13/20, with P = 0.968 / 0.132 and about 271 core-h. |
| C9 | Accepted | BASE-01 requires regret ≤ 0.25·14.747 = 3.69 $/ac PV. |
| C10 | Accepted | Added `fs1-value-nipf` against BL-NIPF, OPEN-GYM-15, its own ledger, and the label "value against a typical family owner". |
| C12 | Accepted | One ledger per task. Σα_i telescopes to α only on a single ledger. |
| C13 | Accepted | FAM-01 is seeded, n = 20, kill at ≥ 11, with P = 0.017 / 0.412 / 0.952. |

**Coordinator items from P2, P3A, P3B, P3C and P5A.** All were addressed.
- **§29.6.** The example validates against §11.4: no `world.task`, and it carries `decision_grade`, `active_claim_ceiling`, `effects_real`, `freshness` and `fallbacks_active`.
- **Type definitions.** `MandateView` and `EffectStateView` are in §28.6, and `Page` is in §29.8.
- **Other P2 items.** GATE-CAL-01 has its own M1 gate-run line (3,110 worlds, about 37 core-h). INV-SURF-9 cites INV-ENV-4.
- **Registry (§29.4).** Now listed: P3A's elicitation registry and FMT-ELICIT-1, VOI with 714/715, and P3B's discovery and packet verbs. The async contract now names every part's long verbs.
- **P3C.** The `ScenarioIndex` path fields and the Fermi row (428,571 t, 16,484 loads) are in.

## Items for other parts and the lead

1. **P2 or lead: FMT-ENV-1 register row.** P4's row is removed, so add `FMT-ENV-1 | Envelope | 11.4` to P2's PART-REGISTERS. No check currently flags the id as unregistered.
2. **P2 §10.9.** COST-01 is now 27.12 core-h at n = 473 (2 × 13.56), not 22.4. The 37 core-h CAL run is its own gate-run line, outside COST-01.
3. **Lead App. D.2/D.3 and GATE-GYM-POWER-01.** The 4-test-independence n = 391 is superseded by the J = 8 union-bound register (473 / 583 / 737 / 857). Independence is not provably conservative here, because Cov(C−B1, C−B2) can be negative.
4. **P3A §14.8 KILL-GROW-COST.** The 300 ns trigger is unchanged. Its inputs should read 11,352 world-arms and 27.1 core-h. At 1 µs the figure is 74.6 core-h, not 61.6. This is verified in the repro script.
5. **Lead App. H.1.** Add a row for P3A's elicitation-protocol registry file. P3A names no path; P4 cites it by owner.
6. **P5B App. F.3.** P4 §28.11 owns the `Label` lattice (D-03) and no longer points at F.3 as its source.
7. **P3C.** `Sent` remains P3C's FA-slot state. P4's `EffectState` uses `DispatchClaimed`, so the two do not conflict.

## Bead refresh routes

| Bead | Change |
|---|---|
| BD-247 | GATE-GYM-POSCTL-01 |
| BD-248 | `fs1-value-nipf` / OPEN-GYM-15 |
| BD-256, BD-262 | n = 473; cap 27.12 core-h; V_cont 2.46 core-h |
| BD-250 | KILL-GYM-1/2 measured in the KA-01 record |
| BD-338 | BASE-01 at 3.69 $/ac |
| BD-236 | `ScenarioIndex` paths, `LeagueSpec`, η family |
| BD-310 | Brief ordering and overflow; a token budget without a tokenizer is a 110 usage error |
| BD-401 | Adoption appends authority; independent reconstruction; 215/236 |

## Verb-map errors (`R2_VERB_MAP.tsv`)

**Missing rows.** None of these verbs has a row:
- `effect list`, `effect revoke`
- `mandate list`, which should map to `world mandate list`
- `charter list`, which should map to `world charter list`
- `job list|status|result|cancel`
- `plan list|show|status|packet`
- `decision card list`

**Flag-grammar merges.** Two mappings join verbs whose flags do not match:
- `growth forecast register` → `forecast register` joins `--panel --snapshot` with `--question --dist`.
- `hazard absence show` → `claim absence` has different flags.

The mapped verbs need flag aliases, or the rows should not merge.

**Owner column.** For `exchange promote` the column says §30.10 (the verb table). The rule's owner is §30.5.
