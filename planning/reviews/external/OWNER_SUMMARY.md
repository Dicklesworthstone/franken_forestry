# Owner-supplied summary of the external review (2026-11-28)

The owner pasted this summary alongside the full review file, with the instruction to reflect all of it in the
plan. It is recorded here so integrators can cite it; the full review (`FRANKEN_FORESTRY_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md`)
has the detail, locations and acceptance cases. Items unique to this summary are marked ◆.

1. Most consequential corrections: 1.1 drift monitor alarms on unchanged tied data (M01–M02); 1.2 default paired t
   does not justify a general false-promotion guarantee (M04); 1.3 "34 blocks and no alarm" is not calibration
   (M03); 1.4 ledger lock and commit protocol do not fence, and directory durability is missing (M10, A11);
   1.5 gate-recorder bootstrap dependency cycle in consumed artifacts (A01; also BD-243 fixture order, M15);
   1.6 positive-only growth filter creates upward selection bias, and the fitting DTO lacks tree removal timing
   (FS-04–FS-05); 1.7 kraft-mill conservation law is physically wrong; one physical destination vs several
   economic effects (EC-03, EC-08); 1.8 nonlinear uncertainty rule understates bounds; claim schema needs interval
   kinds and levels (EC-04, M17–M18); 1.9 exact area does not establish opening connectivity; finer resolution
   matters (FS-01–FS-03); 1.10 REIT objective counts retained cash twice; money/share vs Money loss limit
   (EC-01–EC-02); 1.11 FS-2 has no biological delivery path (FS-06); 1.12 gates test a different proposition from
   their conclusion: win frequency, per-slot normalization, mill-event sign pruning (M05–M08, EC-06).
2. Additional material revisions: long-horizon arithmetic (M11); mill capacity vs receipts (EC-05); mill-event
   timestamps (EC-07); population causal effects vs individual counterfactuals (M07); calibration identity by
   stable versioned procedure, not session (M13); negative surveys carry likelihood (FS-07); wind and thinning
   (FS-08); joint biology (FS-09); treatment responses: total vs residual effects, interactions, quality (FS-10);
   mixed loads (FS-12); compliance costs (FS-13); response bands (FS-14A); lawful Hold alternatives (A13, FS-14B);
   settlement timing (EC-10); disputed inventory (EC-09); dispatch beyond static min-cost flow (EC-11);
   observation provenance per field/product, GEDI L4A/L4B (EC-12); quality of earnings bases (EC-14); price
   processes: log median vs mean, martingale price vs log price (EC-21); auction bidding families (EC-22); source
   rights carried through joins (EC-16, EC-17); recovery: clean-host restore, old-format readers, key/authority
   recovery, outstanding effects, revocations, inference-budget continuity (A11, M14). Dated: CAR issuance-linked
   monitoring and record-retention clocks (FS-11); FASB ASU 2026-02, Topic 818, issued 2026-05-19, effective for
   public business entities after 2027-12-15, others after 2028-12-15, early adoption permitted (EC-13).
3. Strategic revision: the charter (A05); deliver an affirmative decision early (A07); separate production adoption
   from research continuation with six outcomes (A06); bring partner learning forward and separate real source
   data, real outcome claims and real actions (A08); make value capture explicit with a value bridge including
   transaction costs, working capital, financing, inventory exposure and counterpart risk (A10).
4. Ambition: A causal forest-learning network (H02, X2, FS-18); B persistent tree-to-product quality learning (H03,
   AX-01); C adaptive sensing portfolios and procurement (H07, AX-05); D multi-owner coordination (H12);
   E endogenous contract and market-mechanism design (H09, AX-03); F coupled resilience, capital, insurance and
   liquidity portfolio (H05, H13, AX-04); G climate-adaptive regeneration and ecological state (H04, FS-16);
   H first-class fuel-treatment planning (FS-17); I public-company and asset underwriting with reverse valuation
   (H11, AX-02); J a mathematical contract compiler and permanent adversarial search (H08, H10, X1, X4, A12).
5. Upstream checks: asupersync slim profile confirmed; FrankenSim atmosphere limits justify the local canopy
   treatment; FrankenAccounting lacks unrealized inventory-profit elimination, so the forestry fallback stays;
   FVS tag 2027.1.1 and `sn/dgf.f` match; ◆ pins `f2cc89fb85` (FrankenSim) and `b91345bc` (FrankenAccounting) were
   not retrievable upstream — the lead confirmed both exist locally but on no remote branch.
6. Revision order: foundations first (drift, calibration, promotion tests, ledger locking, bootstrap, arithmetic,
   growth fitting, reaction balances, shareholder objective, topology); then schemas and acceptance rows together,
   FS-2 biology packages and the regenerated graph; then source and temporal contracts; in parallel the owner
   slice and empirical learning; then the research programs.
