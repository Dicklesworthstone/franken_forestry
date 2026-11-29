# Task: R4 review of Part V

Read planning/reviews/R4_BRIEF.md first and follow it exactly (R4_RULES.md §2: net zero bytes). Chunk:
planning/reviews/R4_inputs/R4_PartV.md — §30 substrate postures, closures, pins; §31 crate atlas, layers, scope,
lifts; §32 FrankenSim and matdb expansion; §33 public-data lane; §34 franken_accounting pin; Appendix E public-data
catalog; Appendix F licensing. Claude reviewed it in R2 and GPT in R3. An earlier R4 attempt stopped unfinished; do
not use its scratch.

Weight heavily:
1. Sibling-repo FACT claims: verify every one read-only with `git -C ~/projects/<repo> show
   <rev>:<path>` and `git -C … grep <pattern> <rev>` (frankensim, franken_mining, franken_accounting, asupersync).
   Never read working trees; never run cargo. Pins and anchors changed in R3: FrankenSim read pin f2cc89fb85, FA
   b91345bc and its Cargo.lock:122–124 anchor, fs-ledger's fsqlite path.
2. The owner value of free US and Canadian public forest data: is Appendix E complete and correct, with exact
   endpoints, licence terms, cadence and known suppression or revision behaviour? Cover FIA/FIADB/EVALIDator and NSVB,
   TPO, NWOS; LANDFIRE, LCMS, NAIP, 3DEP lidar, GEDI, PAD-US, SSURGO/gSSURGO, NWI; TX A&M TTPT, LDAF; WA DNR and BC
   BCTS auctions; BC VRI/RESULTS/HBS, Ontario FRI, Quebec SIEF/4e inventaire, Canada NFI/CanLaD/NTEMS; NRCan, BLS
   PPI, Census HOUST and permits, USDA NASS; SEC EDGAR for timber REITs (WY, RYN, PCH); state stumpage reports and
   provincial stumpage appraisal manuals. Mark what you cannot verify [U] with what would verify it. Fetching public
   pages is allowed; never send personal data.
3. Part V rows of VALIDATION_PROBE_R3.md §9, in particular the M2–M4 crates in the §31.5 layer table with the
   regime < schedule < value order.
4. TYPES_R4.md rows first used in §30–§34; UA-FSIM-QMC → UA-FSIM-13 (R4_RULES §3 item 14); R4_RULES §4 merges Part V
   owns (ADR-SURF-07/ADR-SCOPE-02: P5A owns; ADR-FIELD-01/ADR-DATA-09: P5B owns; ADR-SUB-05 cites P4's ADR-SURF-02);
   the §30.6 P-8 canonical JSON spec, complete enough to build (it has no owning bead yet).

Write planning/reviews/R4_<you>_PartV.md. Scratch under $BUILD_SSD/tmp/r4p5b/. Do not edit plan or bead
files. Never delete files. DONE line: `REVIEW R4-PARTV DONE planning/reviews/R4_<you>_PartV.md`
