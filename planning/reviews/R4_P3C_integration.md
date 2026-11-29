# Round-4 integration report — P3C (§21–§25)

Integrated the 16 changes in `R4_agy_P3C.md` against the backed-up source. P3C owns its registered rows. The shared
assembler gained the one mapping needed to generate the GATE-CARB-01 arm and the §37 M3 checked-at cell. The
part backup is `$BUILD_SSD/tmp/r4p3c/pre/P3C.md`. Scratch outputs and pinned source excerpts are in
`$BUILD_SSD/tmp/r4p3c/`. No file was deleted. Bead sources and other plan parts were left to their owners.

## Size and coverage

| File | Before bytes | After bytes | Net bytes |
|---|---:|---:|---:|
| `planning/plan_parts/P3C.md` | 128,469 | 127,552 | **−917** |
| `planning/tools/assemble_plan.py` | | | +48, one P3C mapping |
| Combined source delta | | | **−869** |

P3C meets the R4 net-zero cap. The review's −953 B was measured on its extract without the source registers.
ADRs checked 45/45 (44 active and ADR-FIELD-01 retired). Beads checked 59/59 (503-row denominator, title or
done_when references to §21–§25), plus adjacent M2/M3 closure and authority rows where routing changed.

## Decisions

- **C01 — Applied with changes** Stable FA batch binding, versioned dry-run and release, verified FA 6 split, reviewed
  keyed Reversal, source coverage checks and a human recovery transition. Absent recovery also requires an exited or
  never-started subprocess and a fenced owner. Pin support for lookup and absence proof remains [U].
- **C02 — Applied** SHA-256 fields are Sha256. Civil dates, filer/posting/document types and stored source-oids are
  typed. Posting-plan certificates have their own field.
- **C03 — Applied with changes** CashBridge specifies the period, working-capital sign, three cash totals, value
  inputs and residual. KA-ACCT-6 and the 512 negative are included. The CompanyPeriod reference goes to P3B.
- **C04 — Applied with changes** Perimeter and cost policies, majority voting per active ownership link, mismatched
  gross 511, cent conservation and §857 zero floor. The Feb 29 case is a Sim calendar fixture. Its Real interpretation
  remains [U] under OPEN-ACCT-1.
- **C05 — Applied** QoE class 1 cites SustainedYieldClaim and class 4 cites RoadCostCard maintenance. The maintenance
  field exists in P3B.
- **C06 — Applied with changes** KILL-CARB-RENDER fires at M3 for unadmitted rows or the renderer gate failure.
  Defined the four named oracle classes and five specific mixed-edition negatives. The fallback preserves typed carbon
  and the separate gates.
- **C07 — Applied with changes** Freeze the production count from a disjoint pilot with N_min = 50, using the
  unrounded factor. Keep the sample-SE gate. Added a concrete edition-mix fixture, type sketches, edition refusal
  scope and disjoint-rights rule.
- **C08 — Applied with changes** Reused UuTerm::RefClass. The FrankenSim pin rejects z0 or d beyond 1.0 m at
  validation. The text states this rather than calling it clamping.
- **C09 — Applied with changes** Hazard DTOs and default q_min = 0.5. INV-RISK-3 is a registered alias of P2
  INV-CLAIM-2, with the risk application kept in §21.7.
- **C10 — Applied with changes** Typed obligations, separated monthly from exact dated season windows, kept the core
  notice boundary and retained event replay/race negatives. Pooled bounds explicitly depend on IID outcomes.
- **C11 — Applied with changes** Retired ADR-FIELD-01 and INV-FIELD-1 as aliases. M3 award uses dated qualification
  and available capacity, with release-time recheck and reservation keyed to occurrence. Kept machine-command refusal
  420 and human verification 330.
- **C12 — Applied** Revised all nine thin rejection lines across risk, carbon, obligations and field decisions.
- **C13 — Applied with changes** Removed repeated scope and lineage. Kept the Chernoff expression, tail splice,
  windthrow class, event-window calibration requirement, insurance terms and joint tail estimator.
- **C14 — Applied with changes** Condensed introduction, ledger and income text. Kept causal classification, source
  flows, refusal codes, easements that retain timber rights and the Contract exposure basis.
- **C15 — Applied with changes** Condensed scope and agent views while retaining the synthetic effects boundary,
  uncertainty and gate outcomes. Used the verb inventory's definition form.
- **C16 — Applied with changes** Consolidated pin facts and gate prose, retaining all protected rules and extending
  the fault cases for concurrent claims, key recovery and §28 gates.

## Pinned evidence

All sibling reads were `git -C ~/projects/franken_accounting show b91345bc:<path>` and
`git -C ~/projects/frankensim show f2cc89fb85:<path>`. Cargo was not run.

- **Original batch parameters and identity.** `crates/fa-cli/src/external_subledger.rs:74–150` parses feed, batch key,
  date and rows. `crates/fa-journal/src/external_subledger.rs:37–40,74–81,264–310,315–335,373–418` gives caps,
  identifier rules, Original-only class, separate book/feed/key identity and transactional uniqueness witness.
  Identity truncates the domain digest to its first 16 bytes.

- **FA 6 response and ambiguous publication.** `crates/fa-journal/src/plan.rs:111–124,682–704,774–794` refuses
  already-recorded or unretained/racing outcomes. `crates/fa-cli/src/cli.rs:11348–11392,11468–11522` distinguishes
  exact retained success from stale-plan detail, with new plan bytes or null plus replan refusal. A fresh plan is a
  read at its snapshot, so the bridge binds it, releases a new digest and preserves the key.

- **Keyed reversal.** `crates/fa-cli/src/cli.rs:8004–8072,8223,9257` binds target, key, effective date and registered
  reason via Reversal dry-run. Reverse + corrected FA Replacement uses a different paired API. P3C's later g+1 posting
  is Original.

- **Source coverage and grade.** `crates/fa-cli/src/document.rs:350–425,1814–1856` binds repeatable against flags and
  shows receipt fields. `crates/fa-journal/src/attestation.rs:1405–1505` validates the signed against set.
  `external_subledger.rs:347–363` checks Reviewed, subject, book and independent reviewer without testing coverage.
  `crates/fa-journal/src/upload.rs:190–238` and `crates/fa-cli/src/intake_provenance.rs:55–85` show bound-Agent grade
  derivation. The verified first call receipt is sufficient for the trusted wrapper; an out-of-band or repeated
  receipt without proof holds 502.

- **Document commitments and other pin facts.** `crates/fa-journal/src/evidence.rs:61–177` defines chunk and
  book-scoped document commitments. `crates/fa-model/src/limits.rs:17,105` gives key and CloseRun caps, `ids.rs:444`
  lists eight extra dimension kinds, `registries/{units,exit_codes}.toml` lists the unit and exit surfaces and
  `crates/fa/src/consolidation.rs:206` identifies the unrealized-profit gap.

- **[U] Read-only outcome and absence proof.** The supported read-only per-key/Original-batch API is unverified at
  b91345bc. The source check is
  `git -C ~/projects/franken_accounting show b91345bc:crates/fa-cli/src/cli/outcome_recovery.rs` and
  scalar CLI discovery in `b91345bc:crates/fa-cli/src/cli.rs`. The recovery command previews or rebuilds namespace
  coverage. It does not provide the required per-key certificate or a same-head absence witness. Qualification
  requires the planned `e2e/fa_slots.sh` same-pin read-only cases after UA-FA-9 closes.

- **FrankenSim wind-profile limits.** `crates/fs-atmo/src/lib.rs:49,108–125` at f2cc89fb85 rejects out-of-range z0 and
  d. P5A §31.3 owns the pin. No source difference required a new FrankenSim ask.

## Independent arithmetic and unresolved items

- `planning/repro/r4_p3c_checks.py` is stdlib-only. It computes the §194 schedule in exact fractions month by
  month, §611 basis conservation over seeded cuts, §631(a)/(b) proceeds and gains, §1231 outside-Sim refusal,
  §857 distribution and zero floor, TRS routing/elimination and the CashBridge. No proposed numeric known
  answer failed to reproduce.
- The carbon factor derives from the χ² CDF and gives 1.201722 rounded, N = 903 at pilot SD = C and 625 at
  SD_upper = C. Using 1.20 as the executable factor gives 900 and was rejected. At the 625-pair example, those
  assumptions give a 0.508 chance of the realized SE meeting 0.04·C. The gate uses the measured SE.
- The non-leap holding thresholds and §631(b) date rules reproduce. The Sim Feb 29 fixture treats Feb 28 as
  its anniversary and March 1 as over one year. The cited holding-period guidance supports counting from the
  following day. The exact §631 leap-date treatment remains for counsel under OPEN-ACCT-1. The older R3 script's
  leap fallback differs. P3C's gate cites the new reproduction. [§631 and Reg. 1.631-1](
  https://www.govinfo.gov/content/pkg/CFR-2025-title26-vol9/xhtml/CFR-2025-title26-vol9-sec1-631-1.html),
  [IRS Pub. 544](https://www.irs.gov/publications/p544)
- The §194 schedule and §611 depletion arithmetic use the admitted plan scope. §1231 character outside Sim
  still refuses 509. The v5.0 date was checked against the registry owner's adoption history. [26 USC §194](
  https://uscode.house.gov/us/usc/119-120/t26/s194/), [Reg. 1.611-3](
  https://www.govinfo.gov/content/pkg/CFR-2025-title26-vol9/xhtml/CFR-2025-title26-vol9-sec1-611-3.html),
  [Climate Action Reserve protocol history](https://climateactionreserve.org/how/protocols/ncs/forest/dev/)

## Checks

| Command or check | Result |
|---|---|
| `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` | problems=0 |
| `python3 -I planning/tools/assemble_plan.py --check` | problems=0 |
| Assemble scratch plan | problems=0. §36 arms the kill. §37 shows M3. |
| `check_xrefs.py --plan <assembled>` | 0 problems globally (sections, IDs, verbs, uncited IDs). |
| `check_types.py --plan <assembled>` | 85 global undefined names (98 at R4 start), 2 in §21–§25 (12 at start) |
| `python3 -I planning/repro/r4_p3c_checks.py` | drift=0 |
| New source lines | 0 above 118 characters. |
| Appendix D | §2 and App. D numbers were unchanged, so the conditional reproduction did not apply. |

Scratch assembly is `$BUILD_SSD/tmp/r4p3c/integrated.md`. Its prose is 991,646 B. The assembler
still prints the retired 11,000-line cap warning. `check_types.py` returns 4 for unresolved names. P3C first-use
findings are DeterminismClass and HumanAct, both routed to P2.

## Cross-part items routed

`R4_CROSS_PART_from_P3C.md` contains replacement text for P2 shared types and survey defaults; P3B maintenance and
CompanyPeriod; P4 alias, no-machine authority and recovery; P5A pin conformance; P5B quarantine rationale; and
the lead milestone wording. P4's distinct gym freshness rationale now sits in P3C ADR-RISK-01. The §40.5
render fallback still needs the lead's wording to ensure it never waives GATE-CARB-02.

## Bead items for the lead

- **BD-367/380/381/382/386/474/475.** Check inclusive q_min = 0.5 and decay, updated hazard types and P2 UU
  ownership, the obligation enum and day-level season windows, independently seeded obligation strata and
  idempotent replay, and wind-profile validation at f2cc89fb85. Use §21.6 for shared time and hazard types.
- **BD-476/477/478/479/480/481/482/483/494/499.** BD-476 must distinguish disclosure-grade refusal 234 from
  verification wording refusal 491. Keep the concrete v5.0 fixture and five 125 negatives. When OPEN-CARB-1
  misses M3 or the oracle fails, close BD-478/482/494/499 via recorded Fail plus KILL-CARB-RENDER and retain
  held render 125. Preserve independent GATE-CARB-02/03 and record 50 minimum and 903 at pilot SD = C.
  If killed, add an M4 re-admission bead downstream of OPEN-CARB-1 evidence and the M3 disposition.
- **BD-402/487/489.** BD-402 owns M2 document outbox and refusal 420. BD-487 uses canonical ADR-DATA-09. BD-489
  owns M3 contractor award and qualification, 414 and 330 and `e2e/field_contractors.sh` (500 t from 600 t
  passes, 400 t or expired insurance holds). Include one reservation per occurrence and release-time recheck.
  Keep BD-402 as the prerequisite for BD-489's use of the existing outbox.
- **BD-501/502/503/504/505/506/507.** Put pin and client in BD-502, FA response mapping in BD-503 and the
  durable slot/phase and evidence-binding cases in BD-504. BD-504 requires BD-502 and BD-503. Add same-key
  Replan, no auto-resend on absence, validated human proof, 318/331, distinct Reversal key, and wrong/missing
  against evidence. BD-505 checks the fixed feed, batch key, true grade and document digest. BD-506 keeps
  posting-plan cert distinct from a report certificate. BD-507 records the fault gate and Real lookup hold.
- **BD-509–513/515/516.** BD-509 cites §25.5 for refusal codes. Include the two policy objects in BD-510
  and depletion conservation in BD-511. BD-512 cites §25.4/§25.7 and needs BD-509. It checks active control,
  matched gross, FIFO and 510/511/514. BD-513 covers KA-ACCT-1…6 including the 512 negative. BD-515 attaches
  the exact CashBridge and residuals. BD-516 cites §16.4 SustainedYieldClaim and §17.5 RoadCostCard.
