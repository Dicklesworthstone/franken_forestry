# B3 owner queue

Lead, 2026-11-29. The owner must supply or rule on each item below; agents never decide them. Each line names the
request or decision that raised the item and the bead that waits on it. The lead appends to this file; nothing is
removed. When the owner answers, the lead records the answer under the item, with its date.

## Rulings (the owner picks the option)

- **B3D-WP-03-43, the reachability rule for AnalogMillUniverse step 5 (BD-105).**
  - The options are:
    - (a) a straight-line radius in km from any wedge haul cell;
    - (b) network distance on TIGER/Line + EDW roads, with a pinned maximum and road-network edition;
    - (c) a sealed reachability list from the basket spec.
  - The lane and the drafter recommend (b), because it is closest to §19.3's haul model; it needs the threshold
    and the network edition.
- **B3D-WP-03-71 (BD-080, BD-105): how the sealer generates the sealed synthetic haul cells and how step 5 assigns a facility to one.** Decide it together with B3D-WP-03-43 once the owner picks the reachability rule.
- **GATE-VALUE-01 contrasts, the gym bet designs, and the claim scope (WP-07b rows -01, -02, -04, -13, -14,
  -16).** The WP-07 drafter will list its recommendations in `drafts/DRAFT_WP-07.md`.
  - Update (lead, 2026-11-29, batch WP-07): -01, -02, -04 and -14 were technical and are decided. Two remain for the owner:
    - B3D-WP-07b-13, the eight GATE-VALUE-01 contrasts (OPEN-THESIS-1). Recommended: (c), with the default proposal (a): 2 levers
      (logging/haul, rotation) × 4 conditions (CorrectlySpecified, NearRandomWalk, Misspecified growth, Misspecified market), each
      against the strongest applicable baseline.
    - B3D-WP-07b-16, item (4): who runs the live agent and from which budget (OPEN-GYM-7; live-lane LLM budget, default 0).
      Recommended: (a).
- **Code 629 ReceiptNotReleased (exit 6, batch WP-02): confirm it.**
- **BD-109's stricter planted negatives (254, 255, 256, 259, 260, 261, 264): confirm them.** The plan requires them
  (plan:11453).
- **WP-08 rulings (drafter recommendations in `drafts/DRAFT_WP-08.md`, "Owner action"):**
  - B3D-WP-08-82: fund the 41.8 core-hour GATE-CAL campaign (3,500 worlds). Recommended: approve. Until then GATE-CAL-01/-02 stay Pending into M2.
  - B3D-WP-08-67 (OPEN-FCST-3, KILL-FCST-2): condition auction bids on appraisal, or close the auction lane. Recommended: condition on appraisal.
  - B3D-WP-08-51: confirm that a study roster freezes at commit, so auction lots announced later belong to the next study, or register a roster-extension rule before GATE-FCST-03's study is designed. Recommended: confirm.
- **WP-03F and WP-14 rulings (recommendations in `drafts/DRAFT_WP-03F.md` and `drafts/DRAFT_WP-14.md`, "Owner action"):**
  - B3D-WP-03F TPO reading (counsel): a share of a published TPO cell allocated by public weights is not a 7 U.S.C. § 2276 disclosure; optionally a numeric floor of frame facilities per cell. Recommended: confirm, no floor at M0. Waiting: the live release of BD-105's universe.
  - B3D-WP-03-88 / OPEN-FCST-3 owners: review pre-sale packages flagged `review`; a flagged package does not qualify unless their decision entry says so.
  - B3D-WP-14-34 (4): what counts as authorized handoff evidence for an upstream ask moving Drafted → Sent. Recommended: a VerifiedHumanAct by a human_keys.toml key naming the ask id, patch_sha256 and recipient, cited by a new optional FMT-ASK-1 `handoff` field. Until then only the lead sets Sent.
  - B3D-WP-14-42 (FrankenSim owner, OPEN-FSIM-EMC): the home of the Eq. 4-5 sorption adapter. Recommended: an fs-porous sorption-closure input from the card coefficients.

- **Rulings from batches WP-10, WP-11b, WP-12 and WP-15a (recommendations in each `drafts/DRAFT_<batch>.md`, "Owner action"):**
  - B3D-WP-10-08: ratify each milestone-close ADR, `docs/adr/<M>-close.md`. Moving `active` to the next FMT-ALLOW-1 row waits on it, and the closers BD-330, BD-349, BD-348 and BD-499 close only after it. The M1 close ADR is also the §40.4 preauthorization of both M2 waves.
  - B3D-WP-10-26: keep or change the fail-closed OPEN-GYM-1/2/3 defaults (minimax; 5% real effective; {30, 40} ± 3). Gym lead: the sealed-class content under OPEN-GYM-8 (default: allowed, existence and commitment disclosed).
  - B3D-WP-11b-37 (counsel): the legal meaning of the indemnity window. Until then the shorter window applies, from closing to closing + min(duration, survival).
  - B3D-WP-12-57: GATE-OPEX-01's dollar rates, auditor and task list, and the OPEN-THESIS-2 approval. BD-418's record stays Indeterminate until then.
  - B3D-WP-12-58: which humans hold the ratifier role. BD-416's run waits on it.
  - B3D-WP-15a-57 (OPEN-CARB-5): the per-case draw budget max_pairs. Recommended: at least the χ²-bound N at SD_upper = C (625). BD-483's case manifest freeze waits.
  - B3D-WP-15a-61: the legal content of the requirements.toml rows carbon-permanence (one per admitted edition) and mitigation-bank-area.
  - B3D-WP-15a-63 (OPEN-AUTH-8): the carbon_enrolment clocks and the carbon_enrolment_dual approver roles, jurisdiction, edition and evidence.
  - B3D-WP-13-41: WA DNR sale terms. Mirror them as an FMT-SNAP-1 if they state that the appraisal is the minimum bid; until then the appraisal is a predictor.
  - B3D-WP-17-17 (OPEN-GROW-13, owner with counsel): whether the FVS-embedded organon/ code at 5315d09e may be lifted. Record the decision in the App. F.1 block with scope token "ORGANON" and set the oracle-sbom row's disposition. Recommended: audit the licence text covering organon/ first and keep "held" until then. M-ORG admission, the ORACLE-01 morg slot and the lab/fvs-orgn build wait on it.
  - B3D-WP-17-04/-08/-15 (OPEN-GROW-6): admit the OGL-BC ground plots, their licence terms and the BC volume publication. Recommended: admit the BC PSP set and RESULTS under OGL-BC T2 with FMT-NOTICE-1 attribution. BD-673's corpus, BD-677's fit and the HOLDOUT-01 bc slot wait on it.
  - Batches WP-15b and WP-16: recommendations are in `drafts/DRAFT_WP-15b.md` and `drafts/DRAFT_WP-16.md`, under "Owner action". WP-15b: the agent-family roster for JT-M3-FS2; ratify `docs/adr/M3-close.md`; a date-change ADR if GATE-CARB-02 is still Pending at BD-499. WP-16: the 12 money, tax and legal requests (16-06, -12, -15, -23, -24, -25, -27, -40, -41, -42, -46, -52). Their technical parts are decided.
  - B3D-WP-07H (BD-248): confirm the BL-NIPF single-bidder discount before BD-248 freezes its card at M2. Recommended: an Assumed d = 1/5.
  - Batch WP-18-19 (recommendations in `drafts/DRAFT_WP-18-19.md`, "Owner action"): the trial participants, n, dates and practical band; the feedback records and next experiments; the M4 company-tier decision and any real deal or tax inputs; partner rows and terms (OPEN-PARTNER-1, OPEN-AUTH-11); the trial population, loss budget and approvers for BD-624, without which M2 cannot close; a security reviewer; protocol costs; the schedule constants and OPEN-THESIS-1.
  - B3D-WP-20-59: choose program I's company and sign its RealSourceData decision. Recommended: Rayonier's standalone SEC filings on the read-only plane, with an SEC contact in the user agent.

## Values the owner supplies

- **B3D-WP-00-27:** the `registries/schedule.toml` constants (agent and specialist caps, rework_q, default_p90,
  seed), before the first schedule report.
- **B3D-WP-00-31 and B3D-WP-02a-28:**
  - push FF-SIM-00 `f2cc89fb856c8a187c5ff93f786ab399ffb9fa87` and FF-FA-00
    `b91345bc593669140b3b748cac98781b3ece8c92` to named refs, or hand over git bundles, with their tree ids;
  - until then GATE-SUB-01 records Fail/529.
  - Update (lead, 2026-11-29): `planning/repro/r6_P5_checks.py` now finds FF-SIM-00 on frankensim's `origin/main`. Please confirm that the push was intended. The plan's "on no remote branch" statement and that check then need updating, and FF-FA-00 is still to do.
  - Update (2026-12-11, ff-wp-00-a5b.1). Local tracking refs for both `origin/main` and `origin/master`
    now contain each pin. The two trees still match the November 28 record. No fetch or publication
    was performed. Please record whether each publication was intended and which named ref or bundle
    should be authoritative. Keep the original comparisons until that decision is recorded.
- **B3D-WP-03-06, -11, -13, -30, -32, -34, -36, -37, -52, -57, -58 and -59:** Data Lead inputs. They are listed in
  `drafts/DRAFT_WP-03.md` under "Owner actions":
  - manifest rows, publisher URLs and redirect hosts;
  - the terms decisions;
  - the two LA thresholds;
  - the archive-drill transcriptions.
- **Crate pins at the M0 freeze:** the Ed25519 crate (B3D-WP-02b-03) and `nix` (B3D-LEAD-09).
- **The backup cipher (BD-652).**
- **The git remote public-key pin:** the real row in `registries/witness_keys.toml` (B3D-WP-02b-24).
- **Provisioning:**
  - the fforest-ledger-operator group;
  - the sealer hosts;
  - the real uids in `config/sealer_principals.toml` (B3D-WP-02b-23).
- **WP-08 values:**
  - B3D-WP-08-46 (OPEN-FCST-2): the δ prior and SD[d] per lane, as LanePower in a new study. Recommended first: the BCTS + WA DNR lane. Until then skill claims refuse 226.
  - B3D-WP-08-70: the program start instant (UTC) in the M0 ADR; GATE-FCST-01's cutoff is it plus 42 days. Recommended: the first witnessed CELL-FCST head time.
  - B3D-WP-08-75: the PersonId of the GATE-FCST-02 addendum approver, plus an alternate, neither the gate runner.
  - B3D-WP-08-77: generate the 32-byte ingest secret once (mirror operator, OS entropy) into the ingest closure's secret store, before the GATE-FCST-02 roster freeze; never rotate it while an FIA study is open.
- **B3D-WP-02b-26: the `registries/human_keys.toml` rows** (person, key_id, Ed25519 public key, worlds, window) for each Human who signs HumanActs before the §28.3 authority daemon exists. Until then every HumanAct refuses 247.
- **WP-06 values and partner data (recommendations in `drafts/DRAFT_WP-06.md`, "Owner action"):**
  - B3D-WP-06a-08: real channel terms (credit days, rebates, lead times) per partner in `registries/partners.toml`. Until then Sim channel cards only.
  - B3D-WP-06a-22: whether Weather or ForceMajeure suspensions toll the contract period, use an extension or stop fees in real contracts. Until then the ASSUMED Sim default.
  - B3D-WP-06b-02 (OPEN-WOOD-2, KILL-WOOD-2 bridge): the 10-K product label → ProductClass map, the logging system per product and the elicited fallback band. Recommended: sawlogs → sawtimber, chip-n-saw → chip-and-saw, pulpwood → pulpwood; feller-buncher/skidder for all three.
  - B3D-WP-06b-11: the launch `kpis.toml` rows (FFO, AFFO, drain/growth, outlet, recovery, cost) with rule editions and windows. Needed by M4.
  - B3D-WP-06b-12: the wedge `products.toml` rows (pulpwood, chip-and-saw, sawtimber) from partner mills' written specs. Needed by the M1 exit (BD-229).
- **B3D-WP-09-38: which agent families run GATE-AGENT-01**, named before BD-346 freezes its roster. Recommended: two families from different vendors, run under the owner's own accounts. Until then the M1 CLI arm of the gate cannot be recorded.
- **WP-03F and WP-14 values:**
  - B3D-WP-03-48 / 02b-23: the `fforest-mirror` [[principal]] row in `config/sealer_principals.toml` on the sealer host (BD-081 tag-4 and BD-105 live runs wait).
  - B3D-WP-03-36: the Data Lead's verified-URL dates and the POP_EVAL same-table note in `docs/delivery/m0_week1_selection.md` (BD-115 capture waits; unverified rows stay Pending/268).
  - B3D-WP-03-57 (5): when a source is actually revoked, the owner or counsel writes the excluded-terms record.
  - The FF-ORA GDAL row's version in §30.6 (BD-101, BD-102 masks and BD-130 wait on its pin).
  - B3D-WP-14-35: the six FrankenSim sibling commits that worker-fsim builds against, pushed or bundled (P-10). Until then BD-463 records 536 and BD-464..467, BD-906, BD-820 wait.

- **Values from batches WP-10, WP-11a, WP-13, WP-15a and LEAD-16:**
  - B3D-WP-10-26: fs1-thin `min_effect` and `ni_margin`. Recommended: 0 and 14.747 $/ac PV (the mb-confirm values). BD-341's freeze, and so BD-342, 344, 346 and 347, wait.
  - B3D-WP-10-53: the `tx.ttpt.pine_cns` and `tx.ttpt.pine_pulp` resolver rows (region_domain, cluster_unit, unit_basis, expected_lag_days, each with its source). Until then BD-345 registers pine_saw only.
  - B3D-WP-11a-11: the WindowEnd of real OPEN-SCHED-4 editions. B3D-WP-11a-58: the real determination roles.
  - B3D-WP-13 (12 items, listed in `drafts/DRAFT_WP-13.md`, "Owner action"): the study commits (M2 lanes, one auction study per WA DNR or BCTS notice, ldaf.quarterly, the annual studies); the values of every new resolvers.toml row, where pooled lanes must share a region_domain (262 otherwise); `docs/delivery/campaign/ids.csv`; the TTPT and LDAF rosters (recommended: TTPT's five product rows; pine saw, chip-and-saw and pulp in all 5 LDAF areas, bid column); an AnnualLanePin per annual stream; the canonical Federal Register endpoint URL; a Human principal to commit BD-431's scratch study.
  - B3D-WP-15a-07: the PNW (ORCoast) and BC (BCCrown) cable and tethered logging $ levels and productivity sources, their RefClass row and ε, and the region axis codes.
  - B3D-WP-15a-09: Assumed PNW and BC price decks for the FS-2 schedule fixtures ($/t by product). Recommended: mill-delivered prices from the mirrored BBER OR/WA and BC primary-mill sources, labelled Assumed and frozen by digest.
  - B3D-WP-15a-11 (OPEN-RISK-7, hazard maintainer): the ContrastInputCard values and the four FS-08 reference stands.
  - B3D-WP-15a-15: the M3 risk fixture values (OPEN-RISK-5/6 kernels, InsuranceTerms fixtures, CapacityPath rows). Recommended: the OPEN-RISK-5/6 defaults, labelled Assumed. BD-475's e2e waits.
  - B3D-WP-05a-120 (OPEN-GROW-17, growth maintainer): the species-group map. Recommended, to check against REF_SPECIES.SPGRPCD in the pinned FIADB mirror: `fia-spgrp-1` = 111 and 121 (slash and longleaf); `fia-spgrp-2` = 110 and 131 (shortleaf and loblolly).
  - B3D-WP-05a-104 (growth maintainer): confirm the anamorphic site-index form, or name a polymorphic family.
  - B3D-WP-00-46 (M0 freeze): pin the `nix` version, name the Ed25519 crate (ed25519-dalek recommended) and pin its version. This extends the crate-pin item above.

## Ratifications

- **OPEN-AUTH-1:** Real releases and ratification signing (BD-813).
- **OPEN-CI-1 and OPEN-PARTNER-1.**

## Repository

- **git init and the first commit.** The project is not yet a git repository.
  - Status update (2026-12-04, reality check `ff-0r08`): repository initialized on `main` (mirrored to `master` and `origin/main`, 320+ commits landed). Original queue entry retained above per append-only rule.
