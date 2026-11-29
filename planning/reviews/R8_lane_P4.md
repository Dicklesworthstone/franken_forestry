# R8 lane P4: report (2026-11-28)

Files edited: `plan_parts/P4.md` (179,483 → 182,574 B, **+3,091 B**, under the +4 KB cap). New bead files:
`beads/beads_R8_P4.tsv` (BD-865) and `beads/patches_R8_P4.tsv` (16 rows). Bead text is §42, outside the prose
count. It changes by +1,364 B (BD-865 +893). No allow-file rows. I added no derived numbers, so there is no repro
script. Backups are in `$BUILD_SSD/tmp/r8_P4/pre/`. Every edit is an exact Python replacement that asserts
its old text occurs once (`$BUILD_SSD/tmp/r8_P4/scripts/edit_p4*.py`, `beads_r8.py`). The bead script
checks each done_when against the assembly without P4's rows (`$BUILD_SSD/tmp/r8_P4/beads_base/`).

## Items

| # | Item | Defect | Fix | Locations | Beads | Net B |
|---|---|---|---|---|---|---|
| 4 | M0 sealer wire (BD-081/BD-230/BD-245) | M0 BD-081 froze quote/receipt fixtures, but its types came from M1 BD-230, which is not its ancestor. `Quote` had no issuer field. §27.7 did not say how frames go on the socket. The `QuoteId` derivation was not given. | **Decision: move the types to M0.** M0 GATE-SEAL-01 needs them: BD-087 ← BD-086 ← BD-083 ← BD-081, BD-085 writes receipts, and BD-084 runs the type seal on the quote/receipt path. Moving the freeze to M1 would leave the M0 gate with nothing to run. New M0 WP-02 bead **BD-865** holds `Quote`, `ConfirmationRequest`, `Receipt` and the transcript types (FMT-CREQ-1, FMT-RECEIPT-1, FMT-TRANSCRIPT-1). They use only S0 types and BD-066 `DeterminismClass`. `Quote.n` drops `WorldCondition`, which would have pulled in M1 price-process types; it is now `Vec<u32>` in contract condition order. Issuer: the field is dropped, and the sealer's issued-quote store is the issuer. `QuoteId = derive_key("FMT-CREQ-1/quote")` over the other fields, and the request digest never includes it. §27.7 now specifies one u32le-length-prefixed §12 frame each way and the request/response of each of the four calls. BD-081 holds the one canonical protocol list. BD-237 re-runs that list on the full sealer instead of restating it, which removes the probe's BD-237/BD-081 duplicate. | P4:§27.4 `Quote` + M0 note; §27.7 endpoints and Transcript bullet | BD-865 new (deps BD-059, BD-066, BD-080); BD-081 dw + `depends+ BD-865`; BD-084 `depends+ BD-865`; BD-230 title (drops the 3 FMT ids), dw, `depends+ BD-089` (WP-02 exit, per D5); BD-237 dw. BD-245 is already closed: it reaches BD-865 and BD-230 through BD-240/BD-329. | P4 +808; beads +885 |
| 6 | 322 vs 110 (D1) | 322 covered any verb "outside the allowlist or this world", and no artifact held the locked names | §29.4 adds the locked-name table. BD-302 builds it as the names only of `verbs.toml` rows above `verb_milestone_ceiling`, with no handler, help, robot-docs or MCP entry. Such a name gives 322/2 and is never listed. Every other unknown verb or flag gives 110. A built verb outside its `worlds` gives 308. The §28.14 row, the register, §29.7 usage recovery, INV-SURF-8 and the JT-M1-ORIENT fixture all say the same. | P4:§28.14 row 322 + register; §29.4; §29.7; INV-SURF-8; JT-M1-ORIENT | BD-302 dw + `depends+ BD-303` (probe: FMT-ENV-1 goldens); BD-329 dw ("322/2 on a §29.4 locked name (an M2 row) … 110/2 on any other unknown verb"). P5 did BD-004 and §31.9 (see Handoffs). | P4 +500; beads +323 |
| 15 | Clearance, statutory predicate, G-COI-ALLOC (BD-400) | There was no clearance type for "label ≤ clearance". G-COI-ALLOC's "registered rule" had no artifact and two implementers (BD-396, BD-400). The K0 predicate for 252/265/266 was not stated. | S0 `Clearance` (tier and tenant/fund/wall/NDA/basket-side sets) is carried by `Mandate.clearance` and bound at session open. The default is `Public` with empty sets, and it is never widened. The ≤ rule: tier no higher, sets within. A tier, wall or NDA miss gives 301, tenant/fund 302, basket side 303. Statutory: V-ingest G-DATA-CONF scans content (252/265/266, exit 7, BD-095) and copies markers from `DataSourceRecord.confidentiality`. K0 reads only markers. It refuses a label that lacks a source's marker, and `FiaTpoProtected` at an export, public-lane or other-tenant sink (252). G-COI-ALLOC is now **FMT-ALLOCRULE-1**: signed `AllocationRule` editions (pro rata or rotation, eligible funds, effective date, `HumanRoot` approver). A release binds (id, edition), and an off-rule allocation needs independent human approval or gets 318. I chose a signed record over a new `allocation_rules.toml` because it needs no hand-written App. H.1 row: H.2 regenerates from my register row. The duplicate §28.7 cross-fund sentence is merged. | P4:§28.6 `Mandate`; §28.7; §28.11 block, prose, guard row, rule paragraph; registers G-COI-ALLOC and FMT-ALLOCRULE-1 | BD-400 title (clearance, FMT-ALLOCRULE-1), dw (whole field, 799), `depends+ BD-392,BD-393,BD-395` (probe local); BD-390 dw (Clearance in FMT-MANDATE-1); BD-396 dw (binds BD-400's edition) + `depends+ BD-400` | P4 +1,781; beads +156 |
| sweep | §27.19 milestone | It said "M0 builds the interpreter", but BD-234 is M1 | "library code with tests first (BD-234, M1)" | P4:§27.19 | — | +2 |
| fmt | §28.14 142-char line | A pre-existing line was over 118 characters | Rewrapped | P4:§28.14 | — | 0 |

Patched done_when lengths, all ≤ 800: BD-865 728, BD-081 666, BD-084 315, BD-230 477, BD-237 553, BD-302 545,
BD-329 784, BD-390 689, BD-396 798, BD-400 799. New edges are acyclic (gen_beads: 0 cycles). No new cross-WP warning:
BD-230 → BD-089 is a WP exit, and BD-865 → BD-059/BD-066 are an exit and an interface bead. Milestones: BD-865 M0,
BD-081/BD-084 M0, BD-230/BD-237 M1, BD-400/BD-396 M2.

## Handoffs

1. **Lead, App. H.** No hand edit is needed. FMT-ALLOCRULE-1 regenerates into H.2 from P4's register
   (`FMT-ALLOCRULE-1 | Signed G-COI-ALLOC fund-allocation rule edition | 28.11`). No `allocation_rules.toml` exists,
   so H.1 needs no row. If the lead prefers a repo registry, the row would be the one below, and BD-400 would own
   it in place of FMT-ALLOCRULE-1:

   ```
   | `registries/allocation_rules.toml` | TIMO allocation rule editions: basis, eligible funds, effective date, approver | §28.11 | `fforest-authz` G-COI-ALLOC; 318 |
   ```
2. **P3B, §17.9 (P3B.md:412).** This line conflicts with D1. At M2 the quote/reserve rows are at or below the ceiling,
   so they are built, not locked names. Replace
   "Pre-GATE-WOOD-05, quote/reserve are absent from capabilities and direct calls refuse FFOREST-REF-322."
   with
   "Before M2, quote/reserve are §29.4 locked names (FFOREST-REF-322); at M2 without a GATE-WOOD-05 pass their
   executable paths stay held (FFOREST-REF-162, BD-210)."
   BD-210 ("pre-M2 effect verb 322"; "held (162") and BD-217 ("pre-M2 -> 322") already match D1.
3. **P5, §31.8/§31.9 and BD-004.** These are already consistent. P5A:585, 600 and 608 and the BD-004 patch now say
   that rows above `verb_milestone_ceiling` exist only in BD-302's names-only table, and that 523 is the build-time
   leak. "§29.4 locked name" (P4) and "BD-302's locked-name table" (P5A) name the same artifact. Nothing more
   is needed.
4. **README interface rows.** None needed. BD-865 is reached through the WP-02 exit BD-089 by every other WP.

## Checks

`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r8_P4/verify` (final run, with the
other lanes' current files). Baseline is my lane-start ownership run (`$BUILD_SSD/tmp/r8_P4/own0.md`).

| Check | Baseline | After | Owner of any failure |
|---|---|---|---|
| assemble --out / --check | problems=0 | problems=0 | — |
| gen_registers | problems=0 | problems=0 (FMT-ALLOCRULE-1 added) | — |
| check_xrefs | — | problems=3 (FMT-FIAPAIR-1 no register row; P5A:112, P5B:228, P5B:500) | **P3A/P5** (D3 row; P5 handoff 2) |
| repro r4–r8 + appendix_d | drift=0 | drift=0 (21 scripts) | — |
| check_types | undefined=0 | undefined=0 (defined 3,114) | — |
| gen_beads | — | 605 beads, 1,928 edges, 0 cycles, 0 warnings | — |
| check_ancestry | — | 0 candidates, 0 ambiguous owners | — |
| check_edges | — | 0 | — |
| check_ownership | 7 (`verb.order` 7, none P4) | 1 (`verb.order` `schedule check` BD-361/BD-364) | **P3A** |
| VERIFY | — | 2 not clean, both owned by other lanes | — |

Lint against the backup: no new line over 118 characters and no new split backtick span. INV, ADR, JT and DESIGN label
counts are unchanged; GATE- goes from 89 to 90 (the M0 GATE-SEAL-01 mention). No failure names P4 text or a P4 bead.
