# B3 decider draft — WP-15a (FS-2 landbase, wood, risk contrast, carbon, sovereignty, field import)

This draft decides 42 of the 43 open requests in `B3_DECISIONS_WP-15a.tsv`. Request 07 is owner scope only, so it is listed under Owner action and has no DRAFT row. It is planning only: nothing has been applied to the plan, the beads, br or the register. The dry run (`python3 -I planning/tools/apply_b3_batch.py --batch WP-15a --drafts … --edits … --patches …`, no `--apply`) is clean.

AGENTS.md does not exist at the project root. The drafter followed ~/AGENTS.md, which the applicable CLAUDE.md points to, together with `MO_B3_DECIDER.md` and its Addendum.

Coupled lane: WP-15b (BD-488…BD-499, BD-543, BD-544, BD-582, BD-804, BD-805) files its own requests later. This draft decides nothing that belongs only to those beads. Where a WP-15a decision forces a change on one of them, it is a ROUTE row and a hand-off note below. The one exception is the BD-582 edge reversal of 15a-56, which is a PATCHES row because the dependency order is shared.

## Files

| File | Rows | What it holds |
|---|---|---|
| `DRAFT_WP-15a.tsv` | 42 | one decision per request |
| `EDITS_WP-15a.tsv` | 11 | plan-part edits in apply order: P4 ×2, P3C ×7, P3A ×1, P3B ×1 |
| `PATCHES_WP-15a.tsv` | 6 | dependency patches only (15a-56): BD-478 and BD-481 depends− BD-582; BD-582 depends+ BD-477, BD-478, BD-480, BD-481. No done_when or title patch, so no bead approaches the 800-char cap |
| `ROUTE_WP-15a.tsv` | 91 | one row per bead per decision; 31 beads, 8 of them WP-15b's and 5 outside WP-15 |

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| bead-only | 37 | 50, 51, 52, 53, 54, 55, 56, 58, 59, 60, 61, 62, 63, 65, 66, 02, 03, 05, 06, 67, 68, 08, 09, 10, 21, 69, 11, 12, 13, 15, 70, 71, 16, 17, 18, 19, 20 |
| plan+beads | 5 | 57, 64, 04, 01, 14 |
| answered | 0 | — |
| Owner action only (.md, no DRAFT row) | 1 | 07 |
| Undecided for the lead | 0 | — |

## plan+beads items, ranked by beads unblocked

| Rank | Request | Parts | Beads it unblocks | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-15a-04 | P3A | 5: BD-127, BD-123, BD-470, BD-472, BD-351 | optional [[edition]] key cable_subgrid_m makes the 138 subgrid trigger readable |
| 2 | B3D-WP-15a-57 | P4 | 4: BD-479, BD-483, BD-498, BD-476 | sealer call tag 5 carbon_branch: keyed pilot/production draws, aggregate-only reply, max_pairs Pending |
| 3 | B3D-WP-15a-64 | P3C | 3: BD-482, BD-483, BD-484 | ClaimTypes on the GATE-CARB-01/02/03 register lines |
| 4 | B3D-WP-15a-01 | P3B, P3C | 2: BD-473, BD-486 | ClaimTypes on the GATE-WOOD-02 and GATE-SOV-01 register lines |
| 5 | B3D-WP-15a-14 | P3C | 2: BD-475, BD-804 | InsuranceTerms.order, TermStep and RetentionPolicy make the declared-order rule and the verb's R typed |

## Overrides of the lane

| Request | Lane proposed | Draft decides | Why |
|---|---|---|---|
| 50 | (a): a [[module]] row per module and seven [[edge]] rows | one crate row and no edge rows | §31.5's longest-prefix rule makes per-module rows redundant, and [[edge]] rows record only same-layer orders; the lane's K2 edge to fforest-market has no M3 use |
| 53 | (a): an optional [protocol.clocks] subtable in FMT-PROTOCOL-1 | clock rules in the edition's rule set (B3D-WP-15a-54); ProtocolRow unchanged | OPEN-CARB-1 admits permanence rows with the other rule rows, so one edition's rules keep one home and §22.6's ProtocolRow needs no plan edit |
| 54 | (a): rule rows in fforest-carbon/rules/<edition>.toml 'hashed into the row'; status may be spelled "Unregistered" | a const rule set in render::<edition> with a sub-context digest; Unregistered never stored (218) | no new file format or ProtocolRow field is needed; the admission entry binds the digest, and B3D-WP-03-20 makes an invalid stored tag 218 |
| 56 | (a): BD-478, BD-480 and BD-481 write the handlers after BD-582 | BD-582 writes all eight adapters after the kernel beads (edges reversed) | under B3D-WP-09-10 a dispatch-built row with no adapter refuses 528, so the lane's order leaves BD-582's commit red; reversing two edges keeps the graph acyclic (checked) and keeps 09-10's single rule |
| 58 | (a): credits from a Fixture rule edition; BD-494 freezes the manifest | credits = the case's frozen C (§22.4); BD-483 freezes the manifest | §22.4 already freezes C with the case, a Fixture render contradicts 15a-66 (only Admitted renders), and BD-494 runs after BD-483 |
| 59 | (a): CarbonCardLeaves with a forgone_timber leaf, cited in 'Alternative cites'; BD-480 adds a K4 adapter test (and the proposed edge BD-480 → BD-229) | four carbon leaves; forgone timber stays the §20 claim; mapping onto value_bridges and gross_opportunity; no edge | §26.8 Alternative has no cites field; forgone timber is §20's claim, not carbon's; BD-480 already reaches BD-229 |
| 61 | (a): Timber × Timber = Coexist; Constrain ids name requirements.toml rows registered by BD-481 | Timber × Timber unlisted (Unknown); requirement ids are keys passed to §20, and the rows are owner content | the plan's seed has 19 rows and no Timber self row; a Coexist default fails open |
| 66 | (a): duplicate ids refuse 527 | 218 | B3D-WP-03-20: 527 is only TOML outside the §30.6 subset; a decoded but invalid registry row is 218 |
| 03 | (b): the landbase maintainer authors both manifests, with (a) as the default | (a), corrected and pinned here (B3D-WP-04-60 form) | B3D-WP-04-60 shows that the lead pins basket contents; B3D-WP-04-74 rules out lidar point clouds at M3; slots with no MVC-1 source hold with 267 |
| 04 | (a): subgrid_required: Vec<(TerrainClass, u16)> and a worlds = ["sim"] key refusing 308 | one optional cable_subgrid_m key; no worlds key | §16.4 states the requirement only for CableCandidate; the Sim-only labels are already carried by synthetic Analog-* corpora and Assumed rows |
| 68 | (a) (2): permanence_until inclusive | exclusive end (half-open interval) | S0 TimeInterval is half-open; an inclusive end gives 100 years and one day |
| 08 | (a): Tethered [350, 700]; the receipt gains cards: Vec<CardRef> | Tethered [0, 700]; card digests as certificate inputs | §16.4 checks card.domain only on GroundSteep and CableCandidate units, so a 350 floor adds nothing; an existing certificate input list carries the digests without changing an M1 output |
| 69 | (a): 527 RegistryOutsideSubset | 218 | B3D-WP-03-20 keeps 527 for the TOML subset only |
| 15 | (a): a K1 SalvageEpoch in fforest-hazard::salvage taking K2 DegradeRule values from the caller | SalvageEpoch in K2 fforest-woodflow | a K1 function cannot take a K2-defined type; K2 may import K1 |
| 71 | (a): 55 unlisted non-Timber pairs; controls alternate two modes | 58 unlisted pairs; controls cover matrix, disjoint-atom and disjoint-interval cases | 11 non-Timber kinds give 66 unordered pairs including self pairs, and 8 self rows are listed; §22.9's controls name both disjoint atoms and disjoint intervals |
| 16 | (a): a new SovereignToken type and FMT-SOVTOKEN-1; --sovereign as a grant_flag | the existing HumanAct as the token; not a grant flag | HumanAct already has the fields, signature and ledger revocation, so no new FMT id is needed; the id is not a secret |
| 17 | (a): a new FMT-CONSULT-1 object; --sovereign omitted from MCP | a ledger record with a Custom RecordKind; MCP included | the ledger already gives append-only storage and supersession, so no new FMT id is needed; the token id is not a secret (B3D-WP-15a-16) |
| 18 | (a): token class uniform over five classes including in-scope; domain 'gate-sov-01' | 10⁵ untokened attempts only, plus 100 separate in-scope controls; domain GATE-SOV-01/v1 | with in-scope draws in the 10⁵, only about 8·10⁴ negatives remain and the < 0.003% bound fails; B3D-WP-05a-49 fixes the domain form |
| 19 | (a): RowRef under a new context 'FMT-ROWREF-1' | derive_key("FMT-DATASRC-1/row") | a sub-context of the staged object's own format avoids a new FMT id |
| 20 | (a): a new syn-scale-ticket-v2 row; accepted rows become Claims with EvidenceClass Observed | reuse syn-scale-ticket-v1 (v2 is the drift case); EvidenceClass Measured on promotion | BD-402 already owns v1 (B3D-WP-12-03); EvidenceClass has no Observed variant |

## Owner action

These are owner decisions (money levels, legal terms, owner-set values). The technical part of each is decided in its DRAFT row where it can stand alone.

| Request | Item | Recommendation | What waits on it |
|---|---|---|---|
| 57 | per-case draw budget max_pairs (OPEN-CARB-5, gym + carbon maintainers) | a fixed max_pairs per frozen case, at least the χ²-bound N at SD_upper = C (625) so the planned design can pass | BD-483's case manifest freeze; until set, every case is Pending (§22.9 fail-closed default) |
| 61 | legal content of the requirements.toml rows carbon-permanence (one per admitted edition) and mitigation-bank-area: locator, binding, verbatim commitment, effects | the carbon maintainer writes carbon-permanence with the OPEN-CARB-1 admission; the obligations owner writes mitigation-bank-area from a representative mitigation banking instrument | §20 resolution of Constrain(id) on real parcels; BD-481 and GATE-CARB-03 do not wait |
| 63 | carbon_enrolment clocks (release, settlement, consequence, veto, quote life, stop recovery, reversal cost, hard bounds) and carbon_enrolment_dual approver_roles, jurisdiction, edition and evidence (OPEN-AUTH-8) | at least the values of the §28.5 R3 land-sale class; approver roles = the land-owner principal plus the carbon maintainer | release of a carbon enrolment effect; BD-481's prepare path does not wait |
| 07 | PNW (ORCoast) and BC (BCCrown) cable and tethered logging $ levels and productivity sources (own, fuel, crew, R&M per SMH, diesel, wages, fringe, utilization, t/PMH), their RefClass row and ε, and the region axis codes | BCCrown: Coast 2026 IAM tables with Statistics Canada/BC diesel and wage series; ORCoast: BLS OEWS Oregon wages and EIA PADD 5 diesel, with the IAM productivity tables as an Assumed Transferred prior; one RefClass row per basket at ε 0.25 until scored; region codes OR-Coast and BC-Coast | BD-471's card values (the card shapes are fixed by B3D-WP-15a-08) |
| 09 | Assumed fixed PNW and BC price decks for the FS-2 schedule fixtures ($/t by product) | mill-delivered log prices per product from the mirrored BBER OR/WA and BC primary mill sources, labelled Assumed and frozen by digest | BD-472's objective digest and e2e/schedule_fs2.sh |
| 11 | ContrastInputCard values (cw, G, f_edge, zone, period, streamlining, C_reg by species and soil; moisture scenarios) and the four FS-08 reference stands (OPEN-RISK-7, hazard maintainer) | values from the ForestGALES documentation for the FS-1/FS-2 species, labelled Assumed | BD-474 release of the contrast lane (held until the admission entry) |
| 15 | M3 risk fixture values: transmission kernel lags and effect intervals per channel (OPEN-RISK-6), InsuranceTerms fixtures, CapacityPath by_year rows (OPEN-RISK-5) | the OPEN-RISK-5/6 defaults, labelled Assumed | BD-475's e2e/risk_transmission and insurance fixtures |

## Undecided items

None for the lead. 07 is owner scope only (above).

## NEWCODE items

None. Every refusal reuses an existing code: 101, 107, 109, 113, 124, 125, 128, 136, 138, 148, 153, 210, 218, 234, 260, 266, 267, 330, 401, 410, 412, 413, 601 and 711. Two lane proposals used 527 for invalid registry rows (66, 69); B3D-WP-03-20 makes those 218.

## No new FMT id or registry

The lane proposed FMT-CONTRASTCARD-1 (11), FMT-SOVTOKEN-1 (16), FMT-CONSULT-1 (17) and FMT-ROWREF-1 (19). This draft needs none of them:

- 11 uses the sub-context FMT-EVENTSET-1/contrast-input, and 19 uses FMT-DATASRC-1/row. 54 uses FMT-PROTOCOL-1/rules, the same pattern.
- 16 uses the existing HumanAct as the token.
- 17 uses a ledger record with a CONTRACT.md-listed Custom RecordKind.

No App. H.1 or H.2 row is needed.

## Lead note: 15a-59 (edge BD-480 → BD-229)

- 15a-59 lead check: BD-229 is the WP-06 exit (README). BD-229 is M1 and BD-480 is M3, which is compatible. Adding BD-480 → BD-229 together with the 15a-56 edges leaves 0 cycles (a read-only simulation over .beads/issues.jsonl, equivalent to `br dep cycles` staying empty). The edge is not added, because BD-480 already reaches BD-229 via BD-389 → BD-379 → BD-370. If the lead wants the order explicit, the edge is legal and safe.

## WP-15b hand-offs and other notes

- B3D-WP-04-17's decision-log form (one P-8 JSON file per entry under docs/delivery/decisions/) is adopted for the WP-15 beads wherever this batch needs a decision entry (15a-02, -06, -11, -13, -54). The lead may prefer to generalise it once in a LEAD batch.
- WP-15b hand-off (15a-56): the same registration-before-kernel shape exists for BD-804 → BD-474/BD-475 and BD-805 → BD-487/BD-488/BD-489. This batch changes only the carbon edges; the lead may apply the same reversal there when WP-15b files its requests.
- WP-15b hand-off (15a-70): BD-499's M3 handling of a Pending GATE-CARB-02 record is not decided here.
- WP-15b hand-off (15a-02, -03): BD-543 stops at FMT-CORPUS-1 (drop 'and FMT-LB-1' from its done_when), and its frozen grid, masks and seed per basket must match the values in 15a-03. Not patched here, since BD-543 is WP-15b's.
- 15a-13 stays consistent with open B3D-WP-11a-53 (BD-367's 41-case table home and format): BD-474 reads only the frozen table digest, whatever home 11a-53 chooses.
- WP-15b hand-off (15a-20): BD-488 and BD-490 consume BD-487's fixtures. 15a-20 is consistent with open B3D-WP-12-03 (it reuses BD-402's syn-scale-ticket-v1 if that request lands as (a)).
- WP-15b hand-off (15a-52): BD-582's acceptance re-runs check-refusals with the four carbon fix_cmd templates resolving.
- WP-15b hand-off (15a-57): GATE-SEAL-01's M3 scope covers sealer call tag 5. Which [[attack]] rows cover it is B3D-WP-15b-06's (BD-498).
- WP-15b hand-off (15a-58): BD-494's KILL-CARB-CFBRANCH cites BD-483's frozen 30-case manifest digest instead of freezing its own.
- WP-15b hand-off (15a-14): BD-804's `--retention` argument takes the new RetentionPolicy claim. Its other verb fields stay with B3D-WP-15b-02.
- Accepted entries this draft reuses: B3D-WP-00-07, -03-20, -03-22, -03-51, -04-17 (adopted for WP-15), -04-39, -04-60, -04-74, -04-80, -04-86, -04-88, -04-89, -05a-49, -07a-51, -09-10, -01a-51, -01a-52, -01a-65 and B3D-LEAD-09. B3D-WP-02b-11's argv rule is not used.
- Open requests in other lanes that this draft stays consistent with, without pre-empting them: B3D-WP-11a-53 (41-case table home), B3D-WP-12-03 (syn-scale-ticket-v1), and B3D-WP-15b-01, -02 and -06.
- Cross-WP routes, with no PATCHES: BD-127 and BD-123 (WP-04) and BD-351 and BD-352 (WP-11) for 04 and 21; BD-683 (WP-17) for 06.

