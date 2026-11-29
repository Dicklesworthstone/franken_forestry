# PART VI — VERIFICATION, GATES, KILLS AND RISKS

## 35. Verification doctrine

### 35.1 Gate claim types

| Claim | What it proves | What it does **not** prove | Evidence | Permitted wording |
|---|---|---|---|---|
| **Parity** | FrankenForestry reproduces a reference tool or published number from the same inputs | That either is right | Pinned oracle fixtures (§35.2) | "reproduces FVS-SN to 0.5% stand volume on fixture set F" |
| **Known answer** | It recovers seeded truth exactly or within calibrated intervals | That real forests behave like the generator | Sealed generator replicates, SBC, exact DP fixtures | "recovers T* = 28 and LEV = $333.53/ac exactly (KA-1a)"; "90/100 seeded parameters within 2 SE" |
| **Robust policy value** | A policy beats the declared baseline slate across the declared misspecification family, under alpha spending | That it will beat a real operator on real land | Confirmation receipts (§27) | "promoted on task T against slate S across family F at α_i; effect [lo, hi] per condition" |
| **Reconciliation** | Registered forecasts agree with reality as it resolved | That the next period will | Forecast registry, proper scores, e-processes (§10) | "80% intervals covered k of n resolved outcomes (cluster-adjusted)" |
| **Performance** | Speed and scale targets are met on named hardware | Correctness | Benchmarks with host, size and seed | "FS-1 confirmation request in 118 s on host H, 36 cores" |
| **Discipline** | Required process checks pass | Policy value | Controls and receipts | "contract inventory passes" |
| **Security** | Named controls hold on the tested scope | Attack frequency | Scoped tests | "no control breached" |

Register one primary ClaimType per gate. Label other checks as measurements and show each required predicate.

### 35.2 Oracles: pinned, separate, never regenerated from the candidate

- **Rule.** An oracle fixture is produced by a pinned external tool or a published source in a separate lab runner,
  is content-addressed, and is never regenerated from FrankenForestry output. Regenerating a fixture needs a bead,
  a reason and a reviewer who did not write the code under test. No oracle appears in the runtime or CI dependency
  graph of production crates (GATE-ORACLE-01).
- **Fixture capture record** (FMT-ORACLE-1, next to each fixture as canonical JSON):

```rust
// OracleCaptureRecord: S0 `fforest-core::assurance` (BD-271, B3D-WP-08-08); OracleId is BD-030's S0 id.
// T `fforest-verify::testpit` keeps the checks below.
pub enum OracleId { Tool { row: String }, Published { source: SourceId } }  // S0; §30.6 FF-ORA or §33.4 source
pub struct OracleCaptureRecord {
    oracle: OracleId,                       // a P5A §30.6 FF-ORA row, or a published source id
    tool_sha256: Option<Sha256>,             // required for Tool, absent for Published
    version: String, platform: String,      // tool tag or edition; OS, arch and toolchain of the lab runner
    inputs: Digest32, outputs: Digest32, command: String,
    captured_by: Principal, reviewed_by: Option<Principal>,   // required on regeneration (rule above)
    captured_at: ForestTime, licence: LicenceSet, bead: BeadId }
```

  `fforest-verify::testpit` rejects missing or self-oracle capture (exit 8) and output digest mismatch
  (FFOREST-REF-218, exit 8); `e2e/testpit.sh` lists, verifies and replays one fixture with structured logs.
  GATE-ORACLE-01 counts those rejections. M0 FVS capture uses an offline lab writer of the same §30.6 P-8 bytes,
  before WP-08 intake. Tool SHA-256 must match the FF-ORA pin (526/6). FA conformance uses GATE-FA-01.

### 35.3 Sealed truth and its custody

INV-P1 and §27.7 govern custody (`fforest-sealer` under its own OS user; C031). GATE-SEAL-01 consumes the §27.20
FMT-ATTACK-1 controls, separation probe and completed manual session. The §36.1 Security scope binds host,
build, uid, gid and mode. Repeat on scope change. App. D.6 limits the inference to the named mechanisms.

### 35.4 Property, metamorphic and replay tests

- **Balance witnesses.** Every growth step, merchandising split, haul and mill conversion emits a witness accounting
  for all sources, sinks and storage changes by basis (INV-GROW-2, INV-WOOD-1).
- **Metamorphic relations.** Each names the worlds where it must hold; running it elsewhere is a test bug.
  - Display relabelling preserves stochastic keys. At fixed per-acre state, doubling support doubles projected volume.
  - Doubling area doubles cash only with no fixed per-sale cost, no binding haul or mill capacity and zero
    own-harvest price impact (η = 0, §19); with η > 0 the larger basket share lowers price, which PX-08 tests.
  - In a zero-price fixture with nonnegative costs, equal continuation/obligations and feasible hold, harvest cannot
    win.
  - An extra competing mill never lowers the owner's best stumpage in the `PriceTaker` condition; under Layer-2
    strategic families that is a HYPOTHESIS GATE-MKT-03 tests.
- **Replay.** Any receipt replays bit-for-bit in its determinism class from the ledger: same inputs, build and
  class → identical outputs (INV-P5).
- **End-to-end scripts.** Root `e2e/` holds verb scripts with structured logs (command, envelope, exit code, timing,
  receipts) run in CI.

### 35.5 Independent counterexample search

**DESIGN (A15).** BD-735 extends the testpit with a standing independent search. A reviewer outside the mechanism
implementation freezes the admissible-domain predicates and failure modes, then varies discrete atoms and ties,
shared calibration shocks, rare liabilities, heavy tails, event order, storage and resource extremes, disconnected
support, rounding ties and metadata loss. Cover both legal boundary inputs and deliberately invalid inputs.
Minimize failures by deleting inputs or operations and shrinking numbers while the same predicate still fails.
Preserve raw and minimized input bytes, witness, independent expectation and scope as a named regression. Keep
the execution artifact independent of the candidate. Format FMT-ADVCASE-1 is this P-8 record:

```rust
// S0 `fforest-core::assurance` (BD-735, B3D-WP-08-08); the testpit search writes and checks it.
pub struct AdversarialCase {
    key: String, domain: Digest32, assumptions: Vec<String>, failure_mode: String,
    generator: Digest32, input: Digest32, minimized: Digest32, expected: Digest32,
    verdict: Digest32, reviewer: Principal }
```

Hash via `derive_key("FMT-ADVCASE-1")`. Track cells by assumption and failure mode, including untested cells
and infeasible combinations with rationale. Named traces cross-check the corresponding producer's oracle:

| Regression | Expected discriminator |
|---|---|
| KA-ADV-TIED (§10.6, M01) | Former tied-midrank alarm at observation 20; stationary rank support under the repair |
| KA-PROMO-RARE (§27.13, M04) | Zero-mean rare liability defeats the unsupported normal witness |
| KA-ADV-MOISTURE (§8, EC-04) | Enclose transformed moisture endpoints and keep the true excursion |
| KA-ADV-INTERIOR (§15.4, FS-14A) | Positive endpoints with a negative interior cannot certify the sign |
| KA-ADV-STALE (§12.3–§12.6, M10) | Replace the head under a stale contender; only the fenced owner can publish |

Each new assurance result binds the stated domain, retained source digests and an independently reviewed test or
proof. Generated-example counts report coverage only. An observed counterexample disproves a universal promise
within scope; a passing sample cannot prove that promise. A mechanism failure records InvalidMechanism (§36.1).

## 36. Gate register

Generated from the owning `PART-REGISTERS` blocks and arming map (§36.1, §40).

<!-- GEN:GATES -->

### 36.1 Gate semantics

A milestone consumes canonical gate runs, resolving aliases to their owner. Definitions in `registries/gates.toml`
freeze before the run (lesson L8); records in the ledger (§12) bind exact scope, execution and evidence (DESIGN):

```rust
// S0 `fforest-core::assurance` (BD-270, B3D-WP-08-08): ClaimType, GateRun, GateDef, Verdict,
// GateMeasurementRecord and GateAddendum. T `fforest-verify::gates` keeps the checks. Milestone and
// GateRecordId stay BD-030's; EvidenceOutcome and KillAssessment stay BD-733's.
pub enum Milestone { M0, M1, M2, M3, M4 }  // S0; §40.1 dates
pub enum ClaimType { Discipline, Security, Parity, KnownAnswer, RobustValue, Reconciliation, Performance }
pub struct GateRun { milestone: Milestone, scope: String, applicability: Option<String> } // frozen predicate
pub struct GateDef { id: GateId, claim: ClaimType, owner: SectionRef, runs: Vec<GateRun>, threshold: String,
    alias_of: Option<GateId>, arms: Vec<KillId>, alpha: Option<Ratio>,
    operating_curve: Vec<(String, Ratio)> } // truth/alternative scenarios; empty for named mechanism tests
pub enum Verdict { Pass, Fail, Indeterminate, Pending, NotApplicable }
pub enum EvidenceOutcome { ConfirmedUseful, ConfirmedHarmful, PracticallyEquivalent, InsufficientEvidence,
    BlockedByData, InvalidMechanism }
pub struct KillAssessment { kill: KillId, outcome: EvidenceOutcome, support: Digest32,
    material_band: Option<Digest32>, additional_evidence_cost: Option<Money>,
    research_option_value: Option<Money>, disposition: Digest32, reentry: Option<Digest32> }
pub type GateRecordId = Digest32;          // FMT-GATEREC-1 content digest
pub struct GateMeasurementRecord {
    gate: GateId, definition: Digest32, scope: String, milestone: Milestone, run: u32, alpha_run: Option<Ratio>,
    command: Vec<String>, exit_code: i32, inputs: Vec<Digest32>, outputs: Digest32,
    commit: GitObjectId, tree: GitObjectId, xtask_sha256: Sha256, // P-10 full ids; ADR-SCOPE-05 binds them
    cargo_lock_sha256: Sha256, host: HostId, measurements: Digest32, n: u64, n_eff: Option<Ratio>,
    synthetic: bool, verdict: Verdict, applicability_evidence: Option<Digest32>,
    dispositions: Vec<(KillId, Digest32)>, bead: BeadId }
// FMT-GATEADD-1: append-only addendum to a prior gate record (§36.1).
pub struct GateAddendum { prior: GateRecordId, study: Digest32, new_evidence: Digest32,
    checked_at: AnchoredTime, verdict: Verdict, assessment: Digest32, approved_by: Principal }
```

**FMT-GATE-1 (BD-007).** Its S0 row decoder is `fforest-core::assurance` (BD-270, B3D-WP-08-08); BD-007's
xtask writer stays std-only. §30.6 TOML `[[gate]]`: id, claim (enum spelling), owner, threshold and optional alias_of
are strings, arms is a string array, alpha is an optional ratio string, operating_curve an array of
[scenario, ratio-string] pairs. Ratios are reduced nonnegative decimal numerator/positive denominator.
`[[gate.runs]]` has milestone, scope and optional applicability strings. Sort gates by id and runs by
(milestone, scope); reject duplicate keys or run slots. Hash each decoded row's P-8 JSON with
`derive_key("FMT-GATE-1")` for `definition`. Aliases refer to the owner's run and carry no independent run.
BD-007 seeds the rows whose claim, owner and threshold the plan states. Every other gate's run bead registers
its row with `xtask gate record <GATE> --register <row.toml>` before the gate's first run, and each run bead adds
its own run slot that way before that slot's first run. A malformed or duplicate row, or a row inserted or changed
(other than by a new slot) after the gate's first run, refuses 240 (exit 8). GateDef has no argv: each record's
`command` holds it.

**FMT-GATEREC-1.** GateRecordId is `derive_key("FMT-GATEREC-1")` of the P-8 record. Enum spellings are strings,
absent fields null, digests and SHA-256 lowercase hex. `commit` and `tree` are the clean checkout's full P-10 object
ids (lowercase hex) and `xtask_sha256` the executing xtask binary; a dirty tree or a commit whose tree differs
refuses 240. GATE-CONTRACT-01 is Discipline; GATE-SEAL-01 is Security. Its scope string is P-8
`[host_id,binary_sha256,[uid,gid,mode]]`: provisioned HostId, executable SHA-256, probe effective UID/GID and
custody directory permission bits as integers. Freeze the tuple before execution. Validate exact scope, record host
and observed tuple; rerun on change. For new assurance runs the measurements bind §35.5's domain and independent
witness. A missing witness or failed admissible counterexample cannot yield Pass on its dependent assertion
(FFOREST-REF-240).

**FMT-GATEADD-1.** Append the P-8 `GateAddendum` under `derive_key("FMT-GATEADD-1")`. Verify the prior
record, same study, definition and scope, authenticated later availability and reviewer. It may add evidence
or qualify later wording from the same pre-registered study. Preserve the initial verdict, original inputs
and its budget. An expanded scope or new statistical experiment requires a registered run with fresh
allocation. Reject a detached parent, unsupported outcome or re-spend claim (240). Evidence for separate
milestone claim ceilings may cite this record without treating it as a second independent test.

**WP-00 export → WP-02 ledger.** `xtask gate record <GATE> -- <command>` executes argv directly for its
registered run (require explicit milestone/scope when several match). Hash P-8 ["execution", argv, exit,
stdout_hex, stderr_hex] under outputs; hash ["measurements", inputs, thresholds, controls, results] under
measurements. Both use `derive_key("FMT-GATEREC-1")`. Standalone xtask uses local P-8/SHA-256 and the
pinned L-01 transform (§31.7) without forestry crate imports. Export append-only
`docs/delivery/gates/<GATE>/<digest>.json` and digest-named evidence blobs: `outputs`, `measurements` and each
kill assessment are named by their derive-key digests above, every other blob (each `inputs` entry and
`Cargo.lock`, which intake rechecks against `cargo_lock_sha256`) by plain BLAKE3 of its raw bytes. WP-00/WP-01
close against verified exports. BD-540 validates and imports via S0/S1 idempotently by GateRecordId before
ledger closure, as one `CELL-EVID` record of the `Custom` kind GateRecord whose body is the record's CAS root.
BD-270 revalidates every record: missing proof, forged run or wrong definition/scope → FFOREST-REF-240/8;
synthetic `Reconciliation` → FFOREST-REF-259/8. BD-007, BD-540 and BD-270 check a record's `definition`
against `registries/gates.toml` as it stood at that record's `commit`, since a later run slot changes the row
digest. Only
`Pass`, predeclared `NotApplicable` with evidence, or `Fail` with fired kill and verified fallback closes a required
run (§40.1); a fallback that a bead builds is verified only once that bead passes (KILL-SUB-FSQL: BD-905, §30.11).
`Pending` and `Indeterminate` keep required runs open.

**Recorder protocol (BD-007).** `xtask gate record` takes `--bead <BeadId>` and runs argv with
`FFOREST_GATE_MEASURE` set to a fresh path, where the check writes one P-8 object: `inputs` (repo paths, which
the recorder hashes and stores), `thresholds` (`[name, value]`), `results` (`[name, value, met]`), `controls`
(one `[fixture, expected code, observed code or null, exit, output digest]` per planted negative, so planted runs
are controls of one record), `n`, `n_eff` and `synthetic`. The verdict is `Pass` iff exit 0, every control
observed its expected code and every result is met, else `Fail`; the document may only lower it to
`Indeterminate`, `Pending` or a predeclared `NotApplicable` with `applicability_evidence`. A missing or
non-canonical document refuses 240 and writes nothing. `run` is 1 + the highest exported run of that (gate,
milestone, scope); a record equal to an exported one in commit, tree, outputs and measurements is not
rewritten. `host` is the `registries/hosts.toml` id in `FFOREST_HOST`, whose os and arch must match (240). Blobs
live in `docs/delivery/gates/<GATE>/blobs/`. A provisional record is a verified export BD-540 has not yet
imported. `xtask gate closure --milestone <M>` lists each registered run of M as closed or open by the rule above.

**Unarmed kills and decision entries.** A kill that no registered run arms at a §37 checked-at milestone
(KILL-WOOD-1, KILL-WOOD-2, KILL-FCST-2, KILL-CAL-1, KILL-SUB-CLOSURES, the M1 KILL-GROW-COST check, KILL-GYM-4,
KILL-GYM-6 and the M2 leg of KILL-GYM-FAM) gets no
gates.toml row. Its bead writes one P-8 `KillAssessment` under `derive_key("FMT-GATEREC-1/kill-assessment")`,
exported append-only as `docs/delivery/kills/<KILL>/<digest>.json`: `support` is the FMT-CAS-1 root of a P-8
evidence object holding the run's measurement document and input digests, and `disposition` is the root of the
decision entry. A decision entry is one P-8 JSON file, written once, at
`docs/delivery/decisions/<YYYY-MM-DD>-<slug>.json` (id, date, bead, subject, inputs as sorted digests, outcome,
author `Principal`, supersedes). An OPEN item's choice or a bet's outcome is `docs/adr/<ID>.md` instead, citing
every digest; a gate run that needs it lists it in `inputs`. A bead whose deliverable is the entry closes `output=`
on a copy of its bytes in `docs/delivery/artifacts/` (§0.4). The milestone closer binds the assessment as it binds
an armed kill's disposition.

**Evidence and release decisions** (DESIGN, LD6-2; S0, BD-733). Evaluate instrument and contract validity first,
then source adequacy, then evidence against the frozen practical band or the owning kill's deterministic rule.
Every kill assessment and milestone closure carries `EvidenceOutcome` alongside the gate verdict; a §5.3 program
experiment, which has no gate run, records it as a `registries/programs.toml` `[[outcome]]` (§5.3). Keep the
gate record's disposition digest keyed by KillId; it addresses a P-8 `KillAssessment` under
`derive_key("FMT-GATEREC-1/kill-assessment")`. Closure retains the verdict and binds the same assessment receipts.

| Outcome | Consequence |
|---|---|
| ConfirmedUseful | Eligible to seek production adoption within the measured scope, subject to every gate |
| ConfirmedHarmful | Stop or remove the affected path; retain the evidence and fallback |
| PracticallyEquivalent | Choose the lower-overhead feasible option when the interval lies inside the frozen band |
| InsufficientEvidence | Run the next valued experiment, lower the claim or park with a re-entry condition |
| BlockedByData | Keep the claim and dependent gate closed pending the specified rights, source or sample |
| InvalidMechanism | Suspend dependent assurance immediately; repair and verify on fresh and regression fixtures |

Retain unsupported cases rather than coding them as no benefit. When further evidence is possible, record its
estimated cost, the research option value on a stated basis and their source. Unknown costs or value remain
explicit. The scoped decision records the owner, spending authority, fallback, next experiment or parking
condition. Registry rules distinguish confirmed failure from an absence of support; a deterministic exact
refutation can be conclusive without a sampling interval.

### 36.2 Re-running a gate

- **When.** Run scheduled checks at their registered scopes. A repeat within one scope needs a documented fix bead or
  a prospectively registered extension. Retain every run and apply the statistical rule below.
- **Statistical gates outside task/lane ledgers.** Run 1 spends α; run j ≥ 2 uses fresh draws at α/[(j − 1)j] (α/2,
  then α/6, …), restating the threshold and both pass probabilities before the run. Lifetime false-pass probability
  is at most 2α. VALUE and forecast studies use their own α_i ledgers; re-reading a running study or report spends
  nothing. For GATE-FCST-03, bind the forecast study digest, §10.6 design, raw n vs n_req, archive ρ bound,
  ≤ 38 alarms in 2,000 full-horizon null replays, and separate admission/skill results in `measurements`; distinct M3
  and M4 scope records cite the same study digest and spend no new α (§10.9, §36.1). The calibration gates run once
  at M1 as their own run and budget line, never under GATE-GYM-COST-01 (cost
  in §10.9). A re-run of GATE-CAL-02 (N = 2,000 null worlds, CP upper bound ≤ 0.05; DERIVATION,
  `planning/repro/appendix_d.py`):

  | Run | α | Pass if alarms ≤ | P(pass) at true rate 3.0% / 3.5% / 5.0% |
  |---|---|---|---|
  | 1 | 0.05 | 83 | 0.998 / 0.947 / 0.042 |
  | 2 | 0.025 | 80 | 0.995 / 0.897 / 0.020 |
  | 3 | 0.0083 | 76 | 0.982 / 0.788 / 0.006 |

- **Deterministic batteries** (known answers, planted exploits, red-team lists, registry checks such as GATE-REG-01
  and GATE-WEDGE-01) spend no α. Preserve the failed fixture as a regression; admission also uses fresh fixtures.
  Report per-run and per-fixture results; only fixtures drawn by seed from a registered generator carry a rate bound
  (App. D.6).

## 37. Kill criteria and fallbacks

Each checked kill records the §36.1 typed assessment, evidence, fallback ADR and any fallback bead. Applying a
fallback in a release does not close the research option. Re-entry requires new admissible evidence or a changed
mechanism with fresh verification, never relabeling the same run. Missing-data and insufficient-evidence outcomes
preserve their separate sources, recovery steps and claim ceilings. Checked at lists every formal checkpoint; phase or
event triggers use the owning section's clock. Generated from the part registers and arming map.

<!-- GEN:KILLS -->

## 38. Pre-mortem and risk register

### 38.1 Pre-mortem: "It is 2029 and FrankenForestry failed. Why?"

Twelve causes were named. Nine are standing risks, tracked as their §38.2 row: PM-2 = RISK-09, PM-4 = RISK-07 and
RISK-08, PM-5 = RISK-14, PM-6 = RISK-03, PM-7 = RISK-02, PM-8 = RISK-01, PM-10 = RISK-05 and RISK-06, PM-11 = RISK-04,
PM-12 = RISK-13. The other three:

| PM | Cause | Earliest signal | Countermeasure in this plan |
|---|---|---|---|
| PM-1 | Breadth: M0 never closed because off-wedge subsystems were started | M2–M3: crates outside the milestone allowlist; M0 gates still open | Milestone-locked allowlists in CI (GATE-SCOPE-01); M0 freeze at the end of month 3 |
| PM-3 | GIS sinkhole: pure-Rust geospatial work ate the schedule | M3: Landbase still not compiled from real data | Geometry off the M0 gate; oracle lane (external preprocessing, marked Transferred) by month 3 (§13) |
| PM-9 | The authority model was bypassed by file or key access | Any GATE-AUTH or GATE-SEAL success | Separate OS users for authority and sealer; public-key roots; no agent-readable key (§28, §35.3) |

### 38.2 Risk register

Watched every milestone; likelihood and impact (H/M/L) are the lead's judgement (DESIGN), and each response is
pre-committed, usually a §37 fallback.

| Risk | What could go wrong | L | I | Trigger | Pre-committed response | Section |
|---|---|---|---|---|---|---|
| RISK-01 | Treatment response (thinning, fertilization, herbicide, genetics) has no free calibration data, so silvicultural contrasts never certify | H | H | GATE-GROW-CONTRAST-01 < 0.75 at M2 | KILL-GROW-CONTRAST; response families stay misspecification axes | §14, §15 |
| RISK-02 | Value headroom over a competent operator is modest: robust central ≈ $8.6/ac/yr (C040), of which the gym models about $2.1 (§2) | H | M | GATE-VALUE-01 futility at M2 | KILL-VALUE-1 (BET-6); the operating-cost claim rests on GATE-OPEX-01 (BET-8) | §1.4, §2, §20 |
| RISK-03 | Real-world skill claims arrive slowly: aggregate Southern stumpage never powers within 24 months | H | M | A TTPT issue > 88 days late, or < 5 Southern release epochs at M12 (PM-6; C100) | Report descriptively. Auction and FIA-panel lanes carry the skill gates (GATE-FCST-03). KILL-FCST-1 by M4 | §10, §33.9 |
| RISK-04 | The licence rider's application to agent-operated gym use is unresolved | M | H | No owner decision by the end of month 3 (OPEN-SUB-RIDER, §39.2) | The §30.7 OPEN-SUB-RIDER default holds (unmodified rider, allowlisted targets only); `doctor` reports it | §30, App. F |
| RISK-05 | Upstream pace: FrankenSim card packs, fsqlite on asupersync 0.7, fsci MILP bounds and FA forestry units land late or never | M | M | A UA ask unlanded after 2 × 12 weeks | Each ask's "until it lands" path ships: downstream cards, a separate ingest closure, ≤ 50-block MILP, money-only FA legs (KILL-SUB-*) | §30, §32, §34 |
| RISK-06 | asupersync 0.7 API churn breaks the runtime admission | M | M | Two pin bumps in a quarter breaking GATE-SUB-01 | One owner crate. Kernels never see `Cx`. Pin policy P-1…P-6 limits the blast radius to `fforest-runtime` | §30 |
| RISK-07 | Federal data disruption: FIADB releases slow or stop, LANDFIRE or LCMS cadence changes | M | H | FIADB lag > 24 months, or a mirror fails GATE-DATA-02 | KILL-DATA-02; the Week-1 mirrors exist for this | §33 |
| RISK-08 | A confidentiality breach: de-fuzzed FIA plot coordinates, TPO mill data or parcel PII leak (7 U.S.C. § 2276, 16 U.S.C. § 1642(e) [U]) | L | H | Any GATE-DATA-01 or GATE-LEAK-01 failure, or a fuzzed-coordinate join | Covariates coarser than the fuzz; KILL-DATA-03 | §33.6, §28.11 |
| RISK-09 | Agents reward-hack the gym: they learn the simulator, not forestry | M | H | A promoted policy collapses under one added misspecification class, or a PX fixture passes | Misspecification family, seeded exploit fixtures each milestone, random-walk controls, α-spending; KILL-GYM-7 | §27 |
| RISK-10 | Sealed truth leaks to the agent account (file, cache, timing or refusal metadata) | L | H | Any GATE-SEAL-01 or GATE-LEAK-01 success | KILL-GYM-SEAL; separate OS user, receipts only | §27.7, §35.3 |
| RISK-11 | Compute cost: confirmation at joint power exceeds budget at FS-1 scale | M | M | GATE-GYM-COST-01 fails (§27.20) | KILL-GROW-COST; one task per replicate | §14.8, §27.14 |
| RISK-12 | LLM-in-the-loop scoring is unaffordable (§1.3, C048) | H | M | Live step scoring proposed | Score frozen `PolicyArtifact`; live lane descriptive and capped (KILL-GYM-4) | §27.3 |
| RISK-13 | Owner bandwidth: ratification, signature acts and gate review queue up | M | M | Plan-of-record queue > 2 weeks, > 10 re-ratifications a month, or ratifiers rubber-stamp (GATE-REVIEW-01) | One-screen DecisionCards. KILL-AUTH-RATIFY; KILL-AUTH-DEVIATE: per-effect tokens for R2. Mandates only where the arithmetic closes (D-13) | §26, §28 |
| RISK-14 | Process records overstate progress (L5) | M | H | Unrecorded gate or duplicate close evidence | Own-evidence closes (§0.4), re-validated gate records (§36.1), GATE-REG-01 | §36 |
| RISK-15 | Regulatory and protocol editions change under a running plan (CAR, state FPAs, BC FRPA) | M | M | A rule edition published after a plan is ratified | Rule editions are typed; mixed editions are refused. Obligations go `Stale`, never silently `Satisfied` | §22, §23 |
| RISK-16 | Real-world actuation causes harm: a wrong effect is executed, or an uncertain send is resent | L | H | Any unreconciled `Unknown` send, or an effect outside its mandate | Real stays closed until the signature primitive and the separation proof exist. Exit 9 forbids blind retry. Signature acts are per effect | §28 |

## 39. OPEN register and the decision rule

### 39.1 The decision rule

Every OPEN item has an owner who can decide it, a deadline expressed as a milestone or the gate it blocks, a
fail-closed default that applies until it is decided, and the evidence that would decide it. An OPEN item past its
deadline is escalated at the next milestone review; its default stays in force and the plan records that the
default, not a decision, governs. Nothing is decided by silence.

### 39.2 Owner decisions needed first

Owner decisions and setup, in their due phases. Each owning section keeps its detailed decision rule (§39.3).

| Item | Decision | Due | Default until decided | What it blocks if left open |
|---|---|---|---|---|
| OPEN-SUB-RIDER (D-14) | How the licence rider applies to an agent-operated gym and to distribution | M0 (end of month 3), not an exit gate | Rider unmodified; releases only to allowlisted targets (`registries/distribution_targets.toml`, empty by default; FFOREST-REF-269) | Any external distribution; nothing internal |
| ADR-NAME-01 | Confirm `fforest-*`, `fforest`, `FFOREST-REF-nnn` (§6.1) | M0, week 1 | Names as in §6.1 | Crate publication only |
| ADR-WEDGE-01 | Confirm the wedge: `Analog-SabinePine-01`, a 10–25k ac East TX / W. LA basket | M0, week 2 | As stated in §5.2 | WP-10 world spec |
| Host setup | Provision separate service users (`fforest-mirror`, `fforest-sealer`, `fforest-authd`); verify with `doctor` | mirror M0 week 1, before the Week-1 capture; sealer M0 month 2; authd M2 | service unavailable until checked | Week-1 capture and mirror verbs (BD-115, BD-098), receipts (BD-087) or Real authority respectively |
| OPEN-PARTNER-1 | First design partner and its data terms, with the eligibilities they grant (§40.8) | M0 | Public data only; `registries/partners.toml` live with no ratified row | WP-19 partner admission and trial design |
| OPEN-CI-1 | Amend ADR-SCOPE-05 (dsr runs `xtask ci`; no GitHub Actions workflow)? (§31.11) | M0 | ADR-SCOPE-05 as written | A hosted CI workflow only |
| OPEN-AUTH-8 | Name the root humans for a one-owner deployment | M2 | Owner is the sole root; dual-control classes unavailable | Dual-control effect classes in Shadow |
| OPEN-AUTH-10 | Choose external witness for anchoring (§28.17) | M2; prove interim witness in week 1 | operator-held Git remote with signed receive receipt; else FFOREST-REF-225 | external anchoring |
| OPEN-GYM-2 | Task discount rate | M1 | 5% real effective; ranks also at ±1 point | First confirmation receipt |
| OPEN-THESIS-1 | Success threshold for "massive"; ratify ADR-CHARTER-01 and `RiskPreference` (§1.4; C024, C041) | M1, before GATE-VALUE-01's definition freezes | No success claim; GATE-VALUE-01 reports its lower bound against $0 only | Thesis wording at M2 |
| OPEN-THESIS-2 | Approve matched REIT/TIMO 10-K G&A schedule: filing/year, labor, functions, acres, currency, adjustments (§1.4; C040) | M1 | overhead unranked and cost claim closed | GATE-OPEX-01 qualification only |
| OPEN-WOOD-1 (D-12) | Which Shadow tenant supplies MVC-2 quotes, slots and crews | M2 | Fixed prices and shocks; no executable offer machinery | GATE-WOOD-05, quote-book pricing |
| OPEN-FIELD-2 | The tenant field-data agreement | M3 | No Shadow field lane | GATE-FIELD-01…03 on tenant data |
| OPEN-AUTH-11 | Data rights and scoped trial authority | M2 | Synthetic Shadow (§28.4) | Partner intake, trial |
| OPEN-OBL-3 | Which acts statute requires a human to sign, per jurisdiction | M2 | Every unregistered act requires a human signature (§23.7) | Mandates over those acts |
| OPEN-DATA-8 | Fund and admit independent private MVC-2 metrology (L4) | M2 | L3 on public MVC-0/1; no T4 intake (§33.11) | Private-metrology calibration |
| OPEN-ENV-1 | A seventh no-claim flag for appraisal opinions | M2 | Word ban plus the §20 no-claim statement | Appraisal-grade wording |

### 39.3 Index of OPEN items by section

Generated from the part registers by `planning/tools/gen_registers.py`: every OPEN id under its owning section,
whose OPEN subsection gives the question, owner, deadline and fail-closed default (§39.1). `assemble_plan.py` warns
on a register row with no default.

<!-- GEN:OPEN -->

```PART-REGISTERS
GATE-ORACLE-01 | Discipline: no oracle (FVS, HiGHS, GDAL, PROJ) in production or CI graphs; fixtures carry capture records | §35.2
FMT-GATE-1 | registries/gates.toml gate definitions (runs, threshold, alias, operating curve, armed kills) | §36.1
FMT-GATEREC-1 | GateMeasurementRecord P-8 canonical JSON ledger entry (scope, run, command, measurements, dispositions) | §36.1
FMT-GATEADD-1 | Append-only gate evidence and ceilings on a prior run | §36.1
FMT-ORACLE-1 | OracleCaptureRecord next to each oracle fixture: oracle, version, digests, command, reviewer | §35.2
FMT-ADVCASE-1 | Independent counterexample, domain and minimized regression record | §35.5
```
