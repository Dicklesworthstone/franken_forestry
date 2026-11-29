# B3 lane WP-01a report

Lane WP-01a covers WP-01 beads BD-030 to BD-047 (18 beads). Plan snapshot `planning/snapshots/plan_final.md`, sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523 (verified before work).

- Every bead has a nine-heading description and acceptance criteria. Each acceptance starts with the plan done_when verbatim, followed by an `Added by B3:` block. Each bead has the labels `b3` and `open-b3`.
- No splits. No plan edges removed. 5 edges added (listed below).
- Decision requests: 56 rows in `planning/beads/br_lanes/B3_DECISIONS_WP-01a.tsv`, ids B3D-WP-01a-01…19, 20…36, 40…57, 60, 61. Every row is cited by an `OPEN-B3` line in each of my beads that it lists.
- Work split: the lane lead wrote BD-030, BD-031, BD-037, BD-038, BD-040 and BD-041. Two forks wrote BD-032…036 and BD-039 (units and money), and BD-042…047 (claim). The lead then added `OPEN-B3` lines to BD-032, BD-035, BD-039, BD-042, BD-044, BD-045 and BD-046 so that each decision row's bead list matches the beads that cite it.
- Scratch files are in `$BUILD_SSD/tmp/brconv/b3/WP-01a/`: per-bead `.md` and `.acc.txt`, `decisions_{A,B,C}.tsv`, `tools/`, and `check.md`.
- No code was written or compiled. Every named test is a specification for implementers.

## Beads

"Tests named" counts unit, property and xtask test names in the bead's Tests section, plus compile_fail doctests where present, plus one e2e script. Each e2e script logs NDJSON with `ts, bead, step, input_sha256, expected, observed, verdict, exit_code`.

| br id | plan id | desc bytes | tests named | edges added | splits | OPEN-B3 |
|---|---|---|---|---|---|---|
| ff-bd-030-imw | BD-030 | 34411 | 28 + compile_fail + e2e/wp01_ids.sh | none | none | 01, 02, 03, 04, 05, 06, 10, 18, 40 |
| ff-bd-031-q14 | BD-031 | 22974 | 22 + e2e/wp01_time.sh | none | none | 02, 07, 08, 09 |
| ff-bd-032-m8q | BD-032 | 23981 | 14 + 4 compile_fail + e2e/wp01_units.sh | → ff-bd-040-xmp (BD-040), → ff-bd-058-d70 (BD-058) | none | 03, 20, 21, 22, 24, 25 |
| ff-bd-033-v0u | BD-033 | 17500 | 11 + e2e/wp01_exact.sh | none | none | 22, 24, 26, 27, 29 |
| ff-bd-034-wy2 | BD-034 | 12527 | 7 + e2e/wp01_measurand.sh | none | none | 22, 23 |
| ff-bd-035-mkl | BD-035 | 16142 | 10 + 3 compile_fail + e2e/wp01_boardfeet.sh | none | none | 22, 24, 28 |
| ff-bd-036-742 | BD-036 | 18460 | 12 + 2 integration + e2e/wp01_logrules.sh | none | none | 28, 29, 33, 34 |
| ff-bd-037-94j | BD-037 | 20158 | 20 + e2e/wp01_stamps.sh | → ff-bd-040-xmp (BD-040) | none | 02, 04, 10, 11, 14, 19 |
| ff-bd-038-euc | BD-038 | 19363 | 17 + e2e/wp01_calendar.sh | → ff-bd-040-xmp (BD-040), → ff-bd-058-d70 (BD-058) | none | 02, 12, 14, 60 |
| ff-bd-039-dio | BD-039 | 24937 | 18 + 1 compile_fail + e2e/wp01_money.sh | none | none | 06, 08, 22, 24, 27, 30, 31, 32, 35, 36 |
| ff-bd-040-xmp | BD-040 | 22759 | 14 (incl. 4 xtask) + 3 compile_fail + e2e/wp01_refusals.sh | none | none | 01, 02, 13, 14, 61 |
| ff-bd-041-x1w | BD-041 | 19245 | 14 + check-caps + e2e/wp01_kernelctl.sh | none | none | 15, 16, 17 |
| ff-bd-042-8id | BD-042 | 21856 | 14 + e2e/wp01_cards.sh | none | none | 02, 05, 23, 40, 41, 42 |
| ff-bd-043-hgk | BD-043 | 23153 | 27 + compile_fail + e2e/wp01_support.sh | none | none | 02, 43, 44, 45, 52 |
| ff-bd-044-vnj | BD-044 | 28138 | 32 + e2e/wp01_claim_codec.sh | none | none | 18, 40, 46, 47, 55, 56 |
| ff-bd-045-rhb | BD-045 | 20491 | 35 + e2e/wp01_assessment.sh | none | none | 02, 40, 47, 48, 49, 50, 56, 57 |
| ff-bd-046-k6v | BD-046 | 20462 | 26 + compile_fail + e2e/wp01_family.sh | none | none | 23, 47, 51, 52 |
| ff-bd-047-lru | BD-047 | 18116 | 29 + e2e/wp01_absence.sh | none | none | 40, 47, 53, 54 |

OPEN-B3 numbers are short for B3D-WP-01a-nn.

Edges added (all `blocks`, all inside WP-01, each with a one-line reason in the child's Considerations):

- BD-032 → BD-040: raises 105, 107 and 218 through `fforest_core::refusal`.
- BD-032 → BD-058: its goldens are P-8 bytes.
- BD-037 → BD-040: raises 108 AvailabilityLookahead.
- BD-038 → BD-040: raises 118 CalendarBoundaryMismatch.
- BD-038 → BD-058: its goldens round-trip P-8 forms, and BD-058 also supplies BD-030's `SourceId` and `RegionId`.

The other beads already reach BD-040 and BD-058 through their plan parents. br_check reports no dependency cycles anywhere in the workspace.

## Handoffs

Lane lead decisions that unblock several beads:

- **02 and 40: S0 scalars with no assigned builder.** Covers `Interval<T>`, `Days`, `DayOffset`, `SeasonMask`, `SemVer`, `DistSpec`, `ProductClass`, `NotStated`, `QtyValue`, `Known`/`UnknownWhy` and `DecayLaw`. Recommended: BD-031 builds the time scalars and `Interval`, and BD-030 builds `SemVer` and `Known`/`UnknownWhy`. BD-042 builds `DistSpec`, `ProductClass` and `NotStated`, BD-047 builds `DecayLaw`, and BD-032 builds `QtyValue`.
- **01: producer cycle between BD-030 and BD-040 for refusal 110.** Recommended: BD-030 returns a typed `IdError` whose code is 110, and BD-040 implements `From<IdError> for Refusal`.
- **06: no bead builds `fforest_core::sha256`.** Recommended: BD-030. BD-039 and BD-036 need it.

To WP-01b:

- **BD-058 (P-8):**
  - Owns the P-8 goldens for `ForestTime` and `YearFraction` (row 09); BD-031 pins only the integer text forms.
  - BD-037's `Snapshot`/`DocRef` bytes and BD-038's `ZoneRulesRef`/`DayOfYear`/`PeriodRule` goldens use BD-058's codec. They name it only as `fforest_core::canonical`, because BD-058 was not yet elaborated, so please publish the encoder API name.
  - BD-032, BD-037, BD-038 and BD-046 depend on BD-058.
- **BD-700:** gets `HazardShift` if row 03 (a) is accepted, because it needs `Ratio` from BD-032.
- **BD-053 (GATE-TIME-01):** consumes BD-031's limit, 17,617/L and worst-denominator KATs, BD-037's `time::as_of_no_leak` and 108 guard, and BD-038's calendar algorithms. The tzdata capture form is row 12 and the period phases are row 60.
- **BD-049:** must register `fforest units cards`, `units map`, `units money …`, `units time show` and `units calendar show`. Until then, the `fix_cmd` for 105, 106 and 109 renders null with a repair hint, as BD-040 specifies. Its `map` must refuse 109 for log-scale recovery on unpinned editions, which BD-036's tests check.
- **BD-050 and BD-051:** BD-030's `WorldKind::join` returns `Option`, and BD-051 raises 114. `Claim::new` in BD-044 is the only place an evidence class is set; transform caps belong to BD-050 (rows 55, 42, 50).
- **BD-048:** BD-044 declares `UuTerm`, `FlipMargin`, `FlipBound` and `NotStated` as data only. BD-048 owns every check on them (row 47).
- **BD-054 (GATE-UNIT-01):** fixtures come from BD-032, BD-033, BD-035, BD-036 and BD-039. The plan does not say how the 50 planted operations in part (b) are split across beads.

To WP-00:

- **BD-006:** who writes which `refusals.toml` field for Part II rows is row 13. BD-040 extends `xtask check-refusals` in four ways: `fix_cmd` resolution against `verbs.toml`, a check that the generated row file is fresh, a check that no `fix_cmd` mutates, and a Part II coverage check.
- **BD-018:** `Arg` and the `fix_cmd` template placeholder syntax (row 61).

To other WPs:

- **WP-02:**
  - BD-064 builds anchors from committed heads; BD-030 owns the FMT-ANCHOR-1 codec (row 10).
  - BD-066 owns the FMT-CERT-1 spelling of the determinism class, `KernelRow.philox` and G-DET 220.
  - BD-073 owns `run_replicates` and exit 4 (rows 15 and 17).
  - BD-061 should reuse `Digest32::derive`, and BD-044's K0 FMT-CAS-1 root helper for edge sets over 64.
- **WP-03, BD-090:** the licence DTO split and the conflict rule in the `LicenceSet` join (row 04).
- **WP-04, BD-132:** implement BD-043's `SupportAtoms`/`AmendmentProof` traits over LandbaseView (row 44).
- **WP-08:**
  - BD-880 imports FMT-SNAP-1 using BD-037's `Snapshot::id`.
  - BD-274, BD-283 and BD-286 produce BD-045's sealed `VerifiedEvidence` (row 49).
- **WP-09:** BD-811's `explain` prefix dispatch needs the mapping from prefix to type (row 05). BD-300 validates `[[verb.arg]]`, which BD-040's `fix_cmd` check reads.
- **WP-11, BD-367:** the absence DTO wrappers, the `min_coverage` default, and the joint law for correlated repeats (rows 53 and 54).
- **WP-12, BD-391:** consumes the 308 and 330 rows; the CamelCase name for 308 is still needed (row 61).
- **WP-14, BD-441 (L-02):** not a plan dependency of BD-041. `math_path` only selects the path. Add the edge if BD-041 must call `det`.
- **WP-15, BD-479:** `BranchRef` needs a derive_key context, and its goldens are due at M0 (row 51).

Plan observations for owners:

- **§8.5 numerator bound:** "< 8.2×10²²" is below the computed worst case of 8.2143×10²² (row 07).
- **§8.5 "(u64::MAX / 133)":** this reads as ⌊u64::MAX / L⌋ = 133.
- **§10.6 Bimonthly cadence:** 61 days is one day shorter than a Jul–Aug period of 62 days.
- **App. I, 227:** its exit 6 is outside BD-040's done_when list of exit-6 codes (row 13).

Tooling note: the group C fork changed `tools/apply_bead.py` to drop the verbatim plan done_when before scanning for pointers. This matches `br_check.py`, which does the same. Pointers written by B3 are still checked.

## br_check result

I flushed with `br sync --flush-only --json` (639 issues, 2607 dependencies, no errors). Then I ran `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-01a/check.md`:

`br_check: problems=1049 (structure 1049); issues=639 tasks=618 plan_beads=618 phase=B3`

- All 1049 problems are structure problems on beads outside WP-01a that other lanes have not yet elaborated.
- There are no fidelity, graph or cycle problems anywhere.
- br_check lists only the first 400 problems, so I re-ran its own checks on the 18 WP-01a beads alone: 0 problems. That covers the nine headings in order, done_when verbatim in the acceptance, no pointers, size within 1,500–40,000 bytes, a parent epic, and dependents present.
