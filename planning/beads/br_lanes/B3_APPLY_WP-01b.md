# B3 apply pass, lane WP-01b

Lane WP-01b applied the lead decisions in `planning/beads/B3_DECISIONS.md` to its 18 beads, following
`planning/beads/br_lanes/MO_B3_APPLY.md`. There were three passes, each taking its rows from
`python3 -I planning/tools/b3_route.py --lane WP-01b`:

- **Pass 2** applied 58 rows: the 27 WP-01b requests and the WP-01a requests that touch these beads.
- **LEAD-03 pass** applied 7 rows: requests B3D-WP-01b-28 to -31, plus three B3 calls the lead confirmed under
  -31 (BD-654, BD-700, BD-734).
- **LEAD-06 pass** applied 4 rows: B3D-WP-01b-32 (BD-049, BD-050) and B3D-LEAD-06 (BD-050, BD-813).

Each decision is a `LEAD DECISION <req_id>` bullet in its bead's Pinned specifics. Scope, Interfaces, Tests and
the "Added by B3" acceptance were updated to match, and each decided refusal code has a named test. Every hook
states its trait signature and implementer. Decided `OPEN-B3` lines were removed. Provenance has a "Lead decisions
folded" line, plus "batch LEAD-03" or "batch LEAD-06" notes on the beads those passes changed.

Every Acceptance section starts with "Plan done_when (verbatim): " followed by the current
`planning/beads/beads.tsv` done_when. For BD-049 and BD-050 that is the done_when the lead patched in LEAD-06. br's
acceptance_criteria uses the same text. Every description passes the lane lint: nine headings in order, no banned
"see/per §" pointers, and a size between 1.5 and 40 KB. Sizes run from 13.1 KB (BD-813) to 39,956 bytes (BD-050).

## Per bead

| Bead | Requests folded | Route rows: pass 2 / LEAD-03 / LEAD-06 | OPEN-B3 left | Label `open-b3` | Note |
|---|---|---|---|---|---|
| BD-048 | 01a-40, 01a-47, 01b-01, 01b-02, 01b-03 | 4 (01a-40, 01a-47, 01b-01, 01b-03) / 0 / 0 | none | removed |  |
| BD-049 | 01a-05, 01a-41, 01a-55, 01b-04, 01b-05, 01b-28, 01b-32 | 5 (01a-05, 01a-41, 01a-55, 01b-04, 01b-05) / 1 (01b-28) / 1 (01b-32) | none | removed (LEAD-06) | done_when and title patched by the lead (LEAD-06) |
| BD-050 | 01a-41, 01a-42, 01a-48, 01a-49, 01a-50, 01a-52, 01a-55, 01a-57, 01b-04, 01b-07, 01b-28, 01b-29, 01b-32, LEAD-06, 01b-06 (answered by 01a-55) | 9 (01a-41, 01a-42, 01a-48, 01a-49, 01a-50, 01a-52, 01a-55, 01a-57, 01b-07) / 2 (01b-28, 01b-29) / 2 (01b-32, LEAD-06) | none | removed (LEAD-03) | done_when and title patched by the lead (LEAD-06); 39,956 B |
| BD-051 | 01a-48, 01a-56, 01a-57, 01b-05, 01b-08, 01b-09, 01b-10, LEAD-01 | 8 (01a-48, 01a-56, 01b-05, 01b-08, 01b-09, 01b-10, LEAD-01) / 0 / 0 | none | removed |  |
| BD-052 | 01b-11, 01b-12, 01b-13, LEAD-01 | 4 (01b-11, 01b-12, 01b-13, LEAD-01) / 0 / 0 | none | removed | 02a-02 line removed in pass 2 (01b-13 pins the context) |
| BD-053 | 01a-07, 01a-12, 01a-60, 01b-14, 01b-15, 01b-16 | 6 (01a-07, 01a-12, 01a-60, 01b-14, 01b-15, 01b-16) / 0 / 0 | none | removed |  |
| BD-054 | 01a-32, 01b-16, 01b-28 | 2 (01a-32, 01b-16) / 0 / 0 | none | removed | not routed; consumer edit for 01b-28, edge BD-054 → BD-050 added in LEAD-03 |
| BD-055 | 01b-09, 01b-16 | 1 (01b-16) / 0 / 0 | none | removed |  |
| BD-056 | 01a-44, 01a-45, 01b-16, 01b-17 | 4 (01a-44, 01a-45, 01b-16, 01b-17) / 0 / 0 | none | removed |  |
| BD-057 | 01a-52, 01b-16 | 2 (01a-52, 01b-16) / 0 / 0 | none | removed |  |
| BD-058 | 01a-06, 01a-09, 01a-18 | 2 (01a-09, 01a-18) / 0 / 0 | 03-21, 03-45 | kept |  |
| BD-059 | 01b-18 | 1 (01b-18) / 0 / 0 | none | removed |  |
| BD-653 | 01a-08, 01a-22, 01b-19 | 3 (01a-08, 01a-22, 01b-19) / 0 / 0 | none | removed | 02a-02 line removed in pass 2 (01b-19 pins the context) |
| BD-654 | 01b-20, 01b-31 | 1 (01b-20) / 1 (01b-31) / 0 | none | removed |  |
| BD-700 | 01a-03, 01b-21, 01b-22, 01b-23, 01b-24, 01b-30, 01b-31, LEAD-01 | 3 (01b-22, 01b-23, LEAD-01) / 2 (01b-30, 01b-31) / 0 | none | removed (LEAD-03) |  |
| BD-733 | 01b-25 | 1 (01b-25) / 0 / 0 | none | removed |  |
| BD-734 | 01b-26, 01b-31 | 1 (01b-26) / 1 (01b-31) / 0 | none | removed (LEAD-03) | 02a-02 line removed in pass 2 (01b-26 pins the context) |
| BD-813 | 01b-27, LEAD-06 | 1 (01b-27) / 0 / 1 (LEAD-06) | none | removed (LEAD-06) | 02a-02 line removed in pass 2 (01b-27); 02b-03 line removed in LEAD-06 |

Route rows applied: 58 of 58 (pass 2), 7 of 7 (LEAD-03) and 4 of 4 (LEAD-06). Request ids drop
the `B3D-WP-` or `B3D-` prefix. All 18 beads match br: each description equals its applied file byte for byte, and
each `open-b3` label matches the remaining `OPEN-B3` lines. Only BD-058 keeps the label.

## LEAD-06 pass

- **B3D-WP-01b-32** (BD-049, BD-050). The lead had already patched both done_whens and titles in br and in
  `beads.tsv`, and added the BD-036 → BD-050 edge. This pass made each bead's text match.
  - **BD-049:**
    - The Acceptance section quotes the narrowed done_when.
    - The OPEN-B3 -32 line became a `LEAD DECISION B3D-WP-01b-32` bullet.
    - Scope gains an "Input range" step: `apply_card` refuses 210 at `domain.input`. There is a new test,
      `apply_card_outside_input_range_210`, and a new e2e fixture, `value_out_of_range.json`.
    - Interfaces now records that BD-036 and BD-054 depend on BD-050 for `map`.
    - Every remaining BD-049 test is covered by the narrowed done_when. The claim-level tests had already moved to
      BD-050 verbatim in the LEAD-03 pass, so none had to move this time.
  - **BD-050:**
    - The Acceptance section quotes the extended done_when.
    - There is a new `LEAD DECISION B3D-WP-01b-32` bullet.
    - Interfaces names BD-036 and BD-054 as consumers of `map`.
- **B3D-LEAD-06** (BD-050, BD-813).
  - **BD-050:** the NL-6 enum is now `IdentificationFallback { ManskiBounds, PartialIdentification }`, with field
    `fallback: Option<IdentificationFallback>`. The rename covers the code block, the NL-6 text, the tests, the
    Considerations and a new `LEAD DECISION B3D-LEAD-06` bullet.
  - **BD-813:**
    - The OPEN-B3 02b-03 line is gone, replaced by a `LEAD DECISION B3D-LEAD-06` bullet: FMT-RATIFY-1 holds no key,
      and ratification signing stays in M2, gated on OPEN-AUTH-1.
    - The Considerations note that the S0 `Signature` type stays key-free.
    - `open-b3` lifted.
- **BD-050 size.** With the done_when extended, BD-050 reached 40,565 bytes. To bring it back under the cap, I
  shortened four Pinned bullets (-28, -29, -32, LEAD-06), keeping their exact values, and two lines elsewhere. It is
  now 39,956 bytes. No requirement was dropped. Any further addition to BD-050 needs a split or more trimming.

## Points for the lead

- **BD-049 "input range" (a B3 reading; no new request).** The narrowed done_when says "a value outside the card's
  input range refuses 210 with domain.input". Neither the plan nor B3D-WP-01b-32 says which card field holds that
  range. BD-049 reads it as:
  - the `ValidityBox` `Range` on `AxisKey::Measurand(card.from)`, when the card declares one;
  - and, for `Table` and `Curve`, the span from the first to the last knot (no extrapolation);
  - with closed bounds compared on exact values.

  The bead marks this as a B3 reading in Scope and Considerations. If a different field is meant, please say so.
- **Signature.** Decision -28 wrote `map(claim, card) -> Claim`. The beads use the pinned
  `-> Result<Claim, Refusal>`, which -32 confirms.
- **BD-053.** The decided lag grid is deterministic, so the Philox stream draws nothing for it. The bead still
  lists BD-029 as a dependency, because `xtask gate record` needs it.

## Requests still open

- **B3D-WP-03-21 and B3D-WP-03-45** (BD-058). Neither is in the register yet, so their lines stay, and BD-058 keeps
  `open-b3`.
- **B3D-WP-02a-02 and B3D-WP-02b-03** are decided in batch WP-02. No WP-01b bead carries an `OPEN-B3` line for
  either:
  - LEAD-06 rules that 02b-03 does not cover BD-813.
  - The 02a-02 lines in BD-052, BD-653, BD-734 and BD-813 were removed in pass 2, because each bead's own decision
    pins its context:
    - BD-052: `FMT-ENV-1/noclaim-template`;
    - BD-653: `FMT-DISCOUNT-1/inputs`;
    - BD-734: `FMT-REALELIG-1/scope`;
    - BD-813: `FMT-RATIFY-1/plan-line`.

## Finish checks (LEAD-06 pass)

- Before editing, `br show` was checked: the lead's done_when and title patches for BD-049 and BD-050 were present,
  and BD-036 already depended on BD-050. No dependency was added in this pass.
- `br sync --flush-only --json`: 639 issues, 2,677 dependencies and 2,104 labels exported, with no errors.
- `python3 -I planning/tools/br_check.py --workspace . --phase B3`, written to
  `$BUILD_SSD/tmp/brconv/b3/WP-01b/check_apply.md`: it reports 505 structure problems, and no row names any
  WP-01b bead.
- For all 18 beads, br's description equals the applied file, the acceptance prefix is the current done_when, and
  the label matches. The BD-049 and BD-050 titles are the lead's patched titles.
- Scratch files are in `$BUILD_SSD/tmp/brconv/b3/WP-01b/`:
  - the applied descriptions, in `apply/<id>.md`;
  - the done_whens from before LEAD-06, in `apply/BD-049.donewhen_pre06.txt` and
    `apply/BD-050.donewhen_pre06.txt`;
  - the LEAD-06 edit scripts: `edit6.py`, `trim050.py` and `reflow6.py`;
  - the lint script `lint2.py`;
  - the state check `verify3.py`.
