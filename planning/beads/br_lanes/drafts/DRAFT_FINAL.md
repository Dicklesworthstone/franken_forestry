# B3 DRAFT FINAL (combined decider)

Files: DRAFT_FINAL.tsv (78 rows), EDITS_FINAL.tsv (13), PATCHES_FINAL.tsv (7), ROUTE_FINAL.tsv (196).
Dry run: `apply_b3_batch: batch=FINAL edits=13 parts=5 patches=7 register+=78 mode=dry`. Nothing was applied.

## Counts by scope

- bead-only 64, plan+beads 12, answered 2 (FINAL-14, FINAL-24).
- The rows cover the 38 WP-20 requests, the 10 WP-14 requests and B3D-FINAL-01 to -30.
- Queue lines that only route an existing decision are ROUTE rows under their own req_ids: LEAD-21c, LEAD-19a/19c,
  LEAD-22b/22f, LEAD-09, LEAD-13, WP-09-73, WP-13-07, WP-14-11, WP-16-29, WP-15b-55, WP-06b-01 and WP-15a-19.

## Plan+beads, ranked

1. FINAL-04 (P3A). Lead ruling. `tolerances` becomes [u32; 4] with access_mm for UnitAccess only. Wedge values:
   snapping_mm = road-source CE95, rounded up to whole metres; access_mm = 800 m (Assumed).
2. WP-20-10 (P01). An absent capabilities.toml is zero rows. BD-627 owns the M0 id/beads reader.
3. WP-20-04 (P01). GATE-REG-01 compares id, target and beads, plus bridge_stage for A–H. The comparison goes in
   check-registries (override).
4. FINAL-13 (P3C). CompatibilityRow gains `reading: Option<HumanActId>`. An Instrument row with None is ignored.
5. FINAL-09 (P3A). Lead ruling (LEAD-22b order): Claims are committed first and the gate record lists the ClaimIds.
   No Claim cites the record.
6. FINAL-03 (P4). OPEN-GYM-13 gets a compiled_plan row: next power of two ≥ 2× the FS-1 golden, set before BD-366.
7. FINAL-02 (P2). A cited-only ClaimRef is not a G-WORLD join.
8. WP-20-55 (README). BD-522 becomes an interface bead, and BD-641 depends+ BD-522 (see the row below).
9. WP-20-08 (P3A, P3C). Research-track comments: built in experimental/ until a §31.8 amendment moves them here.
10. WP-20-01, -02, -05 (P01). J's target is M2. bridge_stage gains "none" (I, J). The reentry comment is widened.

## Overrides of lane options

- WP-20-04: the §5.3 comparison goes in `xtask check-registries`, following the BD-454 pattern. BD-008 is unchanged.
- WP-20-20: TrialDesignSpec.id is the FMT-TRIALDESIGN-1 TrialDesignRecord digest (B3D-WP-19-07). There is no
  separate slice digest.
- WP-20-17: an empty `changes` field fails decode with 218, as in WP-20-64.
- WP-14-47 has four changes:
  - There is no BD-329 → BD-821 edge, which would be cross-WP to a non-interface bead. BD-821 generates its help
    goldens via BD-301.
  - The ask reader goes in fforest-growth::cards::asks, not fforest-core.
  - card verify decodes GATEREC with the S0 types.
  - An incomplete explain is returned as data with exit 0.
- WP-14-51: a query beyond the voxel cap is outside the validity box and refuses 533, not 536.
- WP-14-63: option (b), written out in full.
- FINAL-01 (lead ruling): substrate rows project to profile core, and `substrate drift record` is MCP-excluded.
  This replaces B3D-WP-00-20's "substrate" profile value.

## Undecided (left for the lead or owner)

- §29.9 profile caps. The plan text gives about 207 leaf tools, against 5 × 38 = 190 non-meta slots.
  - Recommendation: finance = value, risk, market, acct and brief company (about 36); ops = forest, landbase,
    schedule and woodflow (about 40–41).
  - Fitting the rest needs a §29.9 change: a sixth profile, or excluded rows. Lead to choose.
- BD-380 cover class: StandSite has none. Recommendation: derive it from the stand's §14 forest type through the
  event-set cover table, and use Unknown when absent.
- WP-06H margin check: a file action for the lead. Add
  `$BUILD_SSD/tmp/brconv/decider/WP-06H/calc/margin.py` to `planning/repro/r4_p3b_checks.py`
  (B3D-WP-06a-113).
- B3D-WP-07b-13, 07b-16, 03-43, 03-71 and 15a-07 are left undecided as instructed. Owner action is below.

## Owner action

- B3D-WP-20-59: choose program I's company and sign FMT-REALELIG-1 RealSourceData. Recommend Rayonier standalone
  filings (CIK 0000052827, FY2024 10-K and 10-Qs), with the read-only plane only, plus an SEC contact for the user agent.
- B3D-WP-03-43, the haul reachability rule (owner value). Recommend (b): network distance on MVC-0 roads, with an
  owner-set maximum haul.
- B3D-WP-03-71: recommend (a), deciding it together with 03-43.
- B3D-WP-07b-13, the eight value contrasts. Recommend (a): 2 levers × 4 conditions, each against the strongest
  applicable BL.
- B3D-WP-07b-16, BET-GYM-1 (money: an owner-funded live agent). Recommend (a): artifact value = mean score minus
  BL-2's, with a bounded Hoeffding lower bound.
- B3D-WP-15a-07, cable and tethered cost levels (legal terms and data licences). Recommend (a): mirrored public
  tables, with the owner confirming the IAM product terms.

## NEWCODE, registries, gates

- No NEWCODE, no new registry or FMT id, and no new exit gate, so there is no gate_beads.tsv row.

README interface row (B3D-WP-20-55):

| BD-522 | §20.4/§26.6 capital program: covenants, liquidity floor, joint-draw CVaR and mandate card (WP-16, M4) | program F's first experiment (BD-641, WP-20) consumes the core capital program and never forks it (§5.3); the only WP-16 exit is the M4 closer, which reaches BD-641 through BD-649 (B3D-WP-20-55) |

## Patches

- depends+ (all acyclic, checked):
  - BD-646 → BD-349 (WP-20-09);
  - BD-641 → BD-522 (WP-20-55);
  - BD-451 → BD-454 (WP-14-62);
  - BD-175 → BD-847 (FINAL-20).
- done_when:
  - BD-235 is trimmed to 795 B and gym.gen is corrected to gym-gen (FINAL-06). The moved text goes to the
    description.
  - BD-149's close-reason wording changes (WP-06b-01).
  - BD-487: format drift becomes a whole-file 260 (WP-15a-19).
