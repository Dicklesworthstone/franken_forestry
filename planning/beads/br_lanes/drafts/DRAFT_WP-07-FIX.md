# B3 batch WP-07-FIX (WP-07 verify_all fixes)

9 rows (5 bead-only, 4 plan+beads), 7 edits, 12 patches, 19 routes. Apply files: EDITS/PATCHES/ROUTE_WP-07-FIX.tsv.

New requests: B3D-WP-07a-85, B3D-WP-07a-86, B3D-WP-07a-87. These are unstated details, not invented. They are in `drafts/REQUESTS_WP-07-FIX.tsv`, in the lane-TSV columns, ready to append to `B3_DECISIONS_WP-07a.tsv`. This drafter writes only `drafts/`.

Lead rulings carried in (lead message, 2026-11-29):
- 07b-13 and 07b-16 go to the owner.
- 07a-49, 07a-75 and 07b-07 are accepted as written.
- 07a-49's open RiskPreference home is proposed here as B3D-WP-07a-84.

Cites are `plan_now:N` in the live assembly after WP-04-FIX and WP-04-G (15,372 lines).

| verify_all finding (verify_wp07) | Row |
|---|---|
| r6_P3AC R7-P3A-PROBE: BD-242 done_when 1,221 > 800 | B3D-WP-07a-76 |
| check_types: ChannelId, TierActionKind (§27.4), TraceEntry (§27.5) | B3D-WP-07a-77 |
| FMT-GYMTRACE-1 schema and owner | B3D-WP-07a-77 |
| check_edges cite: BD-600 → BD-220 | B3D-WP-07a-78 |
| check_edges layer: BD-246 uses FMT-EFFECT-1 (BD-390 title) | B3D-WP-07a-79 |
| known_answers.toml schema and owner | B3D-WP-07a-80 |
| detectors.toml owner | B3D-WP-07a-81 |
| planted.toml schema and owner | B3D-WP-07a-82 |
| verb.early: decision card, decision inspect (BD-220 M1) | B3D-WP-07a-83 |
| 07a-49 follow-up: one RiskPreference home | B3D-WP-07a-84 |

## B3D-WP-07a-76 (bead-only)

BD-242's done_when goes back under the 800-character cap, and nothing is dropped:
- Three B3D-WP-07a-45/-46 insertions leave the done_when: the freeze timing and the detector statistic (-45), and the confirmation and smoke-run dispositions with the SealedDetail rule (-46).
- They move verbatim into BD-242's 'Added by B3' acceptance items through three ROUTE rows.
- The done_when keeps the four invariance rows of FMT-DETECTOR-1 and every pre-batch clause. That includes R7 P3A-PROBE's ValidityEdge and DataLineageMonoculture thresholds.

Reason: r6_P3AC_checks.py R7-P3A-PROBE requires the ten touched beads' done_when ≤ 800 characters, and BD-242's was 1,221 after batch WP-07 (verify_wp07). The register keeps B3D-WP-07a-45/-46 unchanged, and the apply pass folds ROUTE rows into 'Added by B3', so the detail stays on the bead.

Beads: BD-242: done_when shortened (lead_patches done_when); the B3D-WP-07a-45/-46 detail moves to its Added by B3 items (routed)

Patches: BD-242 done_when; BD-242 done_when; BD-242 done_when.

## B3D-WP-07a-77 (plan+beads)

Defines the three names, each from its accepted decision only (edits below):
- In the §27.4 block, beside Node, which uses ChannelId and TierActionKind:
  - `ChannelId(pub String)`, `AccessClass { Actor, CriticOnly, EvaluationOnly }` and `Channel { id, claim: ClaimRef, access }` (B3D-WP-07a-16);
  - `TierActionKind { Stand, Sell, Reserve, Measure, Abstain }`, the discriminant of TierAction (B3D-WP-07a-15, -22).
- A new §27.5 fenced block holds the FMT-GYMTRACE-1 schema:
  - `TraceEntry` with B3D-WP-07a-21's eight variants;
  - `ActionLogged` and `CheckKind` (B3D-WP-07a-15);
  - `TierAction` with B3D-WP-07a-15's five variants;
  - `GymObligation`, `GymObligationState` and the obligation id rule (B3D-WP-07a-19).
- Field types left unstated by those decisions are taken from the plan's own fields: epoch is StepView's DecisionEpoch, Delivered's channel and claim are Channel's ChannelId and ClaimRef, Settled.at is ForestTime, and stand(s) are StandId, the plan's one stand id.
- The F-14/F-15 prose no longer reads as if §12 defined TraceEntry: the trace chains 'the §12 bytes of each TraceEntry'.
- BD-233's title names FMT-GYMTRACE-1, so it owns the format.
- Not decided here: Checkpoint's world_state and controller_state have no stated type, so Checkpoint stays in prose. That is request B3D-WP-07a-87.
(Plan: 2 edits in P4.md; all are in EDITS, applied in file order.)

Reason: check_types (verify_wp07/types.md) found ChannelId and TierActionKind used in the §27.4 Node enum (plan_now:8423-8425), and TraceEntry in §27.5 (plan_now:8576), all three undefined. check_ownership found FMT-GYMTRACE-1 with prose only and no owner title. B3D-WP-07a-21 makes BD-233 the bead that builds TraceEntry and the chain.

Beads: BD-233: title names FMT-GYMTRACE-1 (lead_patches title); BD-230: builds ChannelId, AccessClass, Channel and TierActionKind as now defined (routed, no text change); BD-231: builds TierAction, ActionLogged and CheckKind as now defined (routed, no text change)

Patches: BD-233 title.

Requests (unstated, not invented):

- B3D-WP-07a-87: B3D-WP-07a-21 lists FMT-GYMTRACE-1/checkpoint `Checkpoint { version, epoch, world_state, controller_state, pending_reservations, open_obligations, trace_root }` without types. The plan implies version u16, epoch DecisionEpoch, pending_reservations Vec<ReservationId> and open_obligations Vec<ObligationRef> (StepView), and trace_root Digest32. world_state and controller_state are unstated, so Checkpoint is not yet fenced. What are they: inline §12 bytes, or FMT-CAS-1 digests of a world-state object and of the controller's state (a BoundedState's Vec<Scalar> for interpreter policies; native baselines?)? Recommended (a).

## B3D-WP-07a-78 (bead-only)

Route the cite through an exit:
- `BD-220 depends+ BD-330`. BD-330 is the M0-freeze exit (README, WP-10 row), and BD-600 is already one of its dependencies.
- BD-220 needs the edge in its own right:
  - Its DecisionCard carries `track: Track` (its done_when names Track), and Track is BD-600's S0 enum.
  - BD-220 had Track through BD-210 → BD-349 → BD-330 → BD-600 until B3D-WP-07a-49 dropped BD-210.
- Through BD-330, BD-600 becomes an ancestor of BD-220. Its 'Slice cards reuse the §26 decision card (BD-220)' is then a cite of a descendant, and its text stays unchanged.

Reason: check_edges (verify_wp07/edges.md) found BD-600's done_when citing BD-220, which is neither its ancestor nor its descendant. DecisionCard has a `track: Track` field (plan_now:7951, plan_now:8051), and Track is fforest-core::claim S0 (plan_now:12884), built by BD-600. A cross-WP need for a non-interface bead goes through an exit. BD-619, WP-18's exit, descends from BD-220 and would make a cycle; BD-330 does not.

Beads: BD-220 depends+ BD-330

Patches: BD-220 depends+ BD-330.

## B3D-WP-07a-79 (bead-only)

FMT-EFFECT-1's owning title moves to the bead that builds it:
- BD-246's title gains 'FMT-EFFECT-1' after 'fforest-core::authz M1 subset'. BD-246 builds PreparedEffect (FMT-EFFECT-1) in S0 (B3D-WP-07a-51).
- BD-390's title drops '; FMT-EFFECT-1 from BD-246'.
- BD-390's done_when keeps 'consume BD-246's M1 authz subset (… FMT-EFFECT-1 …)'. Its consumer descends from the new owner through BD-269.

Reason: check_edges' layer check (verify_wp07/edges.md) found BD-246 (S0, from its title's fforest-core) using FMT-EFFECT-1, which the title-owner index gave to BD-390 (K0 fforest-authz). B3D-WP-07a-51 makes BD-246 the producer and BD-390 the consumer (plan_now:9503).

Beads: BD-246: title names FMT-EFFECT-1 (lead_patches title); BD-390 (WP-12): title drops FMT-EFFECT-1 (lead_patches title)

Patches: BD-246 title; BD-390 title.

## B3D-WP-07a-80 (plan+beads)

FMT-KA-1 `registries/known_answers.toml` gets a fenced TOML schema in §27.12, and an owner title:
- The schema has one `[[fixture]]` row with B3D-WP-07a-03's keys, values and comments: id, revision, kind, source, derivation, scorer, owner, reviewer, fixture, sha256, consumers and optional supersedes.
- `scope` has no stated spelling, so it is commented out and filed as B3D-WP-07a-85.
- BD-732's title names FMT-KA-1 `registries/known_answers.toml`. BD-732 freezes the manifest (B3D-WP-07a-03; App. H.1 row).
- The one done_when user, BD-882, already depends on BD-732 (B3D-WP-07b-11).
(Plan: 1 edit in P4.md; all are in EDITS, applied in file order.)

Reason: check_ownership (verify_wp07/ownership.md): registries/known_answers.toml had only the prose `[[fixture]]` list (plan_now:8903-8907) and no owner title. The App. H.1 row names BD-732 (plan_now:14871).

Beads: BD-732: title names FMT-KA-1 and registries/known_answers.toml (lead_patches title); BD-243: loads the schema now fenced (routed, no text change)

Patches: BD-732 title.

Requests (unstated, not invented):

- B3D-WP-07a-85: B3D-WP-07a-03 lists a `scope` key for every registries/known_answers.toml [[fixture]] row but gives neither its meaning nor its spelling, so the §27.12 schema (B3D-WP-07a-80) shows it commented out. Is it a claim-scope string (e.g. `sim:analog-sabinepine-01`), a gate id, or free text, and is it required on every kind? Recommended (a).

## B3D-WP-07a-81 (bead-only)

BD-242's title names FMT-DETECTOR-1 `registries/detectors.toml`. BD-242 owns and freezes the registry (B3D-WP-07a-45; App. H.1 row). The schema is already fenced, so only the owner title was missing.

Reason: check_ownership (verify_wp07/ownership.md): no bead title named FMT-DETECTOR-1 or detectors.toml. The §27.11 prose and App. H.1 name BD-242 (plan_now:8859-8862, plan_now:14873).

Beads: BD-242: title names FMT-DETECTOR-1 and registries/detectors.toml (lead_patches title)

Patches: BD-242 title.

## B3D-WP-07a-82 (plan+beads)

FMT-PLANTED-1 `registries/planted.toml` gets a fenced TOML schema in §27.13, and an owner title:
- The schema has one `[[planted]]` row with B3D-WP-07a-48's ten keys. Each comment gives its stated value set: kind px | nc | foil, class statistical | mechanism, and milestone M1…M4 (FOIL-7 M3).
- The decision gives no spelling for revision, input_sha256's encoding, expected, tolerance or seeds. Those keys are commented out (input_sha256 is shown only as a string) and filed as B3D-WP-07a-86.
- BD-244's title names FMT-PLANTED-1 `registries/planted.toml`. BD-244 owns and freezes it (B3D-WP-07a-48; App. H.1 row).
(Plan: 1 edit in P4.md; all are in EDITS, applied in file order.)

Reason: check_ownership (verify_wp07/ownership.md): registries/planted.toml had only the prose `[[planted]]` list (plan_now:8945-8948) and no owner title. The App. H.1 row names BD-244 (plan_now:14888).

Beads: BD-244: title names FMT-PLANTED-1 and registries/planted.toml (lead_patches title)

Patches: BD-244 title.

Requests (unstated, not invented):

- B3D-WP-07a-86: B3D-WP-07a-48 names the registries/planted.toml keys but not how several values are spelled. (1) revision: u32 from 1, as FMT-KA-1? (2) input_sha256: lowercase hex? (3) expected: a §30.6 value, a fixture path or a digest? (4) tolerance: a decimal string compared as an exact rational, or a float? (5) seeds: twenty u64 integers or strings? The §27.13 schema (B3D-WP-07a-82) shows these commented out. Recommended (a).

## B3D-WP-07a-83 (bead-only)

The registering bead becomes an M2 bead. The verbs keep §26.11's M2 tag, as B3D-WP-07a-49 kept it:
- BD-221 registers `fforest decision card build|list` and `fforest decision inspect`, which logs stability, regret and ValueBridge, beside the `fforest decision voi` row it already registers.
- BD-221 is the M2 '§26.11 DecisionCard front end' bead, and it depends on BD-220 and BD-210.
- BD-220 (M1) keeps the DecisionCard types the verbs read. Its registration sentence becomes a pointer to BD-221, a descendant.

Reason: check_ownership verb.early (verify_wp07/ownership.md): BD-220 is M1 after B3D-WP-07a-49, but §26.11 tags `decision card build|list` and `decision inspect` M2 (plan_now:8210-8212). B3D-WP-07a-49 kept the verb rows at M2, so the bead moves, not the tag.

Beads: BD-220: registration sentence moves out (lead_patches done_when); BD-221: registers card build|list and inspect (lead_patches done_when)

Patches: BD-220 done_when; BD-221 done_when.

## B3D-WP-07a-84 (plan+beads)

RiskPreference's one home is S0 `fforest-core::data_contract`:
- The enum moves unchanged from §27.9 into §20.8's S0 'objective and risk wire DTOs' block, after CvarLimit. §27.9 keeps a one-line pointer.
- BD-700 builds it. Its done_when already covers 'the §20.8 S0 objective and risk DTOs' and is not patched; it is already 1,631 characters.
- DecisionCard and TailField (K2 `fforest-market::value`, M1) read it from S0, as do TaskContract (K4 gym) and fforest-value after M2.
- BD-220 and BD-230 already descend from BD-700 through BD-059, so no edge is added.
- BD-230 round-trips RiskPreference inside TaskContract but no longer defines it.
(Plan: 3 edits in P3B.md, P4.md; all are in EDITS, applied in file order.)

Reason: §27.9 defines RiskPreference in the K4 gym (plan_now:8757), yet K2 DecisionCard and TailField embed it at M1 (plan_now:8057, plan_now:8080-8082), and §31.5 lets K2 depend on K1, K0, S0 and earlier K2 only (plan_now:10939). Its fields are S0 (WeightsDigest and Digest32). §1.4 makes it a registered owner input shared by the value and gym paths (plan_now:171), the same role ValueBridge plays in BD-700's S0 block (plan_now:6172-6178). A K2 home would move with value to K4 at M2.

Beads: BD-700 (WP-01): builds RiskPreference in its §20.8 S0 block (routed; done_when unchanged); BD-230: embeds the S0 type and no longer defines it (routed); BD-220 (WP-06): DecisionCard and TailField read the S0 type (routed)

## Results after the patches

| Bead | done_when chars before → after | Title after |
|---|---|---|
| BD-220 | 820 → 723 | §26.4, §26.8 DecisionCard types (FMT-DECCARD-1), the two tiers, PricingMode and the frozen slate (ADR-DEC-01…04, ADR-DEC-09) |
| BD-221 | 687 → 795 | §14.7 `VoiEstimate` engine and its §26.11 DecisionCard front end, and bitemporal replay |
| BD-233 | unchanged | §27.5 F-10..F-15: elapsed-year discounting, mass balance, obligations, same-date order, keyed draws, env trace and checkpoint (FMT-GYMTRACE-1) |
| BD-242 | 1221 → 778 | §27.11 detectors (FMT-DETECTOR-1 `registries/detectors.toml`) and validity-box tripwire (IW-06; P03-C18) |
| BD-244 | unchanged | §27.13 planted PX-01…21, NC-1/NC-2 and FOIL-1…11 (FMT-PLANTED-1 `registries/planted.toml`) |
| BD-246 | unchanged | §28.4 Sim world, harness outbox and authority-load scoring (fforest-core::authz M1 subset, FMT-EFFECT-1) |
| BD-390 | unchanged | §28.6 fforest-authz crate unlock and authority types (FMT-ACLASS-1, FMT-MANDATE-1, FMT-RESERVE-1) |
| BD-732 | unchanged | §27.12 freeze independent known answers before implementation (FMT-KA-1 `registries/known_answers.toml`) |

No new done_when is over 800 characters. The only new edge, BD-220 → BD-330, goes to an exit, and the patched graph has no cycle.

## Verification

- `apply_b3_batch.py --batch WP-07-FIX` dry run prints `edits=7 parts=2 patches=12 register+=9 mode=dry`.
- The scratch copy is `$BUILD_SSD/tmp/brconv/decider/WP-07-FIX/mirror_fix_*`. It holds planning/ with these EDITS applied and PATCHES installed as the next `patches_R9_zB3D_x<seq>` file. verify_all prints `VERIFY: clean`, including:
  - check_types undefined=0;
  - check_ancestry, check_edges and check_ownership candidates=0;
  - r6_P3AC drift=0;
  - gen_beads 0 cycles, 0 warnings.
- One check was skipped in the copy: `r5_A_checks.py` runs `git -C ../asupersync`, and this drafter does not run git. It reads sibling-repo licence pins, which this batch does not touch.

## Notes for the lead

- Batch WP-07 pushed 22 done_when fields over 800 characters. Only BD-242 is enforced (R7-P3A-PROBE).
  - This batch brings BD-242 and BD-220 back under the cap.
  - The other 20 are assemble's existing size warning, not failures: BD-066, 234, 235, 236, 237, 238, 239, 240, 241, 244, 245, 246, 247, 248, 250, 251, 252, 259, 732 and 882.
  - They can be moved to 'Added by B3' the same way (07a-76) if you want them under the cap.
- The ARMS line in `assemble_plan.py` is already repaired in the live tree. Before your 12:13 fix, its comment hid the KILL-GYM-1 entry.

