# B3 decision drafts: lane WP-14 (wood cards, lifts, worker)

Drafter: B3 decider, 2026-11-29. The inputs were 33 requests (B3D-WP-14-01…18 and 31…45), `B3_WP-14.md` and the
WP-14 context pack. `plan_now` line numbers refer to the plan assembled on 2026-11-29
(`$BUILD_SSD/tmp/brconv/decider/WP-14/plan_now.md`).

Batch files, all in this directory:
- `DRAFT_WP-14.tsv` (33 rows)
- `EDITS_WP-14.tsv` (8 edits: P5A ×7, P2 ×1)
- `PATCHES_WP-14.tsv` (11 rows)
- `ROUTE_WP-14.tsv` (121 rows)

The dry run is clean:
`apply_b3_batch: batch=WP-14 edits=8 parts=2 patches=11 register+=33 mode=dry`.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| plan+beads | 6 | 14-11, 14-38, 14-45, 14-08, 14-07, 14-01 |
| bead-only | 27 | the other 27 |
| answered | 0 | — |

The lead does three things by hand (they are not in the batch):
1. Create four new beads: BD-821…BD-824, proposed ids, specified below. The lead assigns the final ids.
2. Remove the two br-only edges BD-452 → BD-464 and BD-452 → BD-453.
3. Edit the README.md BD-781 row (14-44).

## First: B3D-WP-14-11 (claim types). It unblocks the M0 exit, BD-330.

**Decision.** Each gate gets one primary ClaimType, written as a label on its P5A register line (the
`GATE-X | Claim: …` form that P5A already uses for GATE-INT-FSQL-02):

| Gate | ClaimType | Why |
|---|---|---|
| GATE-CARD-01a | KnownAnswer | §32.5 calls its checks known answers: GTR-190 Basic = 0.55, Sitka MOE, the Eq. 4-5 EMC value 11.9585% and BLAKE3 over 35 packs. |
| GATE-CARD-01b | Parity | Main's reader must equal the worker's FMT-CARDPARITY-1 table. |
| GATE-WORKER-01 | Discipline | It is a same-pin repeat and a reproducibility check (INV-WORKER-1). It makes no physics claim. |
| GATE-FSIM-01 | Discipline | It checks admission predicates only. |

**What follows (B3D-LEAD-09 (4)).**
- The plan now states claim, owner (32.13) and threshold (the §32.13 table) for all four gates.
- BD-007 seeds the four rows at commit 1:
  - arms: [], [KILL-SUB-CARDS], [KILL-SUB-WORKER] and [];
  - alpha null, curve [] and runs [];
  - scope strings "seed-v1", "seed-v1", "WS-KILN" and "simbridge".
- The run beads BD-453 (M0), BD-467 (M2), BD-466 (M2) and BD-820 (M4) each append their run slot with
  `xtask gate record <GATE> --register <row.toml>`. Their 240 tests stay.
- GATE-FSIM-01's register milestone "—" no longer leaves an unregistered gate pending.

**Beads unblocked.**
- BD-453 → BD-330 (the M0 exit).
- BD-466, BD-467 → BD-469.
- BD-820.
- BD-007's recomputed seed set grows by 4.

**Edits.** Four P5A register-line edits.

## plan+beads items, ranked by beads unblocked

1. **14-11.** 5 beads: BD-007, BD-453, BD-466, BD-467 and BD-820. See above.
2. **14-38 with 14-45, one P2 edit.** 6 beads: BD-032, BD-464, BD-465, BD-466, BD-462 and BD-468.
   - The §32.8 study units h, s and kW/m2, and the P5a/P5b units, have no QuantityKind. These are m²/s, J/kg, J/mol,
     s⁻¹ and m/s.
   - P2 QuantityKind therefore gains Time, HeatFlux, Diffusivity, SpecificEnergy, MolarEnergy, InvTime and Speed.
     BD-032 adds the tags.
   - Unit rows are appended by the bead that first needs them, as B3D-WP-03-37 already ruled.
   - 14-38 also pins the FMT-SURF-1 header fields:
     - InputRecord digests are the referenced objects' own digests;
     - the estimator is the study id, with dispersion None;
     - the class ceiling is ModelledUncalibrated;
     - toolchain is the rust-toolchain.toml channel, verbatim.
3. **14-08, FMT-CARDPIN-1 bytes.** 7 beads: BD-448, BD-449, BD-453, BD-464, BD-467, BD-906 and BD-019 (WP-00).
   - The manifest is P-8 JSON v1 at `corpus/fsim-seed-v1/<rev>/cardpin.json`.
   - CardPinFile.digest = derive_key("FMT-CARDPIN-1/file"). The manifest digest = derive_key("FMT-CARDPIN-1").
   - The edit to the §32.5 Pin bullet names the path, because BD-019's drift record (WP-00) reads it.
4. **14-07, analogue targets and citations.** 5 beads: BD-017, BD-447, BD-780, BD-210 and BD-800. A one-line edit
   to the P5A `target` schema comment.
5. **14-01, origin paths carry crates/.** 8 beads: BD-440…BD-446 and BD-017. A one-line edit to the P5A
   `[[lift.file]]` example.

## New beads (14-06 and 14-31). The lead creates them.

The ids are proposals; ids 821–839 are free in the map. The edges were checked with
`$BUILD_SSD/tmp/brconv/decider/WP-14/graph.py`, using beads.tsv plus every proposed edge:
- the graph stays acyclic;
- milestones come out BD-821 M0, BD-822 M2, BD-823 M3 and BD-824 M3;
- BD-452 becomes M1 and BD-454 becomes M0;
- BD-464 stays M2, once the br-only edge BD-452 → BD-464 is removed.

Edges into or out of a new bead are not in PATCHES, because assemble would reject an unknown id. Add them when you
create the beads.

### BD-821 (14-06)

- **Title:** §32.12 M0 card and ask verb rows: `substrate card show`, `card explain`, `card verify` and `ask list`
- **WP:** WP-14. **Milestone:** M0.
- **Depends:** BD-029, BD-450, BD-451, BD-453, BD-454.
- **Edge in:** BD-330 depends+ BD-821.
- **done_when (731 chars):**

  > §32.12 M0 rows fforest substrate card show, card explain, card verify and ask list are registered in
  > registries/verbs.toml (roles read, explain, read, read; B3D-WP-14-10 values) and callable with --json. card show
  > returns value, unit, basis, validity, class and source (bundle @ rev). card explain returns LawCompleteness for
  > Eq. 4-5/4-9/5-3 and joins each twin's twin_of to its upstream_asks.toml status. card verify --pin <rev> returns
  > the GATE-CARD-01a result. ask list --repo frankensim returns the §34.4 rows with status and fallback. Fixtures:
  > Sitka card show at the pin; loblolly Eq. 5-3 explain naming its missing claims; a tampered cached bundle refusing
  > 530 in card verify; an ask list round-trip of the FMT-ASK-1 golden.

### BD-822 (14-06)

- **Title:** §32.12 M2 surface verb rows: `substrate surface show` and `surface query`
- **WP:** WP-14. **Milestone:** M2.
- **Depends:** BD-464, BD-329 (the WP-09 exit, M1).
- **Edge in:** BD-469 depends+ BD-822.
- **done_when (465 chars):**

  > §32.12 M2 rows fforest substrate surface show and surface query are registered in registries/verbs.toml (role
  > read; B3D-WP-14-10 values) and callable with --json. <study> --at axis=value,… returns the FMT-SURF-1 header and
  > value, or 533 with the nearest in-box point; a header whose FrankenSim rev, worker digest or card pin differs from
  > the local pin refuses 534. Fixtures: an in-box query on the surface_2x2 golden, one out-of-box 533 and one
  > tampered-header 534.

### BD-452 narrowed (14-06; in PATCHES)

| Field | Change |
|---|---|
| title | "Card, surface and ask verb rows and `substrate card contribute --prepare` (INV-UA-1)" becomes "M1 `substrate card contribute --prepare` verb row (INV-UA-1)" |
| done_when | "§32.12 generated card/surface/ask verbs are callable with registered roles." becomes "§32.12's M1 card contribute row (role prepare) is registered and callable; the M0 card/ask and M2 surface rows are not this bead's." The result is 371 chars. |
| depends+ | BD-329 |
| BD-349 | depends+ BD-452 |
| br-only edges | The lead removes BD-452 → BD-464 and BD-452 → BD-453. Otherwise BD-464 is pulled into M1. |

The drafts BD-455…BD-458, BD-462 and BD-468 keep their edge to BD-452.

### BD-823 (14-31)

- **Title:** §32.8 WS-CHAR study (M3) or its Assumed fallback
- **WP:** WP-14. **Milestone:** M3.
- **Depends:** BD-464, BD-466, BD-468.
- **Edge in:** BD-499 depends+ BD-823.
- **done_when (621 chars):**

  > §32.8 WS-CHAR on the fs-thermal pyrolysis slab with the P5b card: outputs char_depth_mm (mm) and bark_insul_k (K)
  > over axes species, heat_flux (kW/m2), duration_s (s) and bark_mm (mm), with every omitted condition bound in
  > fixed, and a pinned FMT-SURF-1 receipt with its held-out residuals. Before its first run it appends its run slot
  > with xtask gate record GATE-WORKER-01 --register and records a same-pin repeat with identical CAS roots. If P5b
  > has not landed or the worker is unavailable (536), it records the open prerequisite and admits no surface, so
  > §21.5 stem injury stays Assumed. Out-of-box queries refuse 533.

### BD-824 (14-31)

- **Title:** §32.8 WS-STEM study (M3)
- **WP:** WP-14. **Milestone:** M3.
- **Depends:** BD-464, BD-466.
- **Edge in:** BD-499 depends+ BD-824.
- **done_when (624 chars):**

  > §32.8 WS-STEM on fs-rep-sdf and fs-geocon: outputs geom_recovery_ft3 (ft3) and nominal_bdft (bdft) over axes
  > log_class, pattern, sed_mm and sweep_mm, with every omitted condition bound in fixed, the 256³ cap measured and
  > recorded, and a pinned FMT-SURF-1 receipt with its held-out residuals. Before its first run it appends its run
  > slot with xtask gate record GATE-WORKER-01 --register and records a same-pin repeat with identical CAS roots. If
  > the worker is unavailable (536), it records the open prerequisite and admits no surface, so §17/§18 bucking and
  > recovery keep their empirical cards. Out-of-box queries refuse 533.

## README change for 14-44 (the lead edits README.md by hand)

This makes the six PATCHES edges legal: BD-456, BD-457, BD-458, BD-459, BD-462 and BD-468, each depends+ BD-781.

Old row (it occurs once in README.md):

```
| BD-781 | `fforest-cards` M2 crate unlock: `fforest-growth::cards` moves in | WP-14's M2 drafts (BD-455) and parity table (BD-906) read the moved §32.5 card reader (B3D-WP-05b-22) |
```

New row:

```
| BD-781 | `fforest-cards` M2 crate unlock: `fforest-growth::cards` moves in | WP-14's M2/M3 drafts (BD-455…BD-459, BD-461, BD-462, BD-468) and parity table (BD-906) read the moved §32.5 card reader (B3D-WP-05b-22, B3D-WP-14-44) |
```

## 14-12 and 14-13 (the lead flagged both)

**14-12. I took the lane's (a).** The WP-14 bead that first raises each §32.11 code completes its App. I row fields
(retryable, retry_after_s, the fix_cmd template from the Fix column, and the docs anchor):

| Code | Bead |
|---|---|
| 530 | BD-448 |
| 531 | BD-449 |
| 532 | BD-450 |
| 533 | BD-464 (BD-450 tests the card-analogue arm) |
| 534 | BD-464 |
| 535 | BD-465 |
| 536 | BD-463 |
| 537 | BD-451 |
| 538 | BD-460 |
| 539 | BD-460 |

BD-006 keeps code, name, exit and owner section, so no field has two writers (B3D-WP-00-07).

**14-13. I overrode the lane on the unit rows. I took its (a) for method, class and DocRef.**
- BD-449 appends the nine SI-coherent card [[unit]] rows (si "1/1"):
  - Pa;
  - kg/m³;
  - N;
  - J/m³;
  - J/kg/K;
  - W/m/K;
  - K;
  - K-1;
  - K-2.
- Why not BD-032 (the lane's choice):
  - B3D-WP-03-37 (accepted) already rules that a missing MeasUnit row is added by the bead that needs it, under
    BD-032's rules.
  - BD-449 is M0, and an edge from it to WP-01's non-interface BD-032 is not allowed.
- Method is "<pack_id>:<observation id>".
- Class: Measured for a measured table, Derived for an equation curve. A twin keeps its declared class and takes
  colour Estimated.
- DocRef is DocRef::Stored. Its cas is the CardPinFile digest, its locator is `<repo path>@<rev>#L<line>`, and its
  licence comes from the manifest's license row.

## Overrides of the lane's recommendation

| Req | Lane | Draft | Reason |
|---|---|---|---|
| 14-06 | split, with ask list at M2 | ask list stays M0 in BD-821, and BD-454 moves to M0 | §32.12 gives ask list M0. GATE-SUB-02 (M0) already reads upstream_asks.toml. BD-160 (M0) cites UA-FSIM-13 (B3D-LEAD-10). |
| 14-08 | plain BLAKE3; registries/card_pin.json | derive_key domains; `corpus/fsim-seed-v1/<rev>/cardpin.json` | Digest32 is "BLAKE3 in its format's derive_key domain" (plan_now:960; B3D-WP-00-16 style). A registries/ file would be a new registry that needs an H.1 row. |
| 14-10 | (a) | (a), with 530 added to card show/explain; contribute refuses 530/538/539, not 537; plus latency, id_discovery, next_action and dont | Show and explain read the cache. A contribution starts from a twin, so 537 cannot fire. |
| 14-13 | (b) for units | (a): BD-449 adds them | B3D-WP-03-37 precedent; no cross-WP edge to a non-interface bead. |
| 14-16 | (b): no ask at M0 | 532 names the twin (twin_of = ask); card explain joins the register | BD-454 is M0 after 14-06, so the ask comes from the register with no second table. |
| 14-17 | four southern pines at M0 | loblolly at M0; the other pines with BD-455 | FS-1 is a loblolly ownership (plan_now:370). |
| 14-34 | P-8 DraftReceipt and handoff.json | the FMT-ASK-1 row is the Drafted record; the handoff authority is an owner action | Both proposed files would be new persisted formats with no FMT id. |
| 14-35, 14-38 | worker_digest plain BLAKE3 | derive_key("FMT-STACK-1/probe-binary") | It then equals the P-11 ClosureProbe binary digest (B3D-WP-02b-18), so a surface proves which probed binary made it. |
| 14-36 | P-8 BetRecord | per-ask results in the GATE-CARD-01b record's measurements; KillAssessment.support is its digest | No new format: §36.1 already has results [name, value, met]. |
| 14-39 | (b): BD-374 pins the grid | (a): BD-465 freezes it | (b) would make a cycle, BD-374 → BD-469 → BD-466 → BD-465, plus a cross-WP edge to a non-interface bead. The three pine packs carry Eq. 4-9 claims at FrankenSim HEAD. |
| 14-40 | reuse 528 | 218 at decode; 528 only for range coverage | B3D-WP-03-20 and B3D-WP-03-64 precedent. |
| 14-43 (2) | BD-449 writes a convention row for every seed-v1 moisture axis | no blanket rows; a row only with the law fixture that needs it | Blanket rows would silently pass untagged axes and defeat 531's fail-closed rule. BD-022 keeps the format and the Sitka row (B3D-WP-00-24). |
| 14-43 (4) | new registries/card_codes.toml | no new registry; the code table travels inside the UA-FSIM-11 draft; local selectors are integer-only (539) | No M2 consumer resolves labels. If one later needs them, adding the registry needs an H.1 row, a fenced schema and an owner title in one batch. |

## Owner actions (no decision drafted; the technical parts are in the DRAFT rows)

- **14-35: the six FrankenSim sibling revs for worker-fsim.** This follows B3D-WP-02a-28 and B3D-WP-00-31.
  - My recommendation: the owner names one commit per sibling whose vendored export builds `cargo build --locked`
    against f2cc89fb's Cargo.lock unchanged. The owner pushes or bundles each one (P-10). The lead records them in
    FF-SIM-00's export revs.
  - Waiting on it:
    - BD-463 builds;
    - then BD-464, BD-465, BD-466, BD-906 and BD-467 (GATE-CARD-01b and GATE-WORKER-01);
    - BD-820.
  - Until then, BD-463 records 536.
- **14-34 (4): what counts as authorized handoff evidence for Drafted → Sent.**
  - My recommendation: a §12.4 VerifiedHumanAct by a registered human_keys.toml key whose body names the ask id,
    the patch_sha256 and the recipient. It would be cited by a new optional FMT-ASK-1 field, `handoff`, required
    from Sent on. That is a small P5A §34.4 schema edit, which the lead would add with the owner's ruling.
  - Waiting on it: any ask reaching Sent, BET-B1-3's 12-week clock, and the M2 KILL-SUB-CARDS assessment (BD-467,
    BD-469).
  - Until then, only the lead sets Sent, by hand.
- **14-42: the home of the Eq. 4-5 sorption adapter (OPEN-FSIM-EMC, FrankenSim's owner).**
  - My recommendation: an fs-porous sorption-closure input built from the Eq. 4-5 card coefficients, not a GAB fit.
  - Waiting on it: landing BD-462's and BD-468's drafts upstream.
  - The local path stays fail-closed (535; empirical kiln envelope).

## Not decided

None. Every request has a concrete draft.

## Self-checks

- Every EDITS `old` occurs once in its part, and the edits are simulated in file order. New lines are at most
  110 chars. No backticked CamelCase was added. The P2 and P5A target edits sit inside fenced blocks.
- PATCHES: BD-452's title and done_when old strings each occur once, and its done_when after the patch is 371 chars.
  Every depends+ is new and acyclic (graph.py, with all proposed edges and the new beads included).
- ROUTE has a row for every bead whose description changes. Cross-WP rows: BD-007, BD-017 and BD-019 (WP-00);
  BD-032 and BD-041 (WP-01); BD-160 and BD-780 (WP-05); BD-210 (WP-06); BD-800 (WP-11).
