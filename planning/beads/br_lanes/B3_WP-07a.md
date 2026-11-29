# B3 lane WP-07a: report

Lane WP-07a elaborated the 21 WP-07 beads BD-230, BD-231, BD-233…BD-248 and BD-250…BD-252 against
`planning/snapshots/plan_final.md` (sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523), using
the context pack `$BUILD_SSD/tmp/brconv/packs2/WP-07.md`. WP-07b's beads (BD-253…BD-267, BD-269,
BD-730, BD-732, BD-881, BD-882) were not edited. Scratch descriptions, tools and logs are in
`$BUILD_SSD/tmp/brconv/b3/WP-07a/`.

## Beads

| br id | plan id | desc bytes | tests named | edges added | splits | OPEN-B3 |
|---|---|---|---|---|---|---|
| ff-bd-230-x6tb | BD-230 | 34491 | 36 unit/property + e2e/gym_wire_m1.sh | BD-230 -> BD-229 (WP-06 exit; §19.9 PriceProcess/Clearing/Cadence and §15.4 Action types) | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-10, B3D-WP-07a-11, B3D-WP-07a-12, B3D-WP-07a-13, B3D-WP-07a-14, B3D-WP-07a-16, B3D-WP-07a-18, B3D-WP-07a-20, B3D-WP-00-07, B3D-WP-01a-14, B3D-WP-01a-61, B3D-WP-02b-01, B3D-WP-02b-03 |
| ff-bd-231-xwzi | BD-231 | 21388 | 29 unit/property + e2e/env_f1_f9.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-03, B3D-WP-07a-10, B3D-WP-07a-15, B3D-WP-07a-16, B3D-WP-07a-17, B3D-WP-07a-21 |
| ff-bd-233-i73i | BD-233 | 20984 | 24 unit/property + e2e/env_f10_f15.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-03, B3D-WP-07a-18, B3D-WP-07a-19, B3D-WP-07a-20, B3D-WP-07a-21, B3D-WP-01a-16, B3D-WP-01b-19, B3D-WP-02a-11, B3D-WP-02a-19, B3D-WP-02a-20 |
| ff-bd-234-xks4 | BD-234 | 18834 | 26 unit/property + e2e/policy_check.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-11, B3D-WP-07a-15, B3D-WP-07a-16, B3D-WP-07a-17, B3D-WP-07a-22, B3D-WP-07a-23 |
| ff-bd-235-7dqf | BD-235 | 21739 | 34 unit/property + e2e/gym_worlds.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-25, B3D-WP-07a-26, B3D-WP-07a-27, B3D-WP-07a-28, B3D-WP-02b-01 |
| ff-bd-236-fmvg | BD-236 | 19900 | 21 unit/property + e2e/gym_market_worlds.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-03, B3D-WP-07a-27, B3D-WP-07a-28, B3D-WP-07a-29, B3D-WP-07a-30, B3D-WP-07a-31 |
| ff-bd-237-19v2 | BD-237 | 17956 | 15 unit/property + e2e/sealer.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-27, B3D-WP-07a-32, B3D-WP-02b-01, B3D-WP-02b-02, B3D-WP-02b-03, B3D-WP-02b-06, B3D-WP-02b-19 |
| ff-bd-238-3xk3 | BD-238 | 14659 | 22 unit/property + e2e/gym_baselines.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-03, B3D-WP-07a-33, B3D-WP-07a-34, B3D-WP-07a-35, B3D-WP-07a-36 |
| ff-bd-239-wc53 | BD-239 | 16887 | 25 unit/property + e2e/gym_score.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-03, B3D-WP-07a-27, B3D-WP-07a-30, B3D-WP-07a-37, B3D-WP-07a-38, B3D-WP-07a-39 |
| ff-bd-240-z3s5 | BD-240 | 24024 | 33 unit/property + e2e/gym_confirm.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-31, B3D-WP-07a-39, B3D-WP-07a-40, B3D-WP-07a-41, B3D-WP-07a-42, B3D-WP-07a-43, B3D-WP-02b-01, B3D-WP-02b-06 |
| ff-bd-241-5xiy | BD-241 | 21272 | 22 unit/property + e2e/gym_runtime.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-21, B3D-WP-07a-24, B3D-WP-07a-62, B3D-WP-07a-75, B3D-WP-02a-20, B3D-WP-02b-13 |
| ff-bd-242-xt6w | BD-242 | 21983 | 41 unit/property + e2e/detectors.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-43, B3D-WP-07a-45, B3D-WP-07a-46 |
| ff-bd-243-cw0b | BD-243 | 17273 | 31 unit/property + e2e/ka_local.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-03, B3D-WP-07a-47 |
| ff-bd-244-xfvn | BD-244 | 18403 | 26 unit/property + e2e/planted.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-02, B3D-WP-07a-48 |
| ff-bd-245-k90n | BD-245 | 16427 | 21 unit/property + e2e/gym_verbs.sh | none | none | B3D-WP-07a-02, B3D-WP-07a-39, B3D-WP-07a-42, B3D-WP-07a-49, B3D-WP-07a-50, B3D-WP-01b-05, B3D-WP-02a-15, B3D-WP-02b-06 |
| ff-bd-246-v094 | BD-246 | 16457 | 18 unit/property + e2e/sim_world.sh | none | none | B3D-WP-07a-01, B3D-WP-07a-50, B3D-WP-07a-51, B3D-WP-07a-52, B3D-WP-07a-53, B3D-WP-01b-05, B3D-WP-01b-26, B3D-WP-02a-15, B3D-WP-02b-03 |
| ff-bd-247-n9ld | BD-247 | 12694 | 12 unit/property + e2e/gate_posctl.sh | BD-247 -> BD-241 (record logs actual §27.14 workload measured by BD-241) | none | B3D-WP-07a-02, B3D-WP-07a-60, B3D-WP-00-12, B3D-WP-00-13, B3D-WP-02b-06, B3D-WP-02b-11 |
| ff-bd-248-rgqu | BD-248 | 11001 | 10 unit/property + e2e/fs1_value_nipf.sh | none | none | B3D-WP-07a-61, B3D-WP-01b-21, B3D-WP-01b-22 |
| ff-bd-250-tvqh | BD-250 | 11686 | 9 unit/property + e2e/gate_ka01.sh | none | none | B3D-WP-07a-03, B3D-WP-07a-62, B3D-WP-00-12, B3D-WP-00-13, B3D-WP-02b-11 |
| ff-bd-251-lsca | BD-251 | 12931 | 15 unit/property + e2e/gate_tv01.sh | none | none | B3D-WP-07a-02, B3D-WP-07a-33, B3D-WP-07a-63, B3D-WP-00-12, B3D-WP-02b-11 |
| ff-bd-252-cmco | BD-252 | 15064 | 15 unit/property + e2e/gate_seal_m1.sh | none | none | B3D-WP-07a-32, B3D-WP-07a-64, B3D-WP-02b-05, B3D-WP-02b-09, B3D-WP-02b-10, B3D-WP-02b-11 |

Notes on the table:
- **tests named** counts the distinct unit, golden, property and fuzz test names in each bead's ## Tests
  section, plus its e2e script. Each e2e script logs NDJSON lines with ts, bead, step, input_sha256, expected,
  observed, verdict and exit_code. It runs with `FF_E2E_LOG=target/e2e/<name>.ndjson bash e2e/<name>.sh`.
- **OPEN-B3** lists every request id the bead cites: this lane's B3D-WP-07a-nn and existing ids from other lanes.
- There are no splits.
- Every bead carries the labels `b3` and `open-b3`. Every acceptance is the plan done_when verbatim, followed by
  "Added by B3:".

## Decision requests

`planning/beads/br_lanes/B3_DECISIONS_WP-07a.tsv` has 52 rows: B3D-WP-07a-01…03, 10…43, 45…53, 60…64 and 75.

The unused numbers 04–09, 44, 54–59 and 65–74 were unfilled parts of reserved ranges. No request is missing.
Every row is cited by at least one bead.

By kind:

| Kind | Count | Ids |
|---|---|---|
| unpinned | 41 | all others |
| milestone | 6 | 19, 28, 33, 37, 49, 52 |
| producer | 3 | 43, 51, 75 |
| unowned | 1 | 17 |
| contradiction | 1 | 24 |

Three requests block most of the WP and should be decided first:
- **B3D-WP-07a-01**: the fforest-gym M1 module map and its layers.toml rows.
- **B3D-WP-07a-02**: the micro-basket world and the M1 task row that every M1 gym gate runs on.
- **B3D-WP-07a-03**: the KA freeze manifest format and the strict-ancestry check.

## Edges added

- **BD-230 (ff-bd-230-x6tb) → BD-229 (ff-bd-229-bc0v, WP-06 exit, M1).** BD-230 needs the §19.9 `PriceProcess`,
  `Clearing` and `Cadence` types and §15.4 `Action`.
- **BD-247 (ff-bd-247-n9ld) → BD-241 (ff-bd-241-5xiy, same WP).** The POSCTL-01 record must log the actual
  §27.14 workload, and BD-241 is what measures it.

`br dep cycles` is empty after both edges. No plan edge was removed.

## Handoffs

### To WP-07b

- **BD-732**: freeze the KA manifest in the format asked for by B3D-WP-07a-03. The manifest needs:
  - the KA-12 quadrature nodes and grid, KA-2's hazard, KA-3's predicate domain, KA-4's MC tolerance and the
    local-run argv (B3D-WP-07a-47);
  - the KA-8/KA-9 fixtures, which BD-231 and BD-233 consume;
  - the PX-14 nulls and the planted-corpus digests that BD-244 consumes (B3D-WP-07a-48).
- **BD-730**: BD-244's PX-14, BD-247's POSCTL and BD-240's promotion rule all use its bounded test.
- **BD-253, BD-254, BD-255**: consume BD-244's PX, NC and foil corpus.
  - The foil "registered reference", seed set and tolerance field are B3D-WP-07a-48.
  - The detector statistic and the Disposition on firing are B3D-WP-07a-45 and -46.
- **BD-256**: the GATE-GYM-POWER-01 record should supply the bounded design n and the witness that BD-247 cites
  (B3D-WP-07a-60). It also consumes BD-240's power register; the field for the design gap g is
  B3D-WP-07a-40.
- **BD-258**: BL-6's M1 certificate is B3D-WP-07a-33.
- **BD-259**: can cite BD-242's PX-05 exercise of the DBH, BA and SDI ceilings.
- **BD-262**:
  - It re-runs POSCTL on FS-1, so B3D-WP-07a-60 applies to it too.
  - COST-01 consumes BD-242's recorded detector share d and BD-241's per-request cost records.
- **BD-265**: consumes BD-245's gym verbs and BD-250's GATE-GYM-KA-01 record.
- **BD-269**:
  - JT-M1-GYM runs on BD-245's rows.
  - JT-M1-ORIENT's `world open --sim` comes from BD-246.
  - The idrefs consumer row BD-252 → BD-269 already holds. The forward-note rows BD-235 → BD-882 and
    BD-247 → BD-262 need no edge.
- **BD-240 / BD-242 ordering**: BD-240's pre-admission screening needs BD-242's relabel predicate, but BD-242
  depends on BD-240. B3D-WP-07a-43 recommends a hook that fails closed until the predicate exists.
- **Possible BD-240 → BD-241 edge**: fork A suggested it, since confirmation executes through BD-241's runtime.
  I did not add it; the edge needs the lead's decision.

### To WP-00

- **BD-006**: BD-230's 601–628 rows feed it (B3D-WP-07a-13; see also B3D-WP-00-07 and B3D-WP-01a-13).
- **BD-005**: `registries/layers.toml` needs the gym module paths (B3D-WP-07a-01).
- **BD-007**: the FMT-GATE-1 rows for GATE-GYM-KA-01, -TV-01, -POSCTL-01 and GATE-SEAL-01 (M1) need an author
  (B3D-WP-02b-11).

### To WP-01

- **BD-030, BD-813, BD-059**: BD-246 needs a `fforest-core::authz` M1 subset in WP-01's S0 crate: SimAuthority,
  HumanRoot, HumanAuthorityToken, TypedIntent, EpisodeRelease, PreparedEffect and ReleaseAuthority
  (B3D-WP-07a-51).
- **BD-040**: B3D-WP-07a-52 recommends adding 304 and 329 to its M0 bootstrap refusal rows, so that BD-246's M1
  library-level tests can use them.

### To WP-02

- **BD-086**: BD-252 adds the M1 `full` rows to `registries/attacks.toml` (B3D-WP-07a-64; predicate grammar and
  codes are B3D-WP-02b-09).
- **BD-081**: BD-237 re-runs its frozen protocol fixtures unchanged from
  `fforest-gym/tests/fixtures/sealer_protocol/`.
- **BD-865**: three receipt contents have no field in the frozen ReceiptCore: target triple and build
  (B3D-WP-07a-24), detector statuses (B3D-WP-07a-46) and the sealed-detail record (B3D-WP-07a-39). The fix is a
  v2 receipt or a separate record.
- **BD-088**: B3D-WP-07a-75 asks who owns the det-only scanner that BD-241 and BD-088 both need. BD-088 sits
  downstream of BD-241, so sharing the scanner would create a cycle (see also B3D-WP-02b-13).

### To WP-05

- **BD-163**: BD-242 consumes all six `GrowthDetectorKind` findings on `RegimeContrast.detectors`. Its match is
  exhaustive, so a seventh kind will break it.

### To WP-06

- **BD-220**: `fforest decision whatif` (BD-245, M1) returns a DecisionCard, but BD-220 is M2. B3D-WP-07a-49
  recommends an M1 DecisionCard subset that BD-229 depends on.
- **BD-229**:
  - The BD-230 → BD-229 edge makes the whole gym chain wait for the WP-06 exit. A WP-06 interface bead for just the
    §19.9 types would unblock it.
  - WP-06 should say whether it supplies canonical codecs for `PriceProcess` and `Clearing`.
- **BD-208**: `MinCostWelfare` clearing, needed for the KILL-GYM-5 league worlds, is M2 (B3D-WP-07a-29).
- **BD-886**: BD-241's per-request cost records are candidate inputs for KILL-GROW-COST.

### To WP-08

- **BD-270**: validates every WP-07 gate record (BD-247, BD-250, BD-251, BD-252).
- **testpit**: hosts the KA loader (BD-243) and the cross-target KA run (BD-250).

### To WP-09

- **BD-300, BD-301**: validate and generate the 19 gym rows plus `decision whatif` (BD-245) and the six
  world/effect rows (BD-246). The row values are B3D-WP-07a-50 and B3D-WP-07a-53. BD-300 must also match BD-235's
  flux spelling and validity context (B3D-WP-07a-25).
- **BD-315**: G-CEIL-1 must refuse 492 when an `fs1-value-nipf` receipt is presented as robust headroom
  (BD-248).

### To WP-10

- **BD-340**: match the M1 GATE-SEAL-01 record (BD-252) by its scope tuple, or re-run on the wedge host.

### To WP-11

- **BD-351, BD-353, BD-358**: `PlanCertificate` supersedes BL-6's M1 certificate at M2 (B3D-WP-07a-33).
- **BD-380, BD-382, BD-475, BD-368**: replace the M1 fixtures for the disturbance, insurance and regulatory paths,
  and the M1 requirement sources (B3D-WP-07a-28, B3D-WP-07a-37).

### To WP-12

- **BD-390**: consume BD-246's M1 authz subset and goldens unchanged, or take them over (B3D-WP-07a-51).
- **BD-391**: the 304 and 329 rows are needed at M1 (B3D-WP-07a-52).
- **BD-399**: define FMT-SCORECARD-1 `authority_load` so it is compatible with BD-246's M1 score card
  (B3D-WP-07a-53).

### To the lead

- Decide B3D-WP-07a-01, -02 and -03 first.
- Milestone decisions: B3D-WP-07a-19 (obligations crate), -28 (disturbance, insurance and regulatory paths), -33
  (BL-6 certificate), -37 (requirements), -49 (DecisionCard) and -52 (304/329). Each names an M1 WP-07 bead that
  needs an M2 producer.
- **B3D-WP-07a-27 (sealing risk)**: the plan derives the Philox key from a public tuple only. Unless the plan pins
  how the secret seed root enters the key, anyone could regenerate sealed truth (see also B3D-WP-01a-16 and
  B3D-WP-02a-19).
- Gym-lead values are needed for:
  - OPEN-GYM-5, the BL-2 card (B3D-WP-07a-34);
  - OPEN-GYM-15, BL-NIPF (B3D-WP-07a-61);
  - OPEN-GYM-1, the WeightedFamily grant (B3D-WP-07a-41);
  - the league worlds and the probes (B3D-WP-07a-29, -30).
- The OPEN-DATA-9 owner must pick the egress confinement mechanism by M1 month 6 (B3D-WP-07a-64).
- Housekeeping: fork A left an empty scratch file, `$BUILD_SSD/tmp/brconv/b3/WP-07a/BD-230.added.txt.tmp`.
  It is harmless, and RULE 1 means it was not deleted.

## br_check result

Commands run:
- `br sync --flush-only --json`
- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-07a/check.md`

Summary line: `br_check: problems=754 (fidelity 27, structure 727); issues=639 tasks=618 plan_beads=618 phase=B3`.

None of the 754 rows names a WP-07 bead: there are 0 fidelity, 0 structure and 0 graph rows for this lane's 21
beads. The remaining rows belong to other lanes or to beads not yet elaborated. `br dep cycles` reports 0 cycles.
