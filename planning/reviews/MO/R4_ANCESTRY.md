# Task: resolve bead ancestry and ownership gaps (continue an interrupted pass)

The bead DAG is syntactically sound but semantically under-connected (planning/reviews/VALIDATION_PROBE_R3.md
§1.3, §7.3, §9). planning/beads/check_ancestry.py reports candidate missing edges: a bead's done_when names a type,
format, refusal or gate whose owning bead (by title) is not an ancestor, or a bead builds a § whose code uses such a
type. A first batch of 17 edges is already appended to planning/beads/lead_patches.tsv (rows tagged "R4 ancestry");
the pre-pass originals are in $BUILD_SSD/tmp/anc_r4/orig/ and helper tools in $BUILD_SSD/tmp/anc_r4/tools/
(read them; reuse if sound).

Read first: planning/beads/README.md (ranges, exit beads, named interface beads: a bead may depend on another WP's
internal bead only if it is a named interface bead or an exit bead; gen_beads.py warns otherwise), and
planning/reviews/BEADS_REFRESH_R2b.md (mechanism: field patches appended to planning/beads/lead_patches.tsv with
columns id, field, old, new, reason; `depends+` adds edges; new beads are rows in the owning
planning/beads/beads_WP-NN.tsv at free ids in the WP's range).

1. Run `python3 -I planning/beads/check_ancestry.py --plan planning/snapshots/plan_R4_input.md --out
   $BUILD_SSD/tmp/anc_r4/anc.md` and decide every remaining candidate by reading the user bead's done_when
   and the cited plan text: (a) add the edge when the bead truly builds on or tests the owner's output — route a
   cross-WP edge through the owner WP's exit bead when timing allows, or propose the owner as a named interface bead
   (lead item; do not edit README.md); (b) otherwise append a reviewed non-dependency to
   planning/beads/ancestry_allow.tsv (bead, name, reason).
2. Add every remaining edge of the probe's §7.3 table unless you find it wrong (say why).
3. New owner beads for the two ownership gaps — `registries/claim_ceiling.toml` and G-CEIL-1 (FFOREST-REF-492), and
   §30.6 P-8 canonical JSON — each in the right WP with an outcome done_when ≤ 800 characters citing its section;
   wire their users to them.
4. Single-owner rulings by narrowing duplicated done_whens: BD-449/460; BD-502/503/504 (lost-reply recovery);
   BD-052/303; BD-489/402. Fix BD-065's six-field SegmentKey vs seven §10.6 fields from the current plan text.
5. The ambiguous owners the checker lists: one owner per name (the bead whose title most directly builds it);
   narrow the other titles so the name is introduced once.

After each batch run `python3 -I planning/beads/assemble_beads.py planning/beads`, `python3 -I
planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md` (exit 0, 0 warnings, 0 cycles) and
the checker. Target: 0 candidates. Never delete files; do not edit plan parts, P7_lead.md, gate_beads.tsv or
README.md. Write planning/reviews/BEADS_ANCESTRY_R4.md (edges by WP, allow rows by reason class, new beads,
narrowed done_whens, lead items, final checker outputs). DONE line: `ANCESTRY R4 DONE planning/reviews/BEADS_ANCESTRY_R4.md`
