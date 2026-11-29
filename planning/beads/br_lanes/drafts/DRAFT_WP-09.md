# B3 decider draft — WP-09 (agent CLI, envelope, verb registry, MCP surface)

This draft decides all 59 open requests in `B3_DECISIONS_WP-09.tsv`. It is planning only: nothing has been applied to the live plan, the beads or the register.

The decisions build on the accepted register entries, and each entry it cites is named in its row. Where a decision departs from an accepted entry, it says so below, under "Accepted entries amended or read".

## Files

| File | Rows | What it holds |
|---|---|---|
| `DRAFT_WP-09.tsv` | 59 | one decision per request (`req_id scope decision reason plan_part plan_old plan_new beads_changed`) |
| `EDITS_WP-09.tsv` | 21 | plan-part edits in apply order: P2 ×4, P4 ×16, P5B ×1 |
| `PATCHES_WP-09.tsv` | 11 | bead patches: 9 done_when, 1 title, 1 depends+ (BD-311 depends+ BD-310) |
| `ROUTE_WP-09.tsv` | 148 | one row per bead per decision; 49 beads, 27 of them outside WP-09 |

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| bead-only | 42 | 01, 02, 03, 07, 08, 10, 11, 13, 14, 15, 18, 19, 20, 21, 22, 24, 25, 31, 36, 37, 38, 39, 40, 41, 42, 43, 61, 62, 63, 64, 65, 66, 67, 69, 70, 71, 72, 73, 74, 75, 76, 79 |
| plan+beads | 16 | 04, 05, 06, 09, 12, 16, 17, 23, 26, 30, 32, 33, 35, 60, 68, 78 |
| answered | 1 | 34 (answered in this batch by -60 and -35) |
| Owner action (.md only) | 1 | the agent families part of 38 |
| Undecided for the lead | 1 | option (c) of 37: a cross-WP edge to a non-interface bead |

## plan+beads items, ranked by beads unblocked

| Rank | Request | Parts | Beads it unblocks | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-09-12 | P2 | 11: BD-006, BD-040, BD-092, BD-190, BD-370, BD-230, BD-302, BD-391, BD-304, BD-811, BD-308 | RefusalRow gains `what`, `fix_hint` and `alternatives` |
| 2 | B3D-WP-09-26 | P4 | 10: BD-018, BD-300, BD-301, BD-304, BD-321, BD-070, BD-108, BD-117, BD-245, BD-770 | optional `runs_as = [RoleId]` (330 otherwise); empty `worlds` = runs unbound |
| 3 | B3D-WP-09-60 | P2, P4 | 7: BD-303, BD-307, BD-308, BD-309, BD-810, BD-811, BD-306 | typed Data variants and a new §29.5 payload fence; structural integers exempt from INV-ENV-2 |
| 4 | B3D-WP-09-04 | P4 | 3: BD-303, BD-246, BD-390 | the §28.6 envelope subset (incl. MandateView) moves to BD-303 |
| 5 | B3D-WP-09-05 | P4 | 3: BD-018, BD-300, BD-304 | optional `[[verb.arg]] id_kind`; positional `<name>` args |
| 6 | B3D-WP-09-06 | P4 | 3: BD-018, BD-300, BD-312 | a root row's cluster is its root word |
| 7 | B3D-WP-09-23 | P4 | 3: BD-320, BD-321, BD-007 | GATE-PARITY-01 and GATE-ENV-01 register lines say Discipline |
| 8 | B3D-WP-09-30 | P4 | 3: BD-310, BD-303, BD-316 | `Section.items: Vec<BriefItem>` |
| 9 | B3D-WP-09-33 | P2 | 3: BD-030, BD-310, BD-141 | §12.4 gains `PortfolioId` and `SaleId` |
| 10 | B3D-WP-09-09 | P4 | 2: BD-301, BD-320 | ADR-SURF-01 says "command tree (a std-only parser; no clap crate in main)" |
| 11 | B3D-WP-09-32 | P4 | 2: BD-310, BD-316 | `BriefDelta` and `SectionDelta` |
| 12 | B3D-WP-09-35 | P4 | 2: BD-311, BD-303 | `ClaimWhy`, `WhyStep`, `TraceNode`, `ClaimTrace` |
| 13 | B3D-WP-09-78 | P4, P5B | 2: BD-108, BD-810 | `data corpus build` joins the §29.7 job list from M1; `--wait 30` |
| 14 | B3D-WP-09-16 | P4 | 1: BD-312 | MCP packing rule stated; declared cluster must equal the computed one |
| 15 | B3D-WP-09-17 | P4 | 1: BD-321 | GATE-ENV-01 (c): expected outcome for each probe kind |
| 16 | B3D-WP-09-68 | P4 | 1: BD-308 | §29.6 example anchor `robot-docs#FFOREST-REF-305` |

## Accepted entries amended or read (none contradicted silently)

- **B3D-WP-07a-51 is amended (09-04).**
  - BD-303 now adds OccurrenceId, MandateId, EffectState, SendOutcome, EffectStateView and MandateView to S0 authz. BD-246 reuses them, and BD-246's done_when shrinks to match.
  - 07a-51 had left MandateView to BD-390 (M2). It is needed at M1 only because the §11.4 Envelope names its type; `mandate` stays null at M1.
  - Why: BD-246 descends from BD-303, so BD-303 cannot wait for it without a cycle.
- **B3D-WP-01b-11's reason sentence is read as a misstatement (09-01).** It says Epistemic "stays an S0 type in fforest-core". Its decision only composes the struct, and §11.4 places it in fforest-claim::envelope_summary. 09-01 follows §11.4 and adds an additive API-listing addendum.
- **B3D-WP-00-28 calls BD-301 "the clap generator".** That was a description, not a decision. Under 09-09, BD-301 generates a std-only command tree; it still declares the `fforest` bin.
- **B3D-WP-00-05 is followed (09-11).** placement.toml is the only built-surface manifest, so the lane's extra manifest.toml is dropped.
- **B3D-WP-01a-05 is followed (09-75).** CERT dispatches only plan certificates, and any other certificate kind is 110. The lane's (6) would have widened this.
- **B3D-WP-03-20 is followed (09-07, -25, -62, -68, -71, -75).** A malformed registry row is 218, 527 is only TOML outside the subset, and 528 is only citation and catalogue mismatches.
- **The accepted commit rows keep confirm false (B3D-WP-05b-18, B3D-WP-08-57).** So BD-300's "commit binds confirm digest" is read as: every execute row, and every row that sets confirm_digest_required, binds `--confirm`. BD-300 is patched to say this (09-07).
- **B3D-WP-00-20's substrate rows keep worlds all four (09-22).** Under the new "empty worlds = unbound" rule they therefore need a bound world. If the lead wants them unbound, set their worlds to [] in BD-018's staged rows; this draft does not change them.
- **B3D-WP-07a-50 is the row pattern used (09-02).** It sets timeout 30 and idempotency "none (read)", and supersedes 01b-05.

## Overrides of the lane's recommendation

| Request | Lane | Chosen | Why |
|---|---|---|---|
| 09-61 | (b) a new P4 code PlanInvalidated | reuse 214 StaleBasis, exit 6 | 214 already means "names superseded dep" with exit 6; a new code adds a §28.14 row and an App. I row with no new meaning |
| 09-79 | (a) a new fforest-ledger projection | read CELL-EVID GateRecord records with the S0 type | BD-270 puts GateMeasurementRecord in S0 fforest-core::assurance, BD-540 imports only verified records, and fforest-ledger's API is frozen at BD-089 |
| 09-42 | (a) the cross-WP edge BD-316 → BD-806 as an exception | (b): BD-529 completes the FS3 digests | BD-806 is neither an exit nor an interface bead; BD-529 reaches both beads |
| 09-37 | (a)+(b)+(c) | (a) only; (c) goes to the lead | (b) conflicts with §28.15, which gives `world open --sim` to BD-246; (c) is a cross-WP non-interface edge |
| 09-14 | (c), with any non-typed token refused 323 | typed parse failures stay 110; 323 is a digest-set match | a typo in a typed slot is a usage error, not untrusted text |
| 09-08 | (a), with xtask calling owner loaders | owner loaders run through cargo test | L-08: xtask imports no forestry crate |
| 09-15 | (a), with a new `next_action_why` field | `why` is a producer constant; admin counts as destructive | no schema field for every WP to fill; the admin rule is stricter |
| 09-25 | (a), with `--dry-run` listed in rows | `--dry-run` derived from `dry_run` | one rule shared with 09-62 (the lane's two recommendations disagreed) |
| 09-18 | (a), an `xtask fuzz-cli` on Philox | a main-closure test `fforest-cli/tests/fuzz_cli.rs` | xtask cannot reach `fforest-core::lift::philox` |
| 09-31 | (a), with `--budget-tokens` and `--tokenizer` flags | no token flag is registered | an unknown flag already gives the required 110 |
| 09-32 | (a), with a `changed` list | added items plus removed item digests | no invented ids for notices and actions |
| 09-35 | (a), with a registry upgrade table | "cheapest" = lowest latency class, then name | avoids a new H.1 registry; claims no cost |
| 09-36 | (a), with a new derive-key context | plain BLAKE3 recorder inputs; FMT-ORALIC-1 OPEN block | both formats already exist |
| 09-38 | (a), with a families registry and Philox order | families in BD-346's roster; BLAKE3-XOF order | no new H.1 registry; xtask has no Philox |
| 09-41 | (a) | BD-529 adds the discovery key | BD-316 cannot reach BD-806 |
| 09-62 | (a), which relaxes non-R2 execute rows at M2 | every execute row keeps `--confirm`; M2 adds the R2 join | stricter, never weaker |
| 09-68 | (a), JSON Schema from Rust types | plan fence text via `xtask gen verbs` | xtask cannot see Rust types, and no schema crate is admitted |
| 09-69 | (a), with `vocabulary.toml` and xtask recommended actions | a const table rendered in robot-docs `examples`; recommended_action null with fix_hint | recommended_action is a CommandRef to a fforest verb |
| 09-70 | (a), with distribution_targets.toml, an anchor-age bound and mirror staleness | the rider from OPEN-SUB-RIDER.md; clock_anchor = unanchored heads; since from evidence | only plan-defined sources; a read verb writes nothing |
| 09-71 | (a), with a sidecar `claim_ceiling_map.toml` | the map lives in the generator source, keyed by row hash | no new H.1 registry |
| 09-73 | (a), with a `fforest job run` verb, a ledger cell and TTY wait = timeout | re-exec with `FFOREST_JOB`; NDJSON job files plus CAS; wait 30 everywhere | no unregistered verb, no new ledger cell, and §29.7's 30 s default holds for 600 s rows |
| 09-75 | (a), with CERT covering FMT-CALCERT-1 and verb = explain | CERT plan only; verb = the target's | B3D-WP-01a-05; dispatch is then byte-identical to the target |
| 09-20 | (a), keeping each shown spelling | one snake_case rule for surface-state enums | the rule covers enums the example does not show |
| 09-13 | (a) | adds LRM, RLM and ALM to the strip set | closes a bidi gap |
| 09-33 | (a) | discovery keys are added by the owners of the discovery verbs (BD-141, BD-529) | rule (vi) forbids dangling keys |

## Undecided: for the lead

1. **The WEDGE producer is not an ancestor of its run bead (09-37 (c)).**
   - BD-346 runs JT-M1-WEDGE, whose first step is `forest regime compare`. That verb is registered by BD-186 (WP-05), and BD-346 does not reach BD-186. It does not reach BD-141 either (landbase load; B3D-WP-10-06).
   - An edge BD-346 → BD-186 is a cross-WP edge to a bead that is neither an exit nor an interface bead, so only the lead can add it. The choices are:
     - name BD-186 (and BD-141) as interface beads in README;
     - add the edge as a recorded exception;
     - move WEDGE's run to a bead under BD-349, which reaches both.
   - Coordinate with B3D-WP-10-02 and B3D-WP-10-06.
2. **The M0 `fforest` binary.**
   - B3D-WP-00-28 has BD-301 (WP-09, M1) declare the `fforest` bin, and the M0 exit BD-330 does not reach BD-301.
   - Yet M0 beads run CLI e2e: BD-070's `e2e/ledger.sh`, and BD-108's M0 data leaves through fforest-cli (B3D-WP-03-40).
   - The lead should rule how M0 rows dispatch before BD-301. This lies outside the WP-09 requests, and 09-78 says only "through its M0 path".
3. **"role binding" in §0.5 (09-08).** It is read as each H.1 row's "Generated or checked" consumer being cited in its owner section, checked both ways. The lead may replace this reading.
4. **Batches that touch the same text or fields.**
   - B3D-WP-11a-81 adds `schedule yield` to the same §29.7 job-list line this batch edits. Apply WP-09 first, or rebase its old text on the new line.
   - B3D-WP-12-22, B3D-WP-11a-45, 11b-15, 11b-30, 11b-31, 14-10 and 15a-17 write verb rows. They should use the new optional fields and rules:
     - `runs_as` (09-26);
     - `[[verb.arg]] id_kind` (09-05);
     - `worlds = []` for unbound rows (09-22);
     - derived flags are never listed (09-25);
     - the next_action rules (09-15).
   - B3D-WP-12-22 itself is not decided here.

## Owner action

| Item | Request | What the owner decides | Recommendation |
|---|---|---|---|
| GATE-AGENT-01 agent families | B3D-WP-09-38 | Which external agent engines/families (≥ 2 by M3, TARGET) run GATE-AGENT-01, under which accounts and terms, and the spend per run | Before BD-346 freezes its roster, name two families from different vendors that the owner can run under its own accounts, with network isolation per §29.12. The scripted reference agent is a control, not a family. Until named, BD-346's roster lists only the scripted drivers, and the M1 CLI arm cannot be recorded. |

## Application order and coupling

- Apply EDITS in file order. Three pairs depend on each other:
  - 09-06's prose edit then 09-16's, on the same §29.4 sentence;
  - 09-30 then 09-32, on the BriefItem line;
  - 09-35 inserts before `pub enum JobState`.
- The P2 Data edit (09-60) names types that the P4 edits define (09-30, -32, -35, -60). Apply all of them in one batch; check_types is clean only with all of them.
- PATCHES:
  - BD-303's done_when patch (799 chars) carries 09-04 and 09-60.
  - BD-246's patch shrinks a field already over 800 chars.
  - Every other patched done_when stays under 800.
  - Detail that does not fit, such as BD-329, BD-310 and BD-052, goes through ROUTE only.
- The apply tool will name the patch file `patches_R9_zB3D_x019_WP-09.tsv` if no other batch lands first.

## Bead changes outside WP-09 (routes; no new cross-WP edge)

- **WP-00:** BD-006, BD-007, BD-008, BD-018.
- **WP-01:** BD-030, BD-040, BD-052.
- **WP-02:** BD-070.
- **WP-03:** BD-092, BD-108, BD-117.
- **WP-04:** BD-141.
- **WP-05:** BD-186.
- **WP-06:** BD-190.
- **WP-07:** BD-230, BD-245, BD-246.
- **WP-08:** BD-770.
- **WP-10:** BD-346, BD-349.
- **WP-11:** BD-370.
- **WP-12:** BD-390, BD-391, BD-404, BD-405.
- **WP-15:** BD-496.
- **WP-16:** BD-529.

The only edge added is the intra-WP edge BD-311 depends+ BD-310 (claim discovery through `brief stand`). Every bead that needs a WP-09 type or rule already descends from the bead that provides it (checked on beads.tsv): BD-246 → BD-303 and BD-306; BD-404 → BD-306 and BD-397; BD-529 → BD-316 and BD-806; BD-141, BD-186 and BD-245 → BD-310 and BD-811; BD-315 → BD-270 and BD-540; BD-321 → BD-442; BD-349 → every M1 verb bead.

## Verification

- **Scratch copies.** `$BUILD_SSD/tmp/brconv/decider/WP-09/sim_a_base` and `sim_a_wp09` each hold `planning/{plan_parts,beads,tools,repro}` and PLAN_SPINE.md. The 21 edits were applied in the WP-09 copy, and the patches were installed there as `patches_R9_zB3D_x019_WP-09.tsv`.
- **`verify_all.py` on both copies** gives the same result: "2 check(s) not clean", with no new problem.
  - The two failures are both baseline: check_xrefs reports the same 33 D-id rows (only their line numbers shift), and r5_A cannot find the external asupersync directory.
  - In both copies: assemble problems=0, gen_registers problems=0, check_types undefined=0, check_ancestry 0, check_edges 0, check_ownership 0, and every repro and appendix_d check reports drift=0.
  - gen_beads gives 618 beads and 0 cycles in both. Edges go from 2035 to 2036, the one added edge.
- **The patches applied in the WP-09 copy:** the BD-301 title reads "command tree", BD-303 is 799 chars, BD-311's depends include BD-310, and BD-304 has `{ref}`.
- **The apply dry run** `python3 -I planning/tools/apply_b3_batch.py --batch WP-09 --drafts …/DRAFT_WP-09.tsv --edits …/EDITS_WP-09.tsv --patches …/PATCHES_WP-09.tsv` printed `apply_b3_batch: batch=WP-09 edits=21 parts=3 patches=11 register+=59 mode=dry` and exited 0.
