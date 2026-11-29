# B3 apply pass: lane WP-00 (BD-001 to BD-029, BD-626, BD-627)

Run on 2026-11-29, following `MO_B3_APPLY.md` with <LANE> = WP-00. The work was split two ways:
- the lane agent applied BD-001 to BD-015;
- one forked sub-agent applied BD-016 to BD-029, BD-626 and BD-627.

Scratch work is in `$BUILD_SSD/tmp/brconv/b3/WP-00/apply/`. It holds:
- `route*.tsv`;
- the `before/`, `after1/` and `fork_after/` br snapshots;
- `work/` copies and the `p_BD-*.py` patch scripts;
- `apply.py`, `apply_log.jsonl`, `final_verify.py` and `final_state.json`.

**Inputs**
- `python3 -I planning/tools/b3_route.py --lane WP-00` was run three times, routing 116 rows, then 120, then 123.
  - 120 added BD-005 08-16 and 08-94, BD-007 08-02, and BD-021 08-03.
  - 123 added BD-006 07a-03 and 07a-13, and BD-013 02b-26.
  - Every row is applied.
- `planning/beads/B3_DECISIONS.md`: the entry for every routed id and every id a bead cited.
- B3D-LEAD-09 (4) is the re-ruling of B3D-WP-02b-11. It governs where older "seed every §36 gate at commit 1" rows
  differ: 02b-11, 00-13, 03-51 and 00-14's parenthesis.
- The current plan was assembled with `planning/tools/assemble_plan.py`. Provenance lines carry the sha256 of the
  assembly each bead used:
  - `794c52c0…3802` for the first beads;
  - `2430cc5b…7bbf` for most;
  - `9e5f6252…d042` for the last pass on BD-006 and BD-013.
- The `plan_final.md` sha256 line is kept in every Provenance.

**Method**
- Each bead was rebuilt from br's current text. `apply.py` refuses to write if br changed after the snapshot a bead
  was based on, and that guard caught the lead's mid-pass BD-005 done_when patch.
- Every decided request a bead cites, and every route row, has a `LEAD DECISION <id>:` bullet with exact content in
  Pinned specifics.
- Scope, Interfaces, Tests and the "Added acceptance (B3)" items were updated to match.
- Each decided refusal code has a named test, and each hook has a signature and an implementer.
- The br acceptance is the `beads.tsv` done_when verbatim, followed by the Added block. The description quotes the
  same text.
- Owner actions are "Owner input required before …" items in Considerations.
- After the pass, `final_verify.py` checked all 31 beads in br and found 0 problems. It checked:
  - the nine headings in order;
  - 1.5–40 KB size;
  - the done_when prefix;
  - no OPEN-B3 left;
  - no `open-b3` label;
  - a LEAD DECISION line for every route id.
- A test-name diff against the pre-pass text shows the missing names are renames under a decision, not drops. Examples:
  - BD-006 `block_157_question` became `block_157_in_p3a`;
  - BD-021 `fixed_order_recorded` became `step_order_matches_31_10`.
- `br sync --flush-only --json` succeeded: 639 issues, `errors: []`.
- `br_check --phase B3` (`$BUILD_SSD/tmp/brconv/b3/WP-00/check_apply.md`) reports 244 problems, and no row
  names a WP-00 bead or br id.

## Per bead

Every route row is applied. No OPEN-B3 line remains, because every cited request has a register entry, and
`open-b3` is off all 31 beads.

| Bead | br id | Requests folded (LEAD DECISION lines) | Route rows applied | OPEN-B3 left | Labels | Bytes | By |
|---|---|---|---|---|---|---|---|
| BD-001 | ff-bd-001-q5k | WP-00-01, WP-00-28, WP-00-29 | 2 | none | b3, m0, wp-00 | 17478 | lane |
| BD-002 | ff-bd-002-xdy | WP-00-02, WP-00-10, WP-03-40 | 2 | none | b3, m0, wp-00 | 14027 | lane |
| BD-003 | ff-bd-003-2hl | WP-00-03, WP-00-06, WP-00-10 | 2 | none | b3, m0, wp-00 | 15910 | lane |
| BD-004 | ff-bd-004-iz4 | WP-00-03, WP-00-04, WP-00-05, WP-00-10, WP-00-14, WP-00-16, WP-00-28, WP-00-42, WP-03-40 | 9 | none | b3, m0, wp-00 | 30631 | lane |
| BD-005 | ff-bd-005-3ji | WP-00-10, WP-00-30, WP-00-40, WP-08-16, WP-08-94 | 4 | none | b3, m0, wp-00 | 22782 | lane |
| BD-006 | ff-bd-006-3px | WP-00-07, WP-00-08, WP-00-09, WP-00-10, WP-01a-13, WP-01a-43, WP-01a-61, WP-02a-03, WP-02b-06, WP-03-04, WP-03-05, WP-03-23, WP-03-61, WP-04-67, WP-04-87, WP-07a-03, WP-07a-13 | 16 | none | b3, m0, wp-00 | 30575 | lane |
| BD-007 | ff-bd-007-zw2 | LEAD-09, WP-00-10, WP-00-11, WP-00-12, WP-00-13, WP-00-15, WP-00-37, WP-00-43, WP-02b-11, WP-02b-14, WP-03-51, WP-04-81, WP-08-02 | 12 | none | b3, m0, wp-00 | 37782 | lane |
| BD-008 | ff-bd-008-5up | LEAD-09, WP-00-03, WP-00-10, WP-00-14, WP-00-36, WP-04-62 | 4 | none | b3, gate, m0, wp-00 | 19343 | lane |
| BD-009 | ff-bd-009-ba0 | WP-00-15 | 1 | none | b3, m0, wp-00 | 13098 | lane |
| BD-010 | ff-bd-010-ji0 | WP-00-01, WP-00-10, WP-00-16, WP-00-31, WP-00-32, WP-02a-28, WP-03-25 | 4 | none | b3, m0, wp-00 | 24419 | lane |
| BD-011 | ff-bd-011-e0t | WP-00-01, WP-02a-18 | 1 | none | b3, m0, wp-00 | 11607 | lane |
| BD-012 | ff-bd-012-tgk | LEAD-09, WP-00-32, WP-02a-28 | 2 | none | b3, m0, wp-00 | 17644 | lane |
| BD-013 | ff-bd-013-zzz | WP-00-33, WP-01a-49, WP-01a-55, WP-02b-26, WP-03-25, WP-04-25 | 6 | none | b3, m0, wp-00 | 20026 | lane |
| BD-014 | ff-bd-014-qzb | WP-00-17 | 1 | none | b3, m0, wp-00 | 12994 | lane |
| BD-015 | ff-bd-015-p2u | WP-00-34 | 1 | none | b3, m0, wp-00 | 15116 | lane |
| BD-016 | ff-bd-016-3hs | WP-00-18, WP-00-38, WP-03-07, WP-03-40, WP-03-45, WP-03-49 | 5 | none | b3, m0, wp-00 | 21597 | fork |
| BD-017 | ff-bd-017-bfs | WP-00-06, WP-00-11, WP-00-19, WP-02a-28 | 3 | none | b3, interface, m0, wp-00 | 21978 | fork |
| BD-018 | ff-bd-018-aob | WP-00-05, WP-00-06, WP-00-20, WP-00-21, WP-01a-61 | 4 | none | b3, m0, wp-00 | 22487 | fork |
| BD-019 | ff-bd-019-rnv | WP-00-20, WP-00-21, WP-00-41 | 3 | none | b3, m0, wp-00 | 15985 | fork |
| BD-020 | ff-bd-020-ndz | WP-00-01, WP-00-18, WP-00-35, WP-02a-17 | 3 | none | b3, m0, wp-00 | 14519 | fork |
| BD-021 | ff-bd-021-6mo | WP-00-01, WP-00-22, WP-00-23, WP-00-37, WP-00-43, WP-00-44, WP-02a-16, WP-08-03 | 8 | none | b3, interface, m0, wp-00 | 21650 | fork |
| BD-022 | ff-bd-022-9ht | WP-00-16, WP-00-23, WP-00-24 | 3 | none | b3, m0, wp-00 | 13465 | fork |
| BD-023 | ff-bd-023-6o1 | LEAD-09, WP-00-03, WP-00-05, WP-00-12, WP-00-13, WP-00-15 | 4 | none | b3, gate, m0, wp-00 | 15608 | fork |
| BD-024 | ff-bd-024-mhi | LEAD-09, WP-00-12, WP-00-13, WP-00-30 | 3 | none | b3, gate, m0, wp-00 | 14230 | fork |
| BD-025 | ff-bd-025-41p | LEAD-09, WP-00-03, WP-00-12, WP-00-13 | 3 | none | b3, gate, m0, wp-00 | 11318 | fork |
| BD-026 | ff-bd-026-3bi | LEAD-09, WP-00-12, WP-00-13, WP-00-14 | 3 | none | b3, gate, m0, wp-00 | 17272 | fork |
| BD-027 | ff-bd-027-72b | LEAD-09, WP-00-12, WP-00-13, WP-00-21, WP-02a-28 | 4 | none | b3, gate, m0, wp-00 | 15970 | fork |
| BD-028 | ff-bd-028-7qh | WP-00-10, WP-00-25 | 2 | none | b3, m0, wp-00 | 16000 | fork |
| BD-029 | ff-bd-029-lw9 | WP-00-01, WP-00-12, WP-00-15, WP-00-22, WP-00-23 | 1 | none | b3, gate, m0, wp-00, wp-exit | 14247 | fork |
| BD-626 | ff-bd-626-4w7h | WP-00-23, WP-00-26 | 2 | none | b3, m0, wp-00 | 13317 | fork |
| BD-627 | ff-bd-627-jl23 | WP-00-23, WP-00-26, WP-00-27, WP-00-39, WP-00-45 | 5 | none | b3, m0, wp-00 | 18818 | fork |

Total route rows: 123.

BD-008 also folds LEAD-09's pending rule, and BD-012 folds LEAD-09 (1) for the `nix` pin. Neither is a route row:
LEAD-09 lists BD-012 under "beads changed", and BD-008 owns the comparison the pending rule changes.

## Decisions applied with a reading the lead should confirm, or could not apply as written

**B3D-LEAD-09 and the gate registry (BD-007, BD-008)**
1. **BD-007's done_when is stale.** It still says BD-007 "seeds every §36 gate's FMT-GATE-1 row" and that "each run
   bead freezes its scope and argv".
   - The prefix is kept verbatim, and Considerations states that LEAD-09 (4) governs where they differ.
   - The lead should patch the done_when: plan-stated rows only, and no argv on GateDef.
2. **The seed set is a derivation (BD-007).** A claim counts as "stated" in four forms:
   - the §36 register label (`| GATE-SEAL-01 | Security: …`);
   - the owner section's gate paragraph (`**GATE-GEO-02** (CRS parity; Parity; …)`);
   - §36.1's "GATE-CONTRACT-01 is Discipline";
   - §40.2's Discipline row, which is B3D-WP-00-13's basis.

   This gives 38 of 122 register gates at the `2430cc5b` assembly, listed in the bead. The bead's test recomputes the
   set from the plan. Two points to confirm:
   - §40.2 also brings in GATE-LIFT-01 and GATE-SUB-01, which no decision names.
   - The P3A growth gates and GEO-01, GEO-03 and LB-04 qualify by their owner-section claims.
3. **The four B3D-WP-03-51 gates are not seeded (BD-007).** GATE-DATA-01…03 and GATE-INT-FSQL-02 have claims decided by
   the lead, but bead-only, so the plan text does not state them.
   - Under LEAD-09 as written, their run beads register them.
   - BD-109, BD-110, BD-111 and BD-113 carry no LEAD-09 registration row. Either route that to WP-03, or write the
     claims into §33.10/§30.11 as B3D-WP-08-02 did, so BD-007 can seed them.
4. **The registration hook is a B3 proposal (BD-007).** LEAD-09 says run beads register "through `xtask gate
   record`" but names no form. BD-007 proposes:
   - `xtask gate record <GATE> --register <row.toml>`;
   - `xtask::gates::register(gates_toml: &Path, row: &GateDef) -> Result<RegisterOutcome, GateError>`, implemented by
     BD-007;
   - inserts a missing row, or appends run slots, and records nothing;
   - refuses a change to a field or slot that already has a record. The code is proposed as 240 and is not decided.
5. **Appended slots change the row digest (BD-007).** FMT-GATE-1 hashes the whole row, runs included, so a slot
   appended under LEAD-09 or 08-02 changes the row's `definition`.
   - BD-007's verifier re-derives `definition` from `registries/gates.toml` at the record's own commit.
   - BD-540 and BD-270 need the same rule.
6. **What "exited" means for the pending rule (BD-008).** BD-008 reads "until its owning milestone's exit" as "while
   FMT-ALLOW-1 `active` is at or before the gate's earliest register milestone".
   - This is the mechanism B3D-WP-00-14 already uses for registry completeness.
   - An exit bead that runs the check before moving `active` therefore sees `pending`, not 528.
   - Gates whose milestone cell is `—` stay pending.

**Other lane-agent items (BD-001 to BD-015)**
7. **BD-001: one-line lib.rs.** The done_when and B3D-WP-00-28 make each placeholder `src/lib.rs` "a one-line crate
   doc". But P-11 requires `#![forbid(unsafe_code)]` on forestry crate roots, and B3D-WP-00-32 (4) applies that to
   xtask. The lead should say whether "one line" may carry both attributes.
8. **BD-003: CitationSource hook.** The signature is B3-proposed; the implementers (RefusalCodes in BD-003, LiftIds in
   BD-017, VerbNames in BD-018) follow B3D-WP-00-06.
9. **BD-005: path spelling.** B3D-WP-08-03, -16 and -94 and §31.5 name `crates/fforest-verify/tests/*.rs`, while BD-001
   places crates in top-level `<crate>/` directories. check-layers classifies by Cargo target kind, so either works; one
   spelling should be fixed.
10. **BD-005: digest before BD-007.** BD-005 does not reach BD-007, which lands `xtask::blake3`. The
    `derive_key("FMT-LAYERGRAPH-1")` golden runs once that module exists. If the digest is needed earlier, that is an
    ordering question.
11. **BD-012: non-suite pins.** check-pins' 518 exact-pin rule names suite packages only, so an inexact `nix` or
    Ed25519 pin is caught only if the lead extends P-1's "Exact crates.io pins" to allowlisted non-suite crates.
12. **BD-013: plan text lags two decisions.**
    - §7 still says leaf TransformCaps above Assertion are minted "only in fforest-ingest and fforest-ledger", but
      B3D-WP-04-25 adds `fforest-landbase::coverage`.
    - INV-CLAIM-3 still says VerifiedHumanAct is minted in fforest-ledger and fforest-verify, but B3D-WP-02b-26 makes
      `fforest_ledger::humanact::verify` the only mint.

    BD-013 applies both decisions.
13. **BD-013: refusal codes and confinement.**
    - No decision names the refusal for a misplaced capability path or an fsqlite path outside its two modules, so
      BD-013 uses check-caps' one code, 516.
    - No checker is named for the Ed25519 and `nix` rows' `confined_to`.

**Fork items (BD-016 to BD-627)**
14. **BD-016: MILLU/MILLEVT goldens.** B3D-WP-03-45 says the BD-058/BD-016 goldens freeze the FMT-MILLU-1 and
    FMT-MILLEVT-1 encodings. But B3D-WP-00-18 leaves BD-016 with static checks only, and it cannot reach BD-105 or
    BD-058. The encodings are pinned, but no golden is built.
15. **BD-016: P-4 has no code.** P-4's "live in S0/K" clause has no refusal code after B3D-WP-00-18, so
    `format_defined_in_s1_refuses_520` is on hold.
16. **BD-024: graph file slot.** The B3D-WP-00-12 measurement document has no output-file slot. The FMT-LAYERGRAPH-1
    graph is listed in `inputs`, so it becomes a blob named by its plain BLAKE3, and its derive_key digest is a
    `layer_graph` result. The lead should confirm this or name another slot.
17. **BD-027: no planted negative.** GATE-SUB-02 has no planted negative with a refusal code. It records `controls = []`,
    and its fixture checks become e2e steps and results. The lead should confirm this or name a negative and its code.
18. **Fork choices at bead level.**
    - BD-023 to BD-027 set `n = 1`, `n_eff = null` and `synthetic = false`.
    - Each adds a `gate_measure` hook with a signature. The implementer is the run bead; the host modules are BD-004
      `xtask::allowlist`, BD-005 `xtask::layers`, BD-003 `xtask::contracts`, BD-008 `xtask::registries` and BD-019
      `xtask::drift`. The four host beads owned by the lane agent (BD-003, BD-004, BD-005, BD-008) now name the hook
      in Interfaces.
    - BD-021 pins the `CiStep`/`CHECKS` table.
    - BD-626's two-producer rule now follows B3D-WP-00-26: it passes if any producer is an ancestor.
    - BD-026's closure tests are now integration tests over BD-007's `xtask gate closure`. A NotApplicable without
      evidence, or a Fail with no fired kill, now refuses 240.

## Owner inputs recorded (Considerations, "Owner input required before …")

**BD-004:** before `active` moves past M0, the owner-ratified milestone-close ADR approval files and the OPEN-SCOPE-1
ratification.

**BD-007:**
- commit 1: git init and the first commit;
- the first real `xtask gate record`: the `registries/hosts.toml` rows;
- L-08 leaving candidate status: FF-SIM-00 `f2cc89fb856c8a187c5ff93f786ab399ffb9fa87` pushed to a named ref, or a
  bundle with its tree id.

**BD-010:** before the real FF-SIM-00 and FF-FA-00 rows are written, the two tree ids (`git rev-parse <commit>^{tree}`)
and the push or bundle for each.

**BD-012:**
- before BD-077's GATE-SUB-01 and BD-446's GATE-LIFT-01: FF-SIM-00 and FF-FA-00
  `b91345bc593669140b3b748cac98781b3ece8c92` pushed to named refs or bundled;
- before the M0 freeze: the exact `nix` and Ed25519 crate versions.

**Fork beads:**
- BD-017: FF-SIM-00 retrievability before any lift row leaves candidate;
- BD-021: hosts.toml rows before the first dsr receipt;
- BD-022: the byte-exact axis name;
- BD-027: the push or bundle before a RePin;
- BD-029: the `pre-receive` hook before the first default-branch update after the WP-00 exit;
- BD-627: the `registries/schedule.toml` constants (agent and specialist caps, rework_q, default_p90, seed) before the
  first schedule report.
