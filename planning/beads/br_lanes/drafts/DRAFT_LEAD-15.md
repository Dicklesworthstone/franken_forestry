# DRAFT LEAD-15: the M0 `fforest` bin, the WEDGE producer, the HumanAct signing verbs

Batch files are in `planning/beads/br_lanes/drafts/`:

- DRAFT_LEAD-15.tsv (3 rows)
- EDITS_LEAD-15.tsv (6 rows)
- PATCHES_LEAD-15.tsv (13 rows)
- ROUTE_LEAD-15.tsv (16 rows)

The dry run on the live tree is clean:
`apply_b3_batch: batch=LEAD-15 edits=6 parts=3 patches=13 register+=3 mode=dry`.

Batch WP-10 was applied while this draft was in progress. B3D-WP-10-06 already added BD-346 → BD-186 and the README
rows for BD-186 and BD-141. This batch therefore adds only the rest:

- BD-346 → BD-141;
- one README row, for BD-301.

The BD-301 row is under "README text" at the end. The lead adds it by hand, together with the patches.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| answered | 0 | |
| bead-only | 1 | B3D-LEAD-15b |
| plan+beads | 2 | B3D-LEAD-15a, B3D-WP-02b-27 |
| Undecided for the lead | 4 | F1–F4 (M1 mechanics left in BD-301), the M0-bin notes N1–N2, five WP-03 beads that run `fforest data`, the HumanAct commit cell |

## plan+beads items, ranked by beads unblocked

| Rank | Request | Parts | Beads it unblocks | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-LEAD-15a | P4, P7_lead | 10: BD-067, BD-070, BD-082, BD-108, BD-110, BD-131, BD-289, BD-840 (their e2e can run the bin at M0); BD-049, BD-051 (their CLI assertions get a home) | §27.19 drops "from M1 (BD-301)"; §40.2 adds the M0 command tree; §40.3 and §41.3 follow |
| 2 | B3D-WP-02b-27 | P2 | 2: BD-070 (two new rows), BD-063 (its routed OPEN-B3 citation closes) | §12.4 gives the two exact `[[verb]]` rows; §12.6 names `ledger act digest` and `ledger act commit` |

## How each direction was checked

Sources:

- the assembled current plan (`$BUILD_SSD/tmp/brconv/decider/LEAD-15/plan_now.md`);
- `planning/beads/beads.tsv`;
- the br descriptions, from `br show --json`, read only.

Verification:

- The scratch copies hold planning/{plan_parts,beads,tools,repro}, PLAN_SPINE.md and MOR_CLAIMS.jsonl, copied
  after batch WP-10 (624 beads).
  - `sim_base3` is the live tree.
  - `sim_l15c` is the live tree plus these EDITS, the PATCHES as a patch file and the BD-301 README row.
  - `sim_l15g` is `sim_l15c` plus the F1/F3/F4 rows below.
- `verify_all.py` was run on all three; see "verify_all results" below.
- check_ownership defines the key (ledger, act) from the §12.6 Verbs bullet. It records BD-070 as the key's
  registering bead (reg.sentence).
- **verify_all results.**

  | Check | sim_base3 (live) | sim_l15c (+LEAD-15) | sim_l15g (+LEAD-15c F1/F3/F4) |
  |---|---|---|---|
  | gen_beads | 2078 edges, 0 cycles, 0 warnings | 2088 edges (+9 BD-301 edges, +BD-346 → BD-141), 0 cycles, 0 warnings | same as sim_l15c |
  | check_types | undefined 0 | undefined 0 | undefined 0 |
  | check_ancestry / check_ownership | 0 / 0 | 0 / 0 | 0 / 0 |
  | check_edges | 2 (cite: BD-526 and BD-527 → BD-437) | the same 2 | the same 2 |
  | check_xrefs | 33 ids | the same 33 | the same 33 |
  | r5_A | cannot find `../asupersync` from a scratch copy | same | same |

  Every remaining problem is already in the base, so neither LEAD-15 nor LEAD-15c adds one. The generated §41.1
  WP-09 row in `va_l15c/plan.md` reads `M0 2 · M1 19 · M4 1`.
- Without the BD-301 README row, gen_beads prints 8 §41.2 warnings: BD-067, BD-070, BD-082, BD-108, BD-110, BD-131,
  BD-289 and BD-840 → BD-301. With the row it prints none, so the README edit has to land with the patches.
  BD-346 → BD-141 needs no new row, because B3D-WP-10-06 already made BD-141 an interface bead.

## B3D-LEAD-15a: the M0 `fforest` bin

**Milestones.**

- With BD-330 → BD-301, only two beads change milestone: BD-300 and BD-301, both from M1 to M0. BD-300 was BD-301's
  only non-M0 ancestor.
- The M0 total goes from 190 to 192.
- The generated §41.1 cell for WP-09 goes from `M1 21 · M4 1` to `M0 2 · M1 19 · M4 1`. assemble_plan computes this
  cell, so no edit is needed. The sim output shows the new row.
- WP-02, WP-03 and WP-08 gain WP-09 in their derived "Depends on" cell. WP-04 and WP-10 already listed it.
- BD-302 and BD-303 stay M1.
- There is no cycle.

**The 13 beads.**

| Bead | Runs the bin in its tests? | Evidence (br description) | Result |
|---|---|---|---|
| BD-049 | CLI-level only | `e2e/apply_card.sh` drives `units_probe` ("the CLI dispatcher is WP-09"); 105/106/109 fix_cmd `fforest units cards --from <m> --to <m>` must resolve | ancestor of BD-301 → re-home |
| BD-051 | CLI-level only | `e2e/claim_read.sh` drives `claim_read_probe`; "resolution is the CLI's job" (110 with fix_cmd `world list`, implicit Real 308) | ancestor of BD-301 → re-home |
| BD-061 | no | `e2e/cas.sh` runs the ledger example `cas_probe` | no edge |
| BD-067 | yes | `e2e/replay.sh`, the `ledger replay` row | depends+ BD-301 |
| BD-070 | yes | `e2e/ledger.sh` | depends+ BD-301 |
| BD-081 | no | `e2e/sealer.sh` drives the toy sealer socket | no edge |
| BD-082 | yes | adds sealed steps to `e2e/replay.sh` | depends+ BD-301 |
| BD-110 | yes | `xtask gate record GATE-DATA-02 -- bash e2e/data_gate02.sh` (`fforest data` steps) | depends+ BD-301 |
| BD-131 | yes | `e2e/landbase_mvc0.sh` (`fforest data` steps) | depends+ BD-301 |
| BD-271 | no | `e2e/testpit.sh` replays through `fforest-core::time`; no verb row | no edge |
| BD-289 | yes | `e2e/wp08_forecast_m0.sh` (M0 forecast leaves) | depends+ BD-301 |
| BD-750 | no | `e2e/admit_probe.sh` runs `xtask admit-probe` | no edge |
| BD-840 | yes | `e2e/bundle.sh`, the `ledger bundle verify` row | depends+ BD-301 |

BD-108 runs the ten `fforest data` leaves (B3D-WP-03-40) and depends+ BD-301.

The direction asks for every edge, so each one is added. These were already implied: BD-110 through BD-108;
BD-131 and BD-289 through BD-070 or BD-108; BD-067, BD-082 and BD-840 through BD-070. No check flags a
redundant edge.

**Where each re-homed assertion went.** Every assertion goes to BD-301's `e2e/verbs_generator.sh`, through a new
step that runs every registered M0 row's `examples` argv through the bin. The step is in BD-301's done_when patch;
the details are in the ROUTE rows. When BD-301 lands, the only registered M0 rows are those of its own ancestors:
BD-018 (substrate), BD-049 (units) and BD-051 (claim).

| From | Assertion | Now in BD-301's e2e step | Stays in the source bead |
|---|---|---|---|
| BD-049 | each 105/106/109 fix_cmd argv `fforest units cards --from <m> --to <m>` runs | parses to the registered leaf; exits 0 on `cardbook_test.json` | registry-level fix_cmd resolution (xtask check-refusals) |
| BD-049 | the units leaves through the CLI | bin output equals `units_probe` output, byte for byte | library functions, `units_probe`, `e2e/apply_card.sh`, `tests/fixtures/units/` |
| BD-049 | `units map --dry-run` | parses as the derived flag; nothing persisted | `units map` dry_run available (row value) |
| BD-051 | no default world when none is bound | a claim row with no world refuses 110 (exit 2) | `check_world`, the NL-10 table |
| BD-051 | Real never resolves implicitly | `FFOREST_WORLD=real:TEN-a` without `--world` refuses 308 | G-WORLD 114 on the library path |
| BD-051 | the claim leaves through the CLI | bin output equals `claim_read_probe` output, byte for byte | guards, `claim_read_probe`, `e2e/claim_read.sh`, `tests/fixtures/claim_read/` |

**WP-09 text that pinned M1.** These are the EDITS rows. Each old string occurs once.

- §27.19 (P4): "…`registries/verbs.toml` from M1 (BD-301), so no verb row is tagged M0." becomes "…(BD-301, from M0),
  and no gym verb row is tagged M0."
- §40.2 (P7): a new deliverable, "The registry-generated `fforest` command tree and help for the M0 verb rows
  (BD-300, BD-301; WP-09)."
- §40.3 (P7): "Generated verbs, the envelope, robot-docs and the GATE-AGENT-01 battery (WP-09)." becomes "The
  envelope, locked verb names, robot-docs topics and the GATE-AGENT-01 battery on the M0 command tree (WP-09)."
- §41.3 (P7): the WP-09 row's consumers become WP-02, WP-03, WP-04, WP-08, WP-10 and WP-12, and the interface reads
  "Generated verbs (the M0 `fforest` command tree, BD-301), envelope, robot-docs". This edit follows from the new
  edges but goes beyond the literal direction, so the lead can drop the row.

### Direction checks that failed: what in BD-301 still needs M1, and the smallest fix for each

The edges themselves pass every check. Four register decisions still give part of BD-301's work to M1 beads, so at
M0 the bin could not behave as accepted. Each item below gives the evidence and the smallest fix. None of the fixes
is in the batch files. All of them are written as an optional follow-on, `B3D-LEAD-15c`.

`sim_l15g` is the live tree plus LEAD-15 plus the F1, F3 and F4 rows. On it the F1, F3 and F4 rows are simulated
and verified: see the verification note at the end of this section.

**F1. The placement manifest is written at M1.**

- Evidence:
  - B3D-WP-00-05 and §31.9 say "written by BD-302's generator", and "the file is required once
    `fforest-cli/src/verbs/` exists".
  - BD-301 creates `fforest-cli/src/verbs/generated/` at M0, so `xtask check-allowlist` would refuse 523 until
    BD-302 (M1) lands.
  - BD-302's done_when says its generator "builds dispatch, help, robot-docs, MCP and the locked-name table only
    from it".
- Fix: BD-301's `xtask gen verbs` writes FMT-VERBPLACE-1. BD-301 already filters published rows by ceiling: its
  description's "Published-row filter" and test `ceiling_m0_vs_m1`. BD-302 builds only the locked-name table, and
  the 322/323 rows, from that file. BD-004, the format's owner, is already a BD-301 ancestor.
  - P5A EDITS:
    - «FMT-VERBPLACE-1 (BD-004; written by BD-302's generator and» → «FMT-VERBPLACE-1 (BD-004; written by BD-301's
      `xtask gen verbs` and»
    - «(FMT-VERBPLACE-1, BD-004; written by BD-302's generator), §30.6 TOML» → «(FMT-VERBPLACE-1, BD-004; written by
      BD-301's xtask gen verbs), §30.6 TOML»
  - PATCHES:
    - BD-302 done_when: «its generator writes the committed FMT-VERBPLACE-1 `fforest-cli/src/verbs/placement.toml`
      and builds dispatch, help, robot-docs, MCP and the locked-name table only from it» → «it builds the
      locked-name table only from BD-301's committed FMT-VERBPLACE-1 `fforest-cli/src/verbs/placement.toml`»
      (654 characters after).
    - BD-301 done_when: «(B3D-LEAD-15a).» → «(B3D-LEAD-15a). It also writes the committed FMT-VERBPLACE-1
      `fforest-cli/src/verbs/placement.toml` and builds dispatch, help and robot-docs data only from it.» (773
      characters after).
  - At M0, a name above the ceiling is an unknown verb (110). It becomes 322 when BD-302 lands at M1. This is the
    same split as -09-22, which gives BD-301 the 110 and 308 world rules and gives BD-302 322 and 323.
  - Amends B3D-WP-00-05 ("BD-302's generator (WP-09) writes the file") and B3D-WP-09-11 ("BD-302 extends the same
    command to write FMT-VERBPLACE-1").

**F2. The adapters for M0 rows are written at M1.**

- Evidence: B3D-WP-09-10 says "BD-329 writes the adapters for rows registered by its own ancestors outside WP-09
  (WP-00, WP-02, WP-03, WP-08)". BD-329 is the M1 WP-09 exit, so the M0 rows of BD-070, BD-108 and BD-289 would have
  no handler at M0.
- Fix (ROUTE only; no plan text names adapters):
  - BD-301 writes the `fforest_cli::handlers::<cluster>::…` adapters for the rows registered by its own ancestors:
    BD-018 (substrate), BD-049 (units) and BD-051 (claim).
  - A registering bead that descends from BD-301 writes its own adapters, which is the rule -09-10 already applies
    to BD-329's descendants. Examples are BD-070 (ledger, including the act rows), BD-067 (replay), BD-840 (bundle
    verify), BD-108 (data) and BD-289 (M0 forecast).
  - BD-329 keeps only the remaining rows: those of its non-WP-09 ancestors that do not descend from BD-301.
  - Amends B3D-WP-09-10.

**F3. The output format is FMT-ENV-1, which is M1.**

- Evidence:
  - B3D-WP-09-09: "Every parse error is produced by generated code as a FMT-ENV-1 110 refusal".
  - B3D-WP-08-58: "WP-09's dispatcher (BD-301) wraps the bytes in FMT-ENV-1 (BD-303)".
  - B3D-WP-03-40: main "wraps the result in FMT-ENV-1".
  - INV-ENV-4: non-TTY stdout is FMT-ENV-1 only.
  - BD-303, the FMT-ENV-1 envelope, is M1. BD-301 cannot depend on it: BD-301 → BD-303 would pull BD-303 to M0,
    against "the rest of WP-09 stays M1".
  - BD-108's done_when already says its M0 leaves "wrap its IngestLeafResult in FMT-ENV-1" without reaching BD-303.
    That conflict exists today; the M0 bin exposes it.
- Fix: follow B3D-LEAD-02, which gave the M0 sealer socket "the P-8 S0 Refusal (BD-040), not FMT-ENV-1, which is
  BD-303's M1 envelope". Under the M0 ceiling, the bin prints the leaf's P-8 payload or the P-8 S0 Refusal. From M1,
  the adapters wrap both in FMT-ENV-1.
  - P2 EDITS: «- **INV-ENV-4.** `--json`/`--ndjson`/non-TTY stdout emits `FMT-ENV-1` only (no ANSI); diagnostics go to
    stderr.» → the same line plus «  Under the M0 ceiling (before BD-303) stdout carries only the leaf's P-8 payload
    or the P-8 S0 Refusal (BD-040).» (113 characters).
  - BD-108's done_when is 1,584 characters, so the 800 rule bars any patch to it. Its fix is a ROUTE row: "at M0 the
    bin prints the IngestLeafResult P-8 line; the FMT-ENV-1 wrap comes with BD-303 at M1". The lead may also want
    to trim BD-108's done_when.
  - Amends -09-09, -08-58 and -03-40 at M0 only.

**F4. The derived read and async flags need M1 beads.**

- Evidence:
  - B3D-WP-09-25 and -09-03 make BD-301 generate `--budget-bytes`, `--fields`, `--limit`, `--cursor` and `--count`.
    BD-303 (M1) owns Page, Cursor, Omitted, clipping and cursor checks.
  - `--wait`, `--async` and `--progress` need BD-810's job contract. B3D-WP-09-78 already says they come "from
    M1".
- Fix: under the M0 ceiling, BD-301 generates these flags:
  - the globals `--json`, `--ndjson`, `--color` and `--world`;
  - `--view` on read and explain rows (§7.6 `claim show --view card|full` is M0);
  - `--dry-run` where dry_run allows it.

  It generates the rest from the M1 ceiling. At M0 an ungenerated flag is 110. A paginated M0 row (`units cards`,
  `claim refclass list`) returns its whole list.
  - P4 EDITS: «  next-page `next_actions`.\n  Re-authorize on resume;» → «  next-page `next_actions`. Under the M0
    ceiling BD-301 generates only `--view` of these; BD-303 adds the rest.\n  Re-authorize on resume;» (111
    characters).
  - Amends -09-25 and -09-03, and agrees with -09-78.

**Other BD-301 outputs that need M1: no bead split, a ceiling split.** The lead asked whether robot-docs or any other
BD-301 output needs M1. The table answers for each output.

| BD-301 output | Needs M1? | Proposed split |
|---|---|---|
| Robot-docs data (the generated table of published rows' doc fields) | No. BD-308 (M1) renders the topics and BD-307 (M1) reads them for `capabilities`; the data itself needs only rows | none |
| Command tree, parser, help body, check-generated, check-verbs | No | none |
| Help footer (§29.5, four lines) | Yes. It names `fforest capabilities --json` (BD-307) and `fforest robot-docs` (BD-308), both M1. **N1** | Under the M0 ceiling, a footer line that names an unpublished row ends with "(from M1)". The help goldens regenerate at the M1 ceiling. |
| The unbound-world 110 and its fix_cmd `fforest world list` (-09-22) | Yes. `world list`, `world show` and `world open` are M1 (BD-307, BD-246). **N2** | Under the M0 ceiling, fix_cmd is null and fix_hint names `--world <id>`. Which ids the M0 bin accepts is not pinned. Recommendation: any well-formed §28.4 id, with the leaf's own G-WORLD check. Or, as -09-22 already offered, set BD-018's substrate rows to `worlds = []`. |
| Placement manifest, adapters, FMT-ENV-1, derived flags | Yes | F1–F4 above |

None of these needs a new bead. Each M1 part already has an M1 owner: BD-302, BD-303, BD-307, BD-308, BD-329 and
BD-810. BD-300 needs nothing at M1. Its checks are xtask-only (-09-08), and its deps are the WP-00 and WP-01 exits.

**Verification of F1, F3 and F4.** The rows are in `scripts/texts_f.py`. In `sim_l15g`, every old string occurs
once and the prose lines are at most 113 characters. The verify_all results are under "verify_all results".

## B3D-LEAD-15b: the WEDGE producer

Batch WP-10 (B3D-WP-10-06, accepted 2026-11-29) did most of this direction while this draft was in progress.

| Direction | Live state after batch WP-10 | This batch |
|---|---|---|
| BD-186 a README interface bead, with a why line | README line 82: "WP-10's wedge journeys (BD-346, BD-347) run these verbs; JT-M1-WEDGE starts with `forest regime compare`" | nothing; the row fits the direction |
| BD-141 a README interface bead, with a why line | README line 81: "WP-10's M1 wedge journeys (BD-346, BD-347) run the Landbase verbs, which land after the WP-04 exit (M0)" | nothing; the row fits the direction |
| BD-346 depends+ BD-186 | in (patches_R9_zB3D_x027_WP-10.tsv) | no patch; a second depends+ would only repeat it |
| BD-346 depends+ BD-141 | missing: -10-06 added BD-347 → BD-141 but not BD-346 → BD-141 | PATCHES row |

Checks, run on the live tree:

- BD-346 now depends on BD-329, BD-342, BD-186 and BD-141. BD-346 is in the ancestry of neither BD-141 nor BD-186, so
  there is no cycle.
- All three beads are M1, and no milestone changes.
- BD-346 already reached BD-202, BD-245, BD-246 and BD-269 (-09-37).
- BD-346 → BD-141 crosses WPs (WP-10 → WP-04), and it is legal because BD-141 is a README interface bead. gen_beads
  prints no warning for it.
- **Consistency with B3D-WP-10-06.** BD-141's README row already names BD-346 as a consumer, so the missing edge
  completes that row. -10-06's BD-347 edges are in, and with them the graph stays acyclic.
- **Consistency with B3D-WP-10-02** (the fs1-thin task and TaskEquivKey). Untouched.
- The WEDGE template names `forest regime compare` (BD-186) directly. BD-141 is needed because the sealed state
  addendum of -09-37 binds the wedge Landbase, as -10-06 says.

## B3D-WP-02b-27: the HumanAct signing verbs (option (a))

The exact rows are in the §12.4 EDITS row, after the `registries/human_keys.toml` fence. §12.6's Verbs bullet names
both verbs with "(M0".

| Field | `ledger act digest` | `ledger act commit` |
|---|---|---|
| kind | read | commit |
| worlds | `[]`: runs unbound, since the signed bytes name no world (-09-22) | all four; Real refuses 325 until OPEN-AUTH-1 |
| runs_as | `[]` | `[]`: the verified Human signature carries the authority (see Choices) |
| input / output schema | `ledger.act.body.v1` / `ledger.act.digest.v1` {signing_bytes} | `ledger.act.body.v1` / `ledger.act.commit.v1` {act: HumanActId, head: CommittedHead} |
| refusals → exits | 110 → 0, 2 | 110, 217, 218, 238, 245, 247, 325 → 0, 2, 5, 6, 7, 8 (-09-07) |
| idempotency, dry_run, confirm | "none (read)", n/a, false | principal+inputs, available (verifies, appends nothing), false (-05b-18) |
| args | `--body` | `--body`, `--sig`; no id_kind, so no id_discovery (-09-05); grant_flag false |
| derived flags listed | none (-09-25) | none; `--dry-run` and `--world` are derived |
| next_action | `fforest ledger act digest --body {body}` | `fforest ledger act commit --body {body} --sig {sig}` (own verb; destructive because commit; -09-15) |
| MCP | profile ops, cluster `ledger.read.1` | `[verb.mcp.excluded] reason = "human signature act"` (-09-16) |
| shared | cluster ledger, milestone M0, fast_sync, 30 s (B3D-WP-02a-15) | same |

- The body is the P-8 {actor, key, scope, subject, effective, act}: the HumanAct fields without `sig`. digest prints
  `FMT-LEDGER-1/humanact` ‖ NUL ‖ the P-8 bytes of {scope, subject, effective, act}. commit rebuilds those bytes from
  the same file.
- **MCP repack (-09-16).** BD-070's MCP-visible rows become 8, because anchor (admin) and act commit are excluded.
  No sub-noun has 7 or more leaves, so all 8 pack into `ledger`. That bucket is too big, so it splits by kind: all 8
  are reads. The 8 reads are then cut by name into blocks of 7:
  - `ledger.read.1`: act digest, bundle verify, cas get, cas verify, cert show, head and replay;
  - `ledger.read.2`: verify.

  B3D-WP-02a-15 never pinned these clusters, so the ROUTE row gives them.
- **BD-070's done_when** is 790 characters after the two substring patches. It names both rows, the BD-063 check
  (247; Real 325) and an e2e that runs through the bin.
- **Milestone.** The lane asked for the verbs "at M1". They are M0 because BD-070's rows are M0. Tagging them M1 under
  an M0 registering bead would trip check_ownership verb.early. The verifier (BD-063) is already M0.
- **Line length.** The commit row's `refusals` line is 144 characters, inside a fence. The plan has 86 fence lines
  over 118 characters. The §30.6 subset lists "multiline … → 527", so I did not wrap the array.

## Accepted entries checked for consistency

- **B3D-WP-00-28** (BD-301 declares the `fforest` bin). Consistent, and the M0 move closes a gap: the M0 allowlist
  already named `fforest-cli/fforest`, but its declaring bead was M1.
- **B3D-WP-03-40** (the data leaves run `fforest-ingest` through fforest-runtime). Unchanged, except for its
  FMT-ENV-1 wrap at M0 (F3).
- **B3D-WP-09-08** (BD-300's xtask checks). Consistent: nothing at M1.
- **B3D-WP-09-09** (std-only parser). Consistent, except for "FMT-ENV-1 110" at M0 (F3).
- **B3D-WP-09-25** (derived flags). Consistent, except that the read flags need a ceiling rule (F4).
- **B3D-WP-09-78** (no `--wait` or `--async` at M0). Consistent. "BD-301 generates from M1" now reads "under the M1
  ceiling".
- **B3D-WP-09-22** (world binding). Consistent. The fix_cmd at M0 is N2.
- **B3D-WP-08-58** ("WP-08 has no edge to WP-09"). Contradicted by the directed edge BD-289 → BD-301. That edge is
  now WP-08's only direct edge to WP-09, and it goes to an interface bead. The ROUTE row for BD-289 records the
  amendment. The FMT-ENV-1 wrap is F3.
- **B3D-WP-09-10, -09-11 and -00-05.** Amended only if F1 and F2 are accepted.
- **B3D-WP-10-02 and -10-06** (applied during this draft). Consistent: see 15b. 15b drops the edge and the README
  rows that -10-06 already added.
- **B3D-WP-02b-26 and -02a-15.** Followed for the signature bytes, the verifier and the row pattern.

## Overrides of the lane's recommendation

None. B3D-WP-02b-27 takes option (a), as the lane recommended and the lead directed.

Choices I made inside the direction, which the lead may flip:

- act commit's `runs_as = []`. With `["human"]`, next_action would require Human (-09-15), and an agent could not
  relay a signed act.
- The MCP profile `ops` for act digest. It is the §29.9 default; BD-070's other ledger reads take the same profile.
- Rows M0 rather than the lane's "at M1".

## Undecided: for the lead

1. **F1–F4, N1 and N2** (above). These are the parts of BD-301 that still assume M1. Each has an exact smallest fix,
   proposed as B3D-LEAD-15c. Without them the M0 bin has these gaps:
   - no placement file (523);
   - no handlers for the WP-02, WP-03 and WP-08 rows;
   - no defined output format;
   - flags that do nothing.
2. **Five more WP-03 beads run `fforest data` in their e2e.** The direction's rule covers them:

   | Bead | e2e | `fforest data` step |
   |---|---|---|
   | BD-097 | `e2e/data_quarantine.sh` | `data quarantine` |
   | BD-100 | `e2e/data_fiadb_evalid.sh` | `data corpus audit --check-evalid` |
   | BD-105 | `e2e/data_mill_universe.sh` | `data mirror` |
   | BD-106 | `e2e/data_oracle_licence.sh` | step 4, `data license-check`, which logs "verb missing" until BD-108 |
   | BD-107 | `e2e/data_corpus_mvc0.sh` | `data corpus build` and `corpus audit` |

   - Those leaves are registered by BD-108. BD-097, BD-100, BD-105 and BD-107 are BD-108 ancestors, so they cannot
     depend on it (a cycle). An edge to BD-301 alone would not make their steps runnable, so I added none.
   - Recommendation: re-home those steps to BD-108's e2e, keeping the fixtures. This is ROUTE only, as for BD-049
     and BD-051.
   - For BD-106, which is not a BD-108 ancestor, the alternative is one in-WP edge, BD-106 → BD-108, which then
     reaches BD-301.
3. **The cell `ledger act commit` appends to is not pinned.** B3D-WP-08-59 puts the HumanAct and the
   Investigation(Closed) record in one witnessed CELL-FCST batch, and the directed argv has no cell.
   - Options:
     - (a) a required `--cell C` on act commit, using the BD-070 `--cell C` convention. The close then cites the
       committed HumanActId, inside the same witnessed batch.
     - (b) BD-070 derives the cell from the body's `act` through a fixed table.
     - (c) a new cell for human acts.
   - Recommendation: (a). It changes the directed argv, so it is the lead's call.
4. **WP-level mutual dependence.** WP-02, WP-03, WP-04 and WP-08 now depend on WP-09, and WP-09 depends on them. The
   bead graph stays acyclic, and they meet only at BD-301, which §41.2 allows. No check flags this. The lead may
   want a line about it in §41.2.

## Application order and coupling

- The BD-301 README row lands with PATCHES_LEAD-15. Without it gen_beads prints 8 §41.2 warnings (shown above).
- EDITS are independent, and each old string occurs once in the live parts.
  - The §12.4 edit's old string spans the end of the human_keys fence and the start of the `KernelCtl` paragraph.
  - The §12.6 edit's old string spans the end of the Verbs bullet.
- Patch order inside the file:
  1. BD-301's done_when patch;
  2. BD-070's two substring patches, (rows list) then (commit and e2e).

  Each old string occurs once in the live done_when.
- If B3D-LEAD-15c is accepted, it applies after LEAD-15, because its BD-301 old string, «(B3D-LEAD-15a).», exists
  only after LEAD-15.
- Other drafters writing ledger or WP-09 rows should use the repacked `ledger.read.1/.2` clusters and the M0 ceiling
  rules.

## README text (the lead edits README.md by hand)

In `planning/beads/README.md`, under "## Named interface beads", append this row as the last row of the table. The
current last row is BD-179.

```
| BD-301 | §29.3 ADR-SURF-01 generator: the `fforest` command tree, help and robot-docs data from `registries/verbs.toml` (M0) | M0 verb rows dispatch through the generated bin: the M0 e2e of BD-067, BD-070, BD-082, BD-108, BD-110, BD-131, BD-289 and BD-840 run it, long before the WP-09 exit (M1) (B3D-LEAD-15a) |
```

BD-186 (line 82) and BD-141 (line 81) are already in the table, added by B3D-WP-10-06. Their why lines already name
BD-346. No change is proposed for them.

## Scratch

Everything is under `$BUILD_SSD/tmp/brconv/decider/LEAD-15/`.

- `scripts/`:
  - `texts.py`, the batch text;
  - `texts_f.py`, the F1, F3 and F4 rows;
  - `write_batch.py`, `sim_apply.py`, `sim_apply_f.py` and `runva.py`;
  - `g.py` and `a1.py`–`a7.py`, the graph checks.
- The current sims: `sim_base3`, `sim_l15c` and `sim_l15g`, all copied after batch WP-10. The verify outputs are
  `va_base3.txt`, `va_l15c.txt` and `va_l15g.txt`.
- Superseded sims, from before WP-10 landed: `sim_base2`, `sim_l15b`, `sim_l15f` and `sim_l15`. They gave the same
  LEAD-15 deltas.
- `noreadme2/`: the gen_beads warning run with the live README but without the BD-301 row.
