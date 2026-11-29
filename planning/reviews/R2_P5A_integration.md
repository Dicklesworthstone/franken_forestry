# R2 integration: P5A (§30–§32, §34)

Inputs: `R2_RULES.md` (the bar), `R2_rulings.md`, `R2_cc2_PartV.md` (cc_2), `VALIDATION_PROBE_R1.md`,
`DEDUP_AUDIT_R1.md`, `INTEGRATION_NOTES.md` item 32 and `R2_agy_agent_ergonomics.md`. The only file edited is
`plan_parts/P5A.md`. Siblings were read with `git show`, `git log` and `git grep` only. No cargo was run and no file
was deleted.

## Result

| Measure | Before (R2 base) | After |
|---|---|---|
| P5A bytes | 82,051 | 81,966 (**−85 B**, net-neutral) |
| P5A lines | 931 | 966 |
| `gen_registers.py plan_parts` | 0 problems | 0 problems |
| `assemble_plan.py --check` | problems=0 | problems=0 |
| `check_xrefs.py` on a scratch assembly, P5A row | 10 (1 id, 1 verb, 8 uncited) | **1** (uncited UA-FA-8: tool bug, below) |
| Prose lines over 118 columns | 0 | 0 |

The assembled plan is 1,167,989 B, above the 1.15 MB cap. P5A is not the cause, because P5A shrank. The other parts'
R2 integrations have to close that gap.

## Applied

**cc_2 (R2_cc2_PartV.md).** P5A's share of C2–C9, C12 and C14–C18 is applied. C1, C10, C11 and C13 belong to P5B.

- **C2.** Each of the 25 ADRs (ADR-SUB-01…10, -SCOPE-01…04, -LIFT-01…03, -FSIM-01…06, -FA-05, -UA-01) states its
  decision, a *Why* and a one-line *Rejected* list. Each verdict table (§30.2, §31.2, §32.2) is now one line. That
  line names the verdict that survives as an ADR and points to Appendix A.2:
  - H-B1-C is ADR-SUB-01.
  - B1 SCOPE-2 and B5's lock gates are ADR-SCOPE-01 and -02.
  - H-B1-H is ADR-FSIM-01.

  The rest are *Rejected* lines.
- **C3.** L-02 now includes `payne.rs`. Verified at `f2cc89fb85`:
  - `payne.rs` is 342 lines, and `:17` has `use crate::dd::Dd`.
  - `det.rs:159,178,203,443` and `det/extended.rs:32` call `crate::payne`.
  - `TRIG_DOMAIN` is 1,048,576 (2²⁰) at `det.rs:45`.
  - fs-math has no dependencies.

  The trig goldens put half of their 10⁴ arguments above `TRIG_DOMAIN`. L-04's golden is now an Oracle run of the
  origin crate, because its tests need fs-obs, fs-rand and fs-surrogate.
- **C4.** §32.5 states Eq. 4-5, 4-9 and 5-3 with their terms and known answers. §32.1 records that the EMC card has
  landed:
  - pack `wood-emc-hailwood-horrobin-fpl-gtr282`, commit `d7cae69f9c` (2026-10-23), an ancestor of the pin;
  - 13 coefficients, valid for 271.95–405.35 K and RH 0.05–0.95;
  - read at `wood_moisture.rs:57–110`.

  `LawCompleteness` gains an `equation` field, and INV-CARD-3 now applies per equation: loblolly passes Eq. 4-9 at
  M0 and is refused Eq. 5-3 (532). `registries/card_conventions.toml` (FMT-CARDCONV-1) ships one row at M0, for
  Sitka's `dimensional` axis.
- **C5.** FMT-SURF-1 is now complete in §32.8:
  - types `StudyId`, `InputRecord`, `SurfaceAxis`, `SurfaceFit`, `SurfaceHeader` and `SurfaceArtifact`;
  - layout: row-major, finite little-endian binary64;
  - digest: BLAKE3 over canonical header JSON ‖ 0x00 ‖ value bytes;
  - interpolation: multilinear, d ≤ 4; an off-box query refuses with 533;
  - the held-out fit becomes the Claim's half-width.

  The surface is written to `staging/`. GATE-WORKER-01 checks the fit.
- **C6 (ruled).** The §30.5 paragraph now gives the full path:
  - Producers write `staging/<format-id>/<blake3>/`.
  - Only `fforest exchange promote` writes `exchange/`. It is a new §30.10 verb: M0, admin, mirror role,
    `mcp.excluded`.
  - Promote re-derives the digest (218), runs the format's golden reader, checks that every input is pinned (518)
    and refuses an unlisted format (522).

  Every other §30–§32 verb runs as the agent.
- **C7.** §30.8 adds the `Kernel` trait, `ReplicateId`, `RuntimeRefusal`, `DriftRecord`, `SiblingMove`, `MoveKind`
  and `DriftDecision`. The other C7 types are P5B §33.4's: `MirrorReceipt`, `NoticeEntry`, `LicenceTierKey` and
  `Cadence`.
- **C8.** P-6 now carries the substrate probe:
  - `xtask substrate-probe` is a port of `planning/brenner/deliverables/scripts/b1_substrate_probe.py`, kept as
    lineage only.
  - It reads with `git show` and `git rev-parse` only.
  - Re-pin when a new tag fixes what an open ask or advisory needs, or when the pin is unreachable; otherwise
    no-op. Either way the record gives a reason.
  - Anchors resolve at the stack-lock pin.

  GATE-SUB-02 defines quarter k as months [3(k−1), 3k) and re-derives the probe digest.
- **C9.** GATE-FA-01 lists bridge cases (1)–(13) inline, with exits after §25.4's translation.
- **C12.**
  - OPEN-SUB-ED25519 is retired to P4 OPEN-AUTH-1 and kept as a tombstone.
  - §32.9 and UA-FSIM-12 cite GATE-FSIM-01.
  - The verdict rows moved to Appendix A.2.
- **C14.** The TOML subset is now explicit. Anything outside it is refused with the new 527 RegistryOutsideSubset
  (exit 8). The toml-test in-subset cases serve as the known answer.
- **C15.** Refusals tested without a code now have one:
  - 518 is renamed DependencyRowIncomplete and also covers a rider crate without a licence row and a duplicate
    without a skip.
  - New: 539 CardRowMalformed (exit 8).
  - 533 is widened to cover card analogues.
- **C16.** INV-CX-1 and 516 ban `std::fs`, `std::net` and `std::env` in S0/K. There is a new planted negative,
  `std::env::var` in `fforest-growth::families`.
- **C17.** T modules sit behind the non-default `t-layer` feature (§31.5).
- **C18.**
  - Cross-workspace path dependencies reach S0/K crates only.
  - `--prepare` is corrected to `drift --record`.
  - KILL-SUB-CLOSURES uses the median of the last 20 PR runs, all four workspaces against main.
  - Needed-by cells read `none` where nothing waits.
  - The FrankenSim HEAD moved to `819d36bd96`, and asupersync HEAD is 197 commits past v0.7.0.

**VALIDATION_PROBE_R1.**
- **BD-027:** P-6 gives the probe location, the port-vs-call answer (port) and the re-pin vs no-op rule.
- **BD-450:** GATE-CARD-01a gives the Sitka inputs at `properties.tsv:49,61,64`: P12 = 10,800 MPa, Pg = 8,500 MPa,
  Mp = 27%. §32.5 gives the Eq. 4-9 known answer and the Sitka convention row.
- **ADR-SUB-06 and ADR-FSIM-06** each have a Why paragraph.

**DEDUP_AUDIT_R1.**
- **D-01:** the verdict tables became one-liners.
- **D-09:** the asks became range rows UA-FSIM-1…7, UA-FSIM-8…11, UA-FA-1…5 and UA-FA-6…8, pointing to §32.4,
  §32.6 and P3C §25.1. Every ID stays registered.
- **D-37:** §31.4 keeps the canonical one-sentence count, "11 of 12 crate slots plus 1 bin; P7 §40.4's two waves of
  seven".
- **D-06, D-14 and D-16** name P5A as the owner, so they need no change here.
- One further one-home fix: INV-CX-2 and L-03 now cite P2 §12 for stream keys instead of restating them.

**INTEGRATION_NOTES item 32.** The two-wave unlock order is confirmed against P7 §40.4 (`P7_lead.md:126–132`):
- Wave 1 (7): schedule, mill, hazard, obligations, authd, effects and authz.
- Wave 2 (7): field, mcp, cards, belief, woodflow, value and score.

That is 13 main crates plus mcp, which matches the §31.4 M2 row, and each wave stays under the alarm of 8. A bead for
GATE-INT-FSQL-02 already exists: BD-113 (WP-03). Its gap is listed under lead items.

**ERGO.**
- **ERGO-06 (ruled):** §30.9 names the `requires_input` role for every fix the receiving agent cannot run:
  - lead and owner for stack-lock and allowlist amendments;
  - the mirror role for FF-ORA installs and `exchange promote`;
  - the owner for 523's allowlist amendment.
- **ERGO-08:** no verbs were renamed, per the clarified ruling. The lead will apply cc_3's verb map to every part in
  one pass.

## Agreement

**Agreed wholeheartedly:** C2, C3, C4, C5, C6, C8, C14, C15, C16, C17 and C18.
- Each fixes a self-containment failure or a wrong FACT under R2 §1 or §2.
- I re-derived every C3 and C4 fact from the siblings and every number by hand; see Re-derived.

**Agreed somewhat:**
- **C9.** cc_2 wrote that "Mining's 128-row Workpaper cap is not in FA's `limits.rs`" and asked the case to read the
  cap at the pin. The cap is not in `limits.rs`, but it is in FA:
  `crates/fa-journal/src/external_subledger.rs:38` has `MAX_EXTERNAL_DETAIL_ROWS = 128` at `b91345bc`, and P3C §25.1
  already records it. Case (4) therefore states 128 and cites P3C §25.1.

  Two cases only hold under conditions:
  - FA-REF-018 (exit 6) applies only if OPEN-FA-1 admits `fad`.
  - The unbalanced-entry case (FA-REF-001, exit 3) applies only after UA-FA-1.
- **C7.** Only P5A's types were added here; the rest belong to P5B §33.4.
- **C12.** The P5A rows are applied. The `Label` and `ConfidentialityAxis` moves belong to P5B and P4.
- **D-09.** The rows are collapsed into ranges, not deleted. The register and the beads cite individual IDs, such as
  BD-454 and UA-FA-1 in GATE-FA-01's case (10).

**My additions beyond cc_2:**
- **L-07** lifts `fs-voi/src/knowledge_gradient.rs` and its `tests.rs` (181 and 102 lines).
  - `:20 use fs_math::det` is the file's only external `use`, and it resolves to L-02.
  - This reconciles R2_RULES §3's "uses the lifted fs-voi": the whole crate reaches fs-qty through fs-evidence, so it
    stays analogue A-03, and only the knowledge-gradient file lifts.
- **Verdict lines.** cc_2's one-liners called every inherited verdict a *Rejected* line. That is not true of the
  verdicts that survived (H-B1-C, B1 SCOPE-2, the B5 lock gates and H-B1-H), so the lines name them.

**Not agreed or not applicable:**
- **ERGO-08:** deferred to the lead's mechanical pass.
- **ERGO-10, -11 and -13:** no P5A verb is long-running or batch, and `exchange promote` is `mcp.excluded`.
- **C1, C10, C11 and C13:** these are P5B's.

## Re-derived (Python, from the plan's inputs)

- **Eq. 4-5:** 21.1 °C and h = 0.65 give 11.9585%.
- **Eq. 4-9 (loblolly at M = 15%):** S = 12.3 × (1 − 15/30) = 6.15%, so V/V_green = 0.9385.
- **Eq. 5-3, Sitka:** 10,800.000, 9,813.452 and 8,917.023 MPa at 12, 18 and 24% MC.
- **White ash:** 103,000 × (103,000/66,000)^(1/3) = 119,472.6 kPa.
- **P3b claims:** 33 × 10 × 2 = 660.
- **Full strength sets:** 7/33 = 21.2%.
- **WS-KILN:** 3 × 4 × 5 × 5 = 300 runs, plus 30 held out. At 10 s each that is 3,300 s ≈ 55 min, and 330 is the
  figure ADR-SUB-04 cites.
- **Spawn cost (INV-CX-3):** 7.5M × 4.4–10.7 µs = 33–80 s, against 100 × 10.7 µs ≈ 1.1 ms.
- **UA-FSCI-1:** 1,000 × 120,000 × 8 B = 0.96 GB.
- **SG basis:** 0.51/0.47 − 1 = 8.5%.
- **TRIG_DOMAIN:** 2²⁰ = 1,048,576.

## How the bytes were paid

The R2 additions came to about 11 KB gross. They were paid for in four ways:

1. **One-liners and range rows** (D-01, D-09).
2. **Tightened wording**, mostly ADRs, P-rules, tables and register descriptions.
3. **Shorter code alignment padding.**
4. **Repeats removed:**
   - **§32.4's Serves column.** Its decision links (FS-1, §18, §21, §22) now sit in the §32.1 intro.
   - **§31.7's Gate column.** GATE-LIFT-01 already states the milestone for each row.
   - **§32.6's cost column**, folded into What.
   - **Three §30.1 and §32.1 FACT rows**, folded into the ADR-SUB-01, INV-CX-3 and ADR-FSIM-06 text that uses them.
   - **The "lifts land in" sentence in §31.4.**
   - **The repeated OPEN-GEO-TIFF note in §30.12.**
   - **The P4 §29.4 registry note in §30.10**, now a lead item.
   - **Two comment lines in the register block.**

Every ID, tombstone and alias in the register is kept.

## Xref

- **Fixed since the base:**
  - the GATE-CARD-01 cite now names the split gates;
  - `fforest card contribute` moved to a verb row;
  - 517, 520, 526, 527, 534, 535 and 539 are cited in long form ("NNN CamelName");
  - OPEN-FA-1 is cited in ADR-SUB-06, UA-ASUP-4 in P-3, and UA-SUITE-2 in §30.5.
- **Left: UA-FA-8.**
  - `check_xrefs.py:601` expands `X-a…b` with `range(a + 1, b)`, so the end ID of a range is dropped. The row
    `UA-FA-6…8` therefore never registers UA-FA-8 as defined or cited.
  - That ask has no citation outside its row anyway. It needs a P3C or bead cite, or the tool fix
    `range(a + 1, b + 1)`.
- **Advisory, not a problem:** BET-B1-2 is cited only in its own section.

## Lead items

1. **BD-113 (GATE-INT-FSQL-02, WP-03)** is missing three things from the §30.11 gate:
   - the per-state-file budget of ≤ 30 min and ≤ 8 GiB peak RSS, with the size from the `MirrorReceipt`;
   - KILL-SUB-FSQL's "breaches its budget on two runs";
   - the planted negatives: a truncated SQLite file and a budget breach, both of which must fail.
2. **BD-027:** the done_when should name these:
   - `xtask substrate-probe`, a port of the B1 script that reads with `git show` and `git rev-parse` only;
   - a fixture tag that yields a `NewTag` SiblingMove with a decision and reason;
   - the re-pin vs no-op rule;
   - re-derivation of the probe digest and of the CardPin and `lifts.toml` blob ids.
3. **BD-441 (L-02):** add `payne.rs` and the trig goldens with half the arguments above 2²⁰. **BD-443 (L-04):** its
   golden is an Oracle run of the origin crate. **BD-446:** GATE-LIFT-01 has per-row milestones. **New bead (M2):**
   L-07, the `fs-voi` knowledge-gradient lift into `fforest-growth::inventory::kg`.
4. **BD-450** needs:
   - Sitka inputs `properties.tsv:49,61,64`;
   - the Eq. 4-9 loblolly known answer (6.15%, 0.9385);
   - the Eq. 4-5 known answer (11.9585%);
   - the `card_conventions.toml` Sitka row, without which GATE-CARD-01a refuses with 531.
5. **BD-464 (FMT-SURF-1)** needs the C5 layout, digest, interpolation and fit, plus the `staging/` output.
   **BD-466** needs the held-out fit and a planted off-box query that returns 533. **BD-463 and BD-454** need the
   staging path and the ask range rows.
6. **New beads (M0):**
   - the TOML subset parser and 527;
   - 539 CardRowMalformed in the card reader;
   - the `fforest exchange promote` verb, run by the mirror role;
   - `registries/card_conventions.toml`, which needs FMT-CARDCONV-1.
7. **BD-041:** cite P5A §30.8, which owns `KernelCtl` under D-14. P2 §12.4 owns only the determinism classes.
8. **P4:**
   - §29.4 should list `fforest exchange promote` (with `mcp.excluded`), `registries/card_conventions.toml`,
     FMT-DISTTGT-1 and `franken-stack.lock`.
   - The ERGO-08 verb map will cover P5A in the lead's pass.
   - §29.9 already cites 570 and 571.
9. **P5B:**
   - C1, C10, C11 and C13.
   - C6: §33.7 should say that agents stage and the mirror role promotes, matching P5A §30.5. INV-DATA-9 is cited
     as the mirror role.
   - C7: `MirrorReceipt`, `NoticeEntry`, `LicenceTierKey` and `Cadence` in §33.4.
   - C12: `Label` and `ConfidentialityAxis`.
   - Appendix F.1 should cite §30.6 and §30.7 (D-06).
10. **P3A:**
    - §13's Landbase compiler writes to `staging/` (§30.5).
    - §14.7's knowledge gradient should cite L-07.
    - **P3B:** §18.7's kiln stage reads the landed EMC card (OPEN-FSIM-EMC).
11. **Tools:**
    - Fix the range-end bug at `check_xrefs.py:601`.
    - The assembled plan exceeds 1.15 MB, which other parts must cut.
    - An earlier `assemble_plan.py --help` call regenerated the repo-root `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`.
      That is normal tool output, and nothing was deleted.
