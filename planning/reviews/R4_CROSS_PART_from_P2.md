# Round-4 handoffs from P2

## Lead

Use these replacements or equivalent text at every register/milestone view. §10.6 owns settlement and §10.9 owns
GATE-FCST-03's power and admission rules.

- **§2 BET-4.** “Falsify at M4 if no eligible lane reaches its registered raw settled-sale n_req and passes the
  §10.9 admission checks. A skill claim also requires the registered crossing. Otherwise KILL-FCST-1 applies.”
  This uses the raw-sale threshold at the design's archive ρ limit.
- **§36.** “GATE-FCST-03 records raw n against n_req, its forecast study digest, the §10.6 design, ≤ 38 alarms
  in 2,000 full-horizon null replays at the archive ρ limit, and separate admission/skill results. M4 uses the
  same study and spends no new α.” The generated threshold row already comes from P2.
- **§40.5.** “File raw n against n_req, the archive ρ bound, registered span, null-replay horizon and alarm count,
  and separate skill status; cite the same study at M4.” Keep the milestone disposition rules in §36.1.
- **App. D.4.** “Use Kish n_eff for variance planning; GATE-FCST-03 compares raw settled-sale n with n_req
  estimated for the dependence and span in §10.9.” GATE-CAL-01 continues to select one hidden slot per world.
- **App. D.5.** “One update per §10.6 unit. Real-world finer updates require the conditional-null evidence and
  the §10.9 replay screen, which spans at least eight quarters and 576 due sales. The first bet is zero, so
  quarterly wealth is bounded by 1.5⁷ after eight quarters. A live 231 disqualifies the study; PerSlot skill
  additionally requires positive weighted raw difference under worst-case missingness.” Refer to P2 for measured
  sensitivities. In particular, 0.0064–0.0068 is a model sensitivity band, not a universal admission cutoff.
- **App. H.2.** Regenerate the FMT table from the P2 register to include FMT-SETTLE-1.
- **Shared gate evidence.** “Use the same study digest in the measurements of both scope records; alpha belongs
  to the study.” Preserve distinct M3 and M4 gate records under §36.1/§36.2.
- **Bead refresh.** BD-315 already owns `registries/claim_ceiling.toml` and G-CEIL-1. BD-052 covers the
  summary; cross-link BD-315's render-time 492 fixture from it.

## P3A

- **§13, §14.** “The general fuzz rule is INV-SUP-3 (§9.5); apply it here to Landbase and growth supports.”
  Keep the site-specific tests in INV-LB-4 and INV-GROW-8. P2's S0 table cites P3A's TileId.
- **§14.3 register.** “UA-FSIM-13” replaces obsolete UA-FSIM-QMC. P3A applies the R4 lead ruling with P5A §34.4;
  the checker still saw the old register row during P2 validation.

## P3B

- **§19.13.** “GATE-MKT-02 re-reads the M3 study ledger at M4 and uses §10.9 raw n_req, with no second α charge.
  In the illustrative two-sale Gaussian refusal case, a 5 SD span gives 546 at ρ = 0 and 570 at ρ = 0.0068;
  those are conditional sensitivities, with live requirements computed for the preregistered design.”
  Clipping gave 548 in the independent seed and models a different check. Keep GATE-MKT-03 tied to ADR-FCST-06.
  Under the fixed λ = 1.8, K = 5 fixture its seventh and eighth factors give 89.4 and 169.8 (crossing at eight).

## P3C

- **§21–§22.** “P2 §7.5 INV-CLAIM-2 governs decision-facing UU, including loss beyond the observed record;
  P2 §12.4 owns Exact, BitwisePortable, DeterministicPerIsa and ThreadVariant.” Keep the risk-specific triggers
  in §21 and `Exact` where the transform is exact. Seeded stochastic work can be bitwise portable or per-ISA.
- **§23–§25.** “HumanActId names the §12.4 verified HumanAct ledger record. EvidenceRef addresses a retained
  evidence envelope.” §8.4 cites the P3C S0 DTO homes without duplicating their definitions.

## P4

- **§27.20 / §28.17 / §29.** “Simulation uses the §10.6 fixed-period settlement mode. OPEN-AUTH-10 owns external
  witnessing. Investigation close takes P2 CaseDisposition and requires a Human (330 for an Agent).”
  The two P4 calibration aliases and GATE-CAL-01 compute budget remain one run and one record in their homes.
  P4's confirmation Disposition and §28.6 WorldKind, WorldId, TenantId and AnchorRef keep their existing ownership.
- **§28 COI allocation.** Cite G-COI-ALLOC in the owning allocation check. The register was uncited in the
  concurrent plan checked after P2 validation.

## P5A

- **§31.5.** “The E/U driver `fforest-cli::forecast_settle` reads S1 and calls K scorers. The K layer never reads
  the ledger directly.” P2 §10.7 names the driver and P2 §8.4 owns QuantityKind.
- **§30.6.** “RFC 8785, section 3.2.2.3” in the P-8 number rule. This spells the external citation so the
  assembled plan checker does not treat it as a missing plan section. P2 FMT-SETTLE-1 uses P-8.

## P5B

- **§33.5, §33.8 and register.** “An inbound file with no dialect refuses FFOREST-REF-260. A malformed
  FMT-MILLEVT-1 row refuses FFOREST-REF-272.” Register 272 in the owner block. The checker saw 272 unregistered
  and 260 uncited during P2 validation. Keep unregistered bindings on the actual 260 condition.
- **§33.9.** “Call `fforest forecast score --lane <l>` for P2 §10.6, once per registered UpdateUnit, and persist
  the FMT-SETTLE-1 receipt. On identical input return the existing digest; changed evidence for a committed
  ordinal refuses 219. Each receipt binds snapshot refs and due slot states. In campaign_two_blocks, d_mean
  is 0 then 1, x is 0.5 then 1, and a restatement adds no settlement.” The driver owns scoring and monitor
  commits. The ingest campaign supplies snapshots and reports counts. §8.5 owns RecordTime.
