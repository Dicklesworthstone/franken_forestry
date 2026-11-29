# B3 batch WP-00F (WP-00 follow-up: the lead's rulings (a)–(g) and the apply-pass flags)

Inputs: "Flags for the lead" in `B3_APPLY_WP-00.md`, the register `B3_DECISIONS.md`, br (`br show --json
--no-auto-import`), and the plan as it stands after batches WP-06, LEAD-14 and WP-09
(`$BUILD_SSD/tmp/brconv/decider/WP-00F/plan_now2.md`, sha256 59d7437b…06e7). `plan_now:N` cites that
assembly.

Files, all in `planning/beads/br_lanes/drafts/`:
- `DRAFT_WP-00F.tsv`: 15 rows.
- `EDITS_WP-00F.tsv`: 11 plan edits in 5 parts (P01_lead, P2, P5A, P5B, P6_lead).
- `PATCHES_WP-00F.tsv`: 5 done_when patches (BD-001, BD-007, BD-008, BD-012, BD-013).
- `ROUTE_WP-00F.tsv`: 68 rows. 29 rows are for the beads the decisions name. The other 39 are the 00F-a sweep.

New requests filed in `B3_DECISIONS_WP-00.tsv` after B3D-WP-00-45: **B3D-WP-00-46** and **B3D-WP-00-47**. Both are
left undecided for the lead (below).

## Counts by scope

| scope | n | rows |
|---|---|---|
| plan+beads | 7 | 00F-a, 00F-b, 00F-d, 00F-e, 00F-f, 00F-2, 00F-3 |
| bead-only | 5 | 00F-g, 00F-1, 00F-4, 00F-6, 00F-7 |
| answered | 3 | 00F-c, 00F-5, B3D-WP-03-76 |
| undecided (requests, not in the draft) | 2 | B3D-WP-00-46, B3D-WP-00-47 |

The lead's rulings are drafted as 00F-a … 00F-g and not re-opened. 00F-1 … 00F-7 are my own decisions on the
apply-pass flags. **B3D-WP-03-76** is an existing WP-03 request about GATE-DATA-01's arms, already filed and
undecided; flag 2 needs it, so it is decided here instead of being filed a second time.

## plan+beads, ranked by beads unblocked

1. **00F-a: the registration verb** (P6_lead §36.1). The verb is `xtask gate record <GATE> --register <row.toml>`,
   and it refuses 240/8 on a malformed row, a duplicate row, or a row registered after the gate's first run. It
   unblocks BD-007 item 6, the 9 run beads named in 00F-c and 00F-2, and the 39 sweep beads, which still say
   "BD-007 seeds every §36 gate" or "freeze scope and argv".
2. **00F-2: the four fall-through gates** (P5B and P5A register lines). Adding `Security:`, `Discipline:` and
   `Parity:` labels lets BD-007 seed GATE-DATA-01…03 and GATE-INT-FSQL-02. It unblocks BD-007, BD-109, BD-110,
   BD-111 and BD-113. I chose the plan edit over routing the four to registration, as you preferred.
3. **00F-b: the definition is checked at the record's commit** (P6_lead §36.1). It unblocks BD-007, BD-540 and
   BD-270. BD-540 and BD-270 already read the row at the record's tree, so this names the rule.
4. **00F-d: pending until the milestone is exited** (P01_lead §0.5). It unblocks BD-008 and BD-007.
5. **00F-3: §7.4 leaf-cap modules and the INV-CLAIM-3 VerifiedHumanAct mint** (P2). It unblocks BD-013, which drops
   flag (a). No §30.8 or §31 check-caps text lists the leaf-cap modules, so those sections need no edit.
6. **00F-e: 516 covers misplaced capability paths and fsqlite outside FF-SQL-00** (P5A §30.9). It unblocks BD-013.
7. **00F-f: 518's exact pin covers nix and the Ed25519 crate** (P5A §30.9). It unblocks BD-012. The rows still have
   no machine-readable home, which is B3D-WP-00-46.

## Flags for the lead

- **00F-a reading of "registered after the gate's first run".** Read per gate, it would forbid adding any slot after
  a gate's first record. That breaks B3D-WP-08-02 (BD-437 adds GATE-LIVE-01's M4 slot), GATE-LIFT-01's M1/M2 slots
  (BD-444, BD-188) and GATE-SEAL-01's M1–M4 slots, and it would leave ruling (b) with nothing to cover. I read it
  as follows:
  - The gate's first run freezes the row's fields and every slot that has a record.
  - A new slot may still be added before that slot's own first run.
  - An insert, a field change, or a change to a recorded slot after the first run refuses 240.

  The P6_lead edit and BD-007's done_when ("late row") say this. If you meant the strict reading, the edit's
  bracket "(other than by a new slot)" and B3D-WP-08-02 both have to change.
- **00F-a duplicate.** "Duplicate" means canonically byte-equal to the registered row. BD-007's proposed
  `RegisterOutcome::Unchanged` no-op becomes a 240 refusal.
- **00F-1 done_when.** BD-007 drops from 927 to 799 characters. To fit, it drops "L-01's transform at the FF-SIM-00
  pin", the recorder-protocol names (FFOREST_GATE_MEASURE, --bead, FFOREST_HOST, the blobs directory and
  `xtask gate closure`) and "GATE-REG-01 passes both ways". All of it moves verbatim into Added by B3 (ROUTE).
- **00F-g: xtask.** `src/main.rs` gets the same first line plus an empty `fn main() {}`. BD-001's text gave xtask
  "its crate doc and an empty `fn main()`", so dropping the crate doc there is my extension of (g).
- **Seed count.** BD-007's stored derivation says 38. The current assembly gives 55, because WP-06 and WP-09 added
  GATE-WOOD-01, GATE-VAL-01, GATE-MKT-03, GATE-PARITY-01 and GATE-ENV-01. With 00F-2 it gives 59, which the BD-007
  ROUTE row states. Its test recomputes the set from the root plan, so no number is frozen into code.
- **B3D-WP-03-76 against B3D-WP-03-51.** Both the register and the ARMS map in `assemble_plan.py` list
  KILL-DATA-03 for GATE-DATA-01. RISK-08 says the same, and BD-112, BD-118 and BD-119 already assume it. I
  superseded 03-51's "arms []" for GATE-DATA-01 only.
- **The sweep (39 ROUTE rows under 00F-a).** B3D-LEAD-09 (4) was routed only to BD-078, BD-079 and BD-088, and
  those rows are still pending. 39 beads still carry the old "seeds every §36 gate" or "freezes … scope and argv"
  wording. Each sweep row:
  - names which of the bead's gates BD-007 seeds after this batch and which it registers itself;
  - is conditional ("where this text says …");
  - keeps any text that already quotes LEAD-09.

  BD-412 and BD-731 are left out. They mention argv only inside the open request B3D-WP-12-50, whose argv part
  LEAD-09 (4) has made moot. You can drop the sweep rows as a block without affecting the rest of the batch.
- **P-4 wording (00F-5).** The test is dropped as `answered`, because 520 fires only on sibling naming. P-4's "live
  in S0/K" still contradicts four plan formats homed in xtask and ingest. That is filed as B3D-WP-00-47.

## Undecided (left for the lead)

- **B3D-WP-00-46: where the nix and Ed25519 rows live.** §30.6 states them only in prose. No FMT-STACK-1 row or
  App. H.1 registry holds their crate name, exact version, features or `confined_to`, so BD-012's 518 check and any
  confinement check have nothing to read. I recommend FMT-STACK-1 `FoundationRow`s (Consume, Main,
  `Pin::CratesIo{exact}`, crates, features, confined_to), read by BD-012 (518) and BD-013 (`confined_to`, 516).
  Choosing the home is a registry decision, and admitting the rows changes the M0 lock, so I left it to you.
- **B3D-WP-00-47: P-4's placement clause.** Should it be reworded, with exempt homes, or enforced with a new code?
  Choosing the exempt homes needs a survey of FMT ids homed in layer T (for example fforest-verify::gates under
  B3D-WP-08-08), which I did not do.

## Owner-scope items (not drafted)

- The exact versions of the `nix` crate and the Ed25519 crate (BD-012). These are needed before the M0 freeze,
  wherever B3D-WP-00-46 puts the rows.
- BD-007: `git init`, the `registries/hosts.toml` rows (`os`/`arch` per B3D-WP-00-43), and the FF-SIM-00 push or
  bundle (P-10).
- BD-012: the FF-SIM-00 and FF-FA-00 pushes or bundles.
- BD-004: the ADR approvals.
- BD-010: the tree ids.
- BD-017, BD-021, BD-022, BD-027, BD-029 and BD-627: the owner inputs listed in `B3_APPLY_WP-00.md`, unchanged by
  this batch.

## Verification

- Scratch: `$BUILD_SSD/tmp/brconv/decider/WP-00F/`. The trees `base2/` and `batch2/` are fresh copies of
  live `planning/` (taken after x021_WP-09) plus the three root files.
- Applied in `batch2/`: the 11 EDITS, in order, and PATCHES written as
  `planning/beads/patches_R9_zB3D_x022_WP-00F.tsv`. Since then WP-05F has taken x022 live (one BD-163 depends+,
  which does not touch this batch), so `--apply` would now write x023.
- `verify_all.py`, baseline against batch: identical results. Every check is clean except r5_A, which fails in both
  trees for the same reason: the scratch root has no sibling repos. `scripts/run_r5a.py` points it at the real
  sibling repos and gives `drift=0` on both.
- Both trees: assemble `problems=0`, check_types undefined=0, gen_beads 618 beads, 2036 edges, 0 cycles,
  warnings 0. Ancestry, edges and ownership candidates are all 0, and the xref report is unchanged apart from line
  shifts.
- Seed set: 55 before the batch, 59 after (the 4 new seeds are DATA-01/02/03 and INT-FSQL-02).
- done_when lengths:

  | bead | before | after |
  |---|---|---|
  | BD-001 | 449 | 484 |
  | BD-007 | 927 | 799 |
  | BD-008 | 702 | 791 |
  | BD-012 | 775 | 799 |
  | BD-013 | 360 | 438 |

  The over-800 count drops from 78 to 77.
- Each PATCHES `old` occurs exactly once in live `beads.tsv`. There are no dependency patches, so the batch adds no
  edges or cycles.
- Each EDITS `old` occurs once, in order. New prose lines are 118 characters or fewer, and the long-line count in
  P01_lead, P2 and P6_lead is unchanged.
- Dry run from the live root, after WP-06, LEAD-14, WP-09 and WP-05F:
  `apply_b3_batch: batch=WP-00F edits=11 parts=5 patches=5 register+=15 mode=dry`.
