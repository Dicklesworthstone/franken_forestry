# B3 decider draft — WP-12 (authority, effects, mandates, scorecards and the M2 authority gates)

This draft decides all 34 open requests in `B3_DECISIONS_WP-12.tsv` (B3D-WP-12-01…23 and -50…60). It is planning
only: nothing has been applied to the live plan, the beads, the register or `gate_beads.tsv`.

Each decision builds on accepted register entries and names the ones it uses. Where a decision extends or narrows an
accepted entry, it says so under "Accepted entries extended or read". Plan citations are `plan:N` in the frozen
snapshot. Every claim and every `old` string was checked against the parts as they stand now. Other batches
(WP-03F, WP-10, WP-11a, WP-11b, WP-13, WP-14, WP-15a, LEAD-18, LEAD-19, LEAD-20) landed while this draft was being
written, and the dry run was repeated after each.

## Files

| File | Rows | What it holds |
|---|---|---|
| `DRAFT_WP-12.tsv` | 34 | one decision per request (`req_id scope decision reason plan_part plan_old plan_new beads_changed`) |
| `EDITS_WP-12.tsv` | 20 | plan-part edits in apply order: P4 ×15, P5A ×2, P7_lead ×2, P01_lead ×1 |
| `PATCHES_WP-12.tsv` | 7 | bead patches: 6 done_when (BD-391, 392, 402, 404, 406, 419) and 1 depends+ (BD-412 depends+ BD-402) |
| `ROUTE_WP-12.tsv` | 114 | one row per bead per decision; 38 beads, 8 of them outside WP-12 |

For a request with several edits, the DRAFT row's `plan_part` lists every part and `plan_old`/`plan_new` hold the
first edit; EDITS holds all of them (the WP-09 convention).

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| plan+beads | 10 | 01, 04, 05, 07, 09, 10, 14, 17, 20, 50 |
| bead-only | 24 | 02, 03, 06, 08, 11, 12, 13, 15, 16, 18, 19, 21, 22, 23, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60 |
| answered | 0 | none |
| Owner action (.md only) | 2 | the money and people parts of 57 (OPEX rates, auditor, tasks, OPEN-THESIS-2) and 58 (who holds the ratifier role) |
| Undecided for the lead | 0 | two judgment calls are flagged below |

No new refusal code (no NEWCODE), no new registry and no new FMT id: every new digest uses an existing format id
with a `<FMT>/<part>` context (B3D-WP-02a-02). The only types added to fences are `Duration` (12-05) and
`ReleaseState` (12-20), plus two optional `ActionClass` fields (12-14, 12-17).

## plan+beads items, ranked by beads unblocked

| Rank | Request | Parts | Beads it unblocks | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-12-04 | P4 | 9: BD-390, 394, 396, 397, 399, 403, 404, BD-246 (WP-07), BD-303 (WP-09) | §28.6 gains an "Object digests (DESIGN)" paragraph: preimage and context of every §28 id |
| 2 | B3D-WP-12-50 | P4, P01_lead | 9: BD-007 (WP-00), BD-410, 411, 412, 413, 414, 416, 418, 731 | the eight register lines gain their primary ClaimType |
| 3 | B3D-WP-12-07 | P4, P5A | 6: BD-390, 393, 394, 404, 410, BD-012 (WP-00) | OPEN-AUTH-1 row and P5A Ed25519 row admit fforest-authd's Sim and Shadow keys from M2 |
| 4 | B3D-WP-12-09 | P5A | 5: BD-393, 404, 410, BD-309 (WP-09), BD-012 (WP-00) | P5A `nix` row also admits `fforest-authd::peer` from M2 |
| 5 | B3D-WP-12-14 | P4 | 5: BD-390, 392, 394, 396, 398 | FMT-ACLASS-1 and `ActionClass` gain optional `budget_field` |
| 6 | B3D-WP-12-05 | P4 | 4: BD-390, 392, 394, 398 | §28.6 fence defines `pub struct Duration(pub u64)` (whole ms) |
| 7 | B3D-WP-12-17 | P4 | 4: BD-390, 392, 396, 415 | FMT-ACLASS-1 gains optional `lease_ms`; `ActionClass` gains `lease: Option<Duration>` |
| 8 | B3D-WP-12-20 | P4 | 3: BD-399, 400, 413 | §28.11 fence gains `ReleaseState { Embargoed, Released { public_ref } }` |
| 9 | B3D-WP-12-01 | P7_lead | 2: BD-731, BD-419 (plus the gate_beads.tsv row) | §40.4 M2 Authority row adds GATE-AUTH-RECOVERY-01 |
| 10 | B3D-WP-12-10 | P7_lead | 1: BD-399 (BD-414, 417 and 273 unchanged) | §40.4 wave 2 lists score as a new E crate, not a split |

## Lead-flagged items

The lane flagged these for the lead. Each has a recommendation, the plan evidence, and what the alternatives cost.

### 12-01: GATE-AUTH-RECOVERY-01 is an M2 exit gate

- **Recommendation: yes (the lane's (a)).** §40.4's M2 Authority row adds it (P7_lead edit). The lead adds the row
  `M2  GATE-AUTH-RECOVERY-01  BD-731` to `planning/beads/gate_beads.tsv` **in the same apply**.
- **Evidence.** Everything except one table says M2:
  - §28.16 heads the gate "(M2, Sim)" (plan:9438);
  - its P4 register line says "(M2)" (plan:11802);
  - BD-731, its run bead, is M2 and already sits under BD-419, which is under BD-348;
  - BD-419 (the M2 authority exit) must already "File … GATE-AUTH-RECOVERY-01 … records".
  - Only the §40.4 Authority row (plan:12265) leaves it out, and `assemble_plan.py` takes §36's milestone column from
    that row, so the generated §36 shows "—".
- **Why the two changes must land together.** `gen_beads.py` checks both directions:
  - edit without the row: `M2 GATE-AUTH-RECOVERY-01: §40 exit gate with no run bead in gate_beads.tsv`, exit 4
    (reproduced in scratch);
  - row without the edit: "is not among §40's M2 exit gates".
- **Alternatives.** (b) "M2 but not exit" leaves BD-419 filing a record that no closure binds. (c) "keep —" contradicts
  §28.16 and the register line, and needs BD-419's done_when cut. The §28.11 rule to re-run the drill before tenant
  operation and after custody or storage changes stays as an operating rule in both cases.

### 12-10: fforest-score is a new E crate; nothing moves out of fforest-verify

- **Recommendation: the lane's (a).** fforest-score holds the §28.10 Scorecard, ScoreCounts and VarianceTree. It
  calls the K4 `fforest-verify::scores` scorers through their public API. §40.4's wave-2 sentence is reworded so that
  score is no longer called a split.
- **Evidence.**
  - The §31.4 atlas marks no split on fforest-verify's scores module (plan:10340).
  - §31.5 keeps `fforest-verify::{scores,monitors,forecast}` in K4 and puts fforest-score (M2) in E (plan:10363,
    10365).
  - `fforest-cli::forecast_settle` calls the K4 scorers (plan:10373).
  - Only §40.4 (plan:12244) calls it a split.
- **Alternatives.** (b) moving the scorers into an E crate would need K4 → E imports (an upward edge) and would
  re-home every K4 importer. (c) folding the scorecard into K4 drops a crate that §31.5, BD-399 and the allowlist
  already name.

### 12-07 and 12-09: fforest-authd's keys and host contract

- **Recommendation: the lane's (a) for both, with two allowlist edits.**
  - **12-07 (keys).** B3D-WP-02b-03's non-Real Ed25519 custody is extended to fforest-authd:
    - keys come from runtime entropy, live in `<authd_home>/keys` (0700, the fforest-authd OS user) and are never
      exported;
    - KeyId = SHA-256(public key), and public keys are published with the heads;
    - each signature covers context ‖ NUL ‖ P-8, with contexts FMT-MANDATE-1 (HumanRoot terms), FMT-RATIFY-1,
      FMT-LEDGER-1/humanact, FMT-MANDATE-1/record (12-08) and FMT-MANDATE-1/session (12-23);
    - fforest-authz verifies with public keys only;
    - Real keeps refusing 325 until OPEN-AUTH-1 closes.
  - **12-09 (host contract).** fforest-authd mirrors the sealer:
    - socket `<authd_home>/run/authd.sock` in a 0750 directory, with length-prefixed P-8 JSON and the S0 Refusal as
      the refusal reply;
    - peer uid checked through nix on both ends;
    - `config/authd_principals.toml` maps uid to principal and role, and an unlisted uid refuses 330;
    - five separation predicates (B3D-WP-02b-07's list), which BD-393 probes and BD-404 wires into doctor's
      separation component (the B3D-WP-09-63 adapter pattern).
- **Evidence.**
  - ADR-AUTH-02 requires asymmetric roots held by another OS user, with verifiers holding public keys only
    (plan:8842-8846).
  - fforest-authd must sign HumanRoots, Ratifications and tokens at M2 (plan:9418-9425), but `Signature` is "Ed25519
    design pending OPEN-AUTH-1" (plan:9014). OPEN-AUTH-1's default only blocks Real releases (plan:9503).
  - INV-AUTH-2 requires proven two-user separation (plan:9339). The sealer's peer check, predicates and principals
    file are decided (B3D-WP-02b-07, -21, -22); nothing covers authd.
- **The two narrowings you are ruling on.**
  - The P5A Ed25519 row's confinement adds fforest-authd (signing) and fforest-authz (verification only) from M2. The
    edit also rewraps the old 253-character P5A line to ≤ 118.
  - The P5A `nix` row adds `fforest-authd::peer` from M2. This narrows B3D-LEAD-09 (1)'s "no other module may". The
    alternative is fforest-authd importing `fforest-gym::peer`, which would put the gym library inside the authority
    daemon's closure; this draft does not do that.
- **Alternatives.** 12-07 (b) blocks BD-393 on an owner decision. 12-07 (c) leaves Journey C and GATE-AUTH-01 without
  an authd signature. 12-09 (b) "CLI under sudo" gives the agent no request path, and (c) defers past M2.

### 12-13, 12-14 and 12-15: mandate derivation, budgets and veto

- **12-13 recommendation: the lane's (a).**
  - fforest-authd signs every mandate. A root needs user presence. A derive is checked by authd (caller holds the
    parent, chain and subset verified) and recorded as a signed MandateIssued without fresh presence, because a strict
    subset grants nothing new.
  - The verifier walks from root to leaf.
  - Per-caveat subset order: any failure refuses 321, and ObjectiveUnit or money-basis mismatches refuse 105/117
    first. An empty parent unit or tract list means none, never all. A longer purpose_window is stricter. kill is free,
    because a release needs every switch on the chain untripped.
  - Evidence: a Mandate is "a macaroon chain below a HumanRoot", "macaroons only attenuate", and verifiers hold public
    keys only (plan:8842-8846, 9006). A derived mandate is a subset in every caveat (plan:9178). An HMAC chain needs a
    shared secret, which ADR-AUTH-02 rejects, so authd signs each link instead.
- **12-14 recommendation: the lane's (a) with one change.**
  - FMT-ACLASS-1 gains optional `budget_field`, a JSON pointer to the intent's Money. Without it a class has no
    Mandate path.
  - Budgets pool, not partition: each reservation locks every ancestor's budget, with pending and siblings included.
  - The economic-purpose key is (root mandate, class, basket or else tract set). **The lane's recipient is dropped**,
    because splitting across buyers is exactly the structuring INV-AUTH-4 exists to catch.
  - The aggregate tail is the sum of member CVaR95 bounds (CVaR is subadditive).
  - Codes: 304, 305, 312 and 313 as listed in the row.
  - Evidence: INV-AUTH-3 and INV-AUTH-4 (plan:9340-9341) and the Mandate path's 312/305 (plan:9068-9093). K0 cannot
    find an amount in an opaque intent body without a registered pointer, and other WPs (field, FA, carbon in
    B3D-WP-15a-63) register classes, so the field belongs in the shared schema, optional.
- **12-15 recommendation: the lane's (a).**
  - A veto is a pre-claim revoke recorded with reason veto, by an ancestor-mandate holder or a human holding the
    class's sod approver role.
  - It goes through `fforest effect revoke <digest> --veto` (a new flag on BD-404's row) or
    `fforest-authd authority revoke`.
  - A vetoed occurrence needs a new reservation, which restarts the veto clock.
  - Evidence: the release rule needs veto_window "elapsed unvetoed" (plan:9088-9089), but no veto act exists.
    `effect revoke` is already the pre-claim revocation (plan:9406-9407).
  - Alternatives: (b) humans only would stop an agent parent in the FS-3 chain from stopping its child. (c) "any
    revoke" loses the record that a Scorecard's prepared_rejected (12-19) counts.

### 12-22 and 12-23: the §28.15 verb rows and the MCP sidecar

- **12-22 recommendation: the lane's (a), with three overrides.**
  - Rows follow the decided WP-09 field rules: B3D-WP-09-02 pattern, 09-05 id_kind, 09-15 next_action, 09-16 packing,
    09-22 worlds, 09-25 derived flags (`--dry-run` is never listed), 09-26 runs_as and 09-62 `--confirm` on execute.
  - Override 1, worlds: **all four worlds on every row**. The handlers raise 329 (Replay reserve, Replay or Shadow
    execute) and 325 (Real), so no world refuses 308 by omission (INV-AUTH-1). The lane had sim+shadow, or sim only.
  - Override 2, MCP: **only `world mandate derive` and `world charter issue` are mcp.excluded** (and BD-401's
    `claim adopt`, a human signature act). `effect request-authority`, `world mandate request` and
    `plan request-ratification` stay on MCP, because they ask for authority and grant none, and §29.9 puts the
    authority queue in `macro_start_shift` (plan:9746). B3D-WP-09-16 excludes "authority issue (token, mandate or
    charter issue, human signature acts)", which a request is not. BD-404's done_when is patched to name the two rows.
  - Override 3, schemas: the schema ids are the canonical verb name (the decided WP-09 rule), not the lane's
    `fforest.<cluster>.<verb>.in/out.v1`.
  - The three human-waiting requests are `async_job` returning JOB-…; all other rows are fast_sync with a 30 s
    timeout.
- **12-23 recommendation: the lane's (a).**
  - FFOREST_SESSION names a 0600 P-8 file {principal, world, scope, expires_at, sig}. fforest-authd signs it (in Sim,
    the world's SimAuthority) under FMT-MANDATE-1/session, and fforest-authz verifies it; any failure refuses 304. The
    CLI's session resolver runs the same check (INV-SURF-5).
  - The sidecar runs as the agent's own OS user, which holds no keys. It spawns the pinned fforest with typed argv and
    an environment cleared except FFOREST_SESSION and FFOREST_WORLD.
  - Tool names are `fforest_` plus the canonical verb name with underscores.
  - The log is `<state_dir>/mcp/sidecar.ndjson`.
  - The embedded binary SHA-256 and FMT-VERBS-1 digest are checked against `fforest capabilities --json` at start and
    per call (570).
  - Evidence: §29.9 requires an attested 0600 token with 304, typed argv, a minimally privileged account, 570/571 and
    269 (plan:9743-9754). §28.4 already binds worlds through the session file (plan:8905-8906).

## Accepted entries extended or read (none contradicted silently)

- **B3D-WP-02b-03 is extended (12-07).** Non-Real Ed25519 custody now covers fforest-authd's Sim and Shadow keys from
  M2. Real ratification signing stays owner scope (B3D-LEAD-06).
- **B3D-LEAD-09 (1) is narrowed (12-09).** The nix row admits `fforest-authd::peer` from M2 beside `fforest-gym::peer`.
- **B3D-LEAD-09 (4) and B3D-WP-08-02 are followed (12-50).**
  - Claim types go on the register lines, and BD-007 seeds those rows.
  - Each run bead adds its run slot before its first run.
  - argv is not a GateDef field; each record carries its command in the 08-02 form
    `xtask gate record <GATE> --bead <BD> -- cargo test … --test <gate_test>` (B3D-WP-08-94).
  - The older 02b-11 argv rule is not cited.
- **B3D-WP-09-61 is followed (12-11).** A superseded plan refuses 214 StaleBasis, not the lane's 192.
- **B3D-WP-03-20 and B3D-WP-09-07 are followed (12-12).** A semantically invalid registry row refuses 218, and 528 stays
  for citation and catalogue mismatches only.
- **B3D-WP-09-04 and B3D-WP-07a-51 are read, not changed (12-04).** The types stay where they are. BD-303's CONTRACT.md
  addendum and BD-246's goldens cite the new §28.6 preimages (ROUTE).
- **B3D-WP-07a-53 is followed (12-19).** CELL-GYM is the sealer's alone, so Scorecard records go in CELL-EFFECT.
- **B3D-WP-09-63 and B3D-WP-09-70 are extended (12-09, 12-54).** Doctor's separation and mcp_sidecar components read
  adapters that BD-404 and BD-405 supply from M2. 09-70's pre-M2 not_unlocked is unchanged.
- **B3D-WP-09-36's manifest pattern is reused (12-51, 12-57).** That is set.json plus plain-BLAKE3 gate inputs, with no
  new FMT id.
- **B3D-WP-06b-08 (12-52) and B3D-WP-07b-18 (12-56) are mirrored.** That covers the 8 crash points and the strict 25%
  rule.
- **B3D-WP-15a-20 takes its first branch.** It said BD-487 reuses BD-402's syn-scale-ticket-v1 "if B3D-WP-12-03 lands
  as its (a)". 12-03 lands that way.
- **B3D-WP-11b-38 agrees (12-52).** It leaves the live effects fence and the FA Sent arm to GATE-EFFECT-01 (BD-412),
  which is where 12-52 puts them: a synthetic SlotKey at M2, and the real bridge at M4. B3D-WP-11a-59 and -65 (BD-396
  reads the S0 epoch projection and PlanLineStaleNotice) touch nothing decided here.
- **B3D-WP-15a-63 is compatible.** BD-481's carbon_enrolment row is unaffected, because `budget_field` and `lease_ms`
  are optional.
- **DRAFT_WP-00F's note on 12-50 is respected.** The argv part is moot under B3D-LEAD-09 (4), and the BD-412 and
  BD-731 routes carry only scope and the recorded-command form.

## Overrides of the lane's recommendation

| Request | Lane | Chosen | Why |
|---|---|---|---|
| 12-02 | FMT-SIGACT-1 approver_roles ['owner'] | the class's sod approver role from the §28.9 chain | 'owner' is not a chain role (plan:9174-9177) |
| 12-04 | OccurrenceId key `PlanLine {line: PlanLineRef, cycle}`; ReservationId stored with the RSV- prefix | `PlanLine {origin, line, cycle}`, where origin is the first plan digest of the `supersedes` chain; stored bare hex, with RSV- shown by the CLI | a PlanLineRef carries the version, so re-ratification would mint new occurrences (ADR-AUTH-05, plan:8857); FMT-IDS-1 prefixes are display |
| 12-06 | a `Refusal::with_retry_after` builder; check-registries requires the tests (528) | Refusal fields are pub, so no builder; BD-391's own test `refusal_3xx_tests_cover_rows` | check-registries is BD-008's (WP-00) plan-versus-registry tool and does not read tests |
| 12-11 | 192 for a superseded plan; 101 for i128 overflow | 214 StaleBasis (B3D-WP-09-61); 111 MoneyOutOfRange | G-MONEY makes checked overflow refuse 111 (plan:1089-1090) |
| 12-12 | 528/527 for bad rows; a new FMT-SODPOLICY-1 | 218 (B3D-WP-03-20); context FMT-ACLASS-1/sod | no new App. H id |
| 12-14 | purpose key includes recipient | recipient dropped | splitting across buyers is the structuring to catch |
| 12-18 | new FMT-CHARTER-1 | FMT-MANDATE-1/charter | no new App. H id |
| 12-19 | one CELL-GYM record per (author, period) | a CELL-EFFECT record | CELL-GYM is sealer-only (plan:2017; B3D-WP-07a-53) |
| 12-21 | role from sod_policy; agent request queued in `effect list --state awaiting-human`; id_discovery `claim show` | role from `config/authd_principals.toml`; agent gets 330 with requires_input and no queue; id_discovery `brief stand` (B3D-WP-09-02); refusals add 247, 304, 308 and 325 | an adoption is not an effect, so it has no place in the effect queue |
| 12-22 | worlds sim+shadow or sim only; requests MCP-excluded; schema ids `fforest.<cluster>.<verb>.in/out.v1` | all four worlds; only derive and charter issue excluded; canonical verb name | INV-AUTH-1; B3D-WP-09-16; the decided WP-09 schema rule |
| 12-51 | a new registries/auth_attacks.toml and FMT-AUTHATTACK-1 | P-8 attack files plus a set.json manifest (B3D-WP-09-36) | no new H.1 registry or H.2 id |
| 12-54 | an eleventh doctor component `review_battery` | none; the battery state is GATE-REVIEW-01's state in `xtask gate closure --milestone M3` | only BD-419 reads it; a §29.5 change would move WP-09's doctor surface |
| 12-60 | a new pilot FMT id; refusal "named by the §7 owner" | FMT-EFFECT-1/pilot plus FMT-CAUSAL-1's CausalEvidence; 104 NonIdentifiable | FMT-CAUSAL-1 already rules 104 for unidentified claims (plan:753-758) |

## Undecided: for the lead

None. Two judgment calls are worth a glance:

1. **GATE-OPEX-01's claim type (12-50) is Performance.** It is a named operating target on a named scope. It has no
   baseline slate or misspecification family, which RobustValue would need. If the lead reads it as Discipline, change
   one P01_lead edit row.
2. **`syn-ip-budget-v1` (12-02)** is a synthetic Sim tail estimator whose loss bound is the purchase price (§28.5
   "budget-capped"). It exists so that one Sim class is mandatable and the Mandate path can be tested at all. The real
   per-class estimators stay OPEN-AUTH-3 (decisions lead). If the lead prefers no named estimator, drop it and accept
   that the M2 Mandate tests use a fixture-only class.

## Owner action

| Item | Request | What the owner decides | Recommendation | What waits on it |
|---|---|---|---|---|
| GATE-OPEX-01 money terms | B3D-WP-12-57 | the $ rates (compute per core-hour, tokens, owner and ratifier per hour); the auditor; the quarterly and annual task list; approval of OPEN-THESIS-2's matched G&A schedule | freeze one rate card before Shadow week 1 of the 12-week window; use invoiced rates for compute and tokens and a loaded hourly rate for people; name an auditor who does not hold the ratifier role | BD-418's verdict. Until then its record is Indeterminate, KILL-OPEX-1's assessment is BlockedByData and no operating-cost claim is made (plan:244-263, 12073) |
| Ratifier principals | B3D-WP-12-58 | which humans hold the ratifier role in `config/authd_principals.toml` (OPEN-AUTH-8 for a one-owner deployment) | list every human who will sign plans; in a one-owner deployment that is the owner alone, scored on all 68 cards; scripted reviewers are controls only | BD-416's GATE-REVIEW-01 run (M3) |
| Real signing | B3D-WP-12-07 | OPEN-AUTH-1 (already in the owner queue) | close it by decision entry before the first Real release | Real releases only; Sim and Shadow signing proceeds at M2 |
| Crate pins | B3D-WP-12-07, -09 | the exact Ed25519 and nix versions at the M0 freeze (already an owner action under B3D-LEAD-09) | unchanged; this batch widens only the confinement, not the pin | BD-012 |

OPEN-AUTH-2 (obligations lead), OPEN-AUTH-3 (decisions lead) and OPEN-AUTH-5 (agency lead) own the Shadow and Real
values (plan:9503-9506). They are not owner actions. 12-02's Sim fixture leaves them open, and their fail-closed
defaults apply.

## Application order and coupling

- **Lead action in the same apply:** add the row milestone `M2`, gate `GATE-AUTH-RECOVERY-01`, bead `BD-731`, note
  empty (tab-separated) to `planning/beads/gate_beads.tsv` with 12-01's P7 edit. Either one alone fails gen_beads (see 12-01).
- **Apply EDITS in file order.** Pairs that depend on each other:
  - 12-07's P5A rewrap comes before 12-09's nix edit. 12-09's `old` occurs once either way. If 12-07 is rejected,
    reject or rewrap 12-09 too, because it would lengthen a 253-character line.
  - 12-14 and 12-17 insert at the same two P4 anchors (the FMT-ACLASS-1 prose sentence and `reality_ceiling: Tier }`).
    Each applies alone. Together the struct reads budget_field, lease, reality_ceiling.
  - 12-17's `lease: Option<Duration>` uses 12-05's `Duration`. Do not take 12-17 without 12-05.
  - 12-50's seven P4 register-line edits and one P01_lead edit change text that the generated §36 copies.
- **PATCHES.**
  - Every patched done_when stays at or below 800 characters: BD-391 503, BD-392 418, BD-402 592, BD-404 563, BD-406 489,
    BD-419 531.
  - The detail of 12-02, 12-04 and 12-08 goes through ROUTE only; BD-390, BD-393, BD-396, BD-401, BD-405 and BD-900
    were already at 782–799 characters.
  - The one edge is intra-WP: BD-412 depends+ BD-402 (12-52). The single GATE-EFFECT-01 run covers field sends
    (GATE-FIELD-04 is its alias, plan:6996), and BD-412 does not reach BD-402 today. No cycle results.
- **Patch file name.** The apply tool numbers it. With the patch files present at the last dry run (up to
  x032_LEAD-20) it would be `patches_R9_zB3D_x033_WP-12.tsv`.

## Bead changes outside WP-12 (routes; no cross-WP edge)

- **WP-00:**
  - BD-007 seeds the eight gates from their register lines (12-50; no text change).
  - BD-012: the Ed25519 and nix rows admit fforest-authd, fforest-authz and `fforest-authd::peer` from M2 (12-07, -09).
- **WP-07:** BD-246's M1 PreparedEffect goldens follow the 12-04 preimages.
- **WP-09:**
  - BD-303's CONTRACT.md addendum cites the 12-04 preimages.
  - BD-309: from M2, separation and mcp_sidecar read BD-404's and BD-405's adapters (12-09, -54).
- **WP-15:** BD-487, BD-489 and BD-805 get description notes on what BD-402 (M2) already owns (12-03).

Each WP-12 bead that needs a rule or type from another bead already descends from it. Checked on the regenerated
beads.tsv:

- BD-404 → BD-393, BD-397, BD-309 and BD-306;
- BD-405 → BD-393, BD-404 and BD-309;
- BD-401 → BD-393;
- BD-394 → BD-393 and BD-812;
- BD-406 → BD-394 → BD-812;
- BD-412 → BD-389 and now BD-402;
- BD-416 → BD-541;
- BD-419 → BD-731.

## Verification

- **Scratch copies.** `$BUILD_SSD/tmp/brconv/decider/WP-12/vbase3` and `vmod3` each hold
  `planning/{plan_parts,beads,tools,repro,snapshots}`, PLAN_SPINE.md and the MOR ledger. They were copied after
  WP-10, WP-13 and LEAD-19 had landed (patch files up to x029), before WP-11a, WP-11b and LEAD-20. In vmod3:
  - the 20 edits were applied;
  - the 7 patches were installed as `patches_R9_zB3D_x030_WP-12.tsv`;
  - the gate_beads.tsv row was added.
- **`verify_all.py` on both copies** gives the same result, "2 check(s) not clean", with no new problem:
  - Both failures are baseline. check_xrefs reports the same 33 D-id rows (only line numbers shift), and r5_A cannot
    find the external asupersync directory.
  - Both copies: assemble problems=0, gen_registers problems=0, check_types undefined=0, check_ancestry 0, check_edges
    0, check_ownership 0 (crate 0, layer 0, so naming fforest-authd in P4 and P5A changes no inferred layer), and every
    repro and appendix_d check reports drift=0.
  - check_types defined names go from 3,412 to 3,416, with 0 undefined.
  - gen_beads gives 624 beads and 0 cycles. Edges go from 2,080 to 2,081, the one added edge.
  - The same comparison on two earlier copy pairs (taken before WP-10 landed) gave the same result.
- **The generated plan** in vmod3:
  - §36 lists GATE-AUTH-RECOVERY-01 with milestone M2 and claim Discipline;
  - the eight register rows carry their claim types;
  - the P5A lines are ≤ 118 characters;
  - every new prose line is ≤ 118 characters (checked by the generator; table rows exempt).
- **Without the gate_beads row**, gen_beads exits 4 naming GATE-AUTH-RECOVERY-01 (scratch copy
  `vmod2/planning/beads_nogate`).
- **Dry run.** `python3 -I planning/tools/apply_b3_batch.py --batch WP-12 --drafts …/DRAFT_WP-12.tsv --edits
  …/EDITS_WP-12.tsv --patches …/PATCHES_WP-12.tsv` against the live parts printed
  `apply_b3_batch: batch=WP-12 edits=20 parts=4 patches=7 register+=34 mode=dry` and exited 0. It was re-run after each
  batch that landed during drafting, last after LEAD-20. The generator's own checks were re-run against the live parts
  and beads.tsv at the same time: each `old` occurs once in order, new prose lines are ≤ 118 characters, and each
  done_when patch matches once and stays ≤ 800.
- Every B3D id cited in the four TSVs exists in `B3_DECISIONS.md`. Every backticked CamelCase word in the
  ROUTE, PATCHES and DRAFT text is a type defined in a fence.
