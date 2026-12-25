# fforest-verify contract

Status: partial implementation (§0.4), including finite-law scores (BD-273), forestry race/coverage monitors (BD-274),
and sequential randomized drift ranks (BD-650).
Determinism: exact bounded rational probabilities and rational scores; fixed-order IEEE-754
basic arithmetic for scalar projections. No platform transcendental functions are used: the lifted
`monitors::eproc` calls only L-02's deterministic `fforest_core::lift::det`.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): KAs, oracles, exploits, scores, e-proc, gates. Layer: K4 (`scores`, `monitors`, `forecast`) and T (`testpit`, `gates`, `t-layer` feature, default off) (§31.5). Closure: main. Unlocked at M0.

## Ownership and exclusions

`scores` owns checked finite-law, empirical-ensemble and explicit point-mass CRPS; exact binary
and multicategory Brier; two-quantile interval scores; randomized PIT; 50/80/95% central coverage;
registered-support normalization; attained best/worst missing-slot scores; and auction outcome
scoring. It depends only on S0 `fforest-core` and std. It reads no ledger, files, network, clock,
environment or random source.

`monitors::eproc` is the L-04 lift of FrankenSim's anytime-valid inference module (see Stack, lifts and
analogues). The forestry `monitors::PairwiseRace` and `monitors::BlockPair` now fold frozen
forecast-score and coverage units with explicit null contracts and conservative missingness (partial BD-274).
`monitors::DriftMonitor` adds sequential randomized ranks, conservative wealth enclosures and
strict random-material audit replay (partial BD-650).
`scores::rule` adds the frozen `ScoringRule` codec (`LossSpan`, `SlotWeights`, `Span`, `ScoringRule`),
and `forecast::{record, study, rules, pairing, resolution}` add `FMT-FCST-1/2`, `FMT-STUDY-1`,
`FMT-RESOLVE-1`, `counts`/`rule_wording` (ADR-FCST-02), `pairable`/`paired_difference` (ADR-FCST-01),
and `order_release`/`scoring_choice`/`void_for_status` (ADR-FCST-03; partial BD-277/278/279/281).
Other forestry monitor variants, continuous distribution scores, the floored log diagnostic,
settlement receipts, and external BD-116 bootchain oracle vectors remain pending. This does not
close BD-273, BD-274, BD-277..282, BD-650 or any milestone.

### Forestry moment monitor integration (partial BD-274)

The monitors::forestry module owns NullContract, the forestry PairwiseRace,
BlockPair, and an exact BlockRoster. FMT-NULL-1 uses the plan's eleven named
P-8 fields and hash domain, with reduced Ratio strings and retained review
references. It checks the exact field set, monitor kind, basis and alpha.
Diagnostic contracts have null alpha; other bases require alpha strictly
between zero and one. A monitor freezes a validated copy and digest, so
subsequent caller edits cannot change its path.

The one-sided race consumes existing RaceInput results, preserving their exact
raw difference, slot counts and RaceEstimand. Its advance_forecasts adapter
evaluates a ForecastRaceUnit on the supplied raw outcomes before folding once.
The adapter uses the same outcome for both forecasts and preserves all unresolved
slots. A PerSlot race remains a statement about normalized differences; the raw
mean is descriptive. The lower-level advance requires already scored inputs;
it checks the bounds, counts and estimand but does not reconstruct a study.

BlockRoster freezes distinct forecast IDs and positive exact weights. It requires
exactly one explicit observation per ID and evaluates in ID order. Missing, Void
and Redacted slots remain in the weight denominator and contribute zero to both
arms. The down observations are exact complements of the resolved observations,
computed before aggregation; they are not 1 - x_up. A block with no resolved
slots is (0,0) and still advances. Empty blocks and roster substitutions refuse.
BlockPair constructs separate up/down nulls from the exact m and 1-m.

Both monitor types accept only the next zero-based ordinal. Duplicate/skipped
ordinals, invalid inputs, scoring failures, arithmetic exhaustion and non-finite
states refuse before any fold is committed. State has no persistence codec:
folding the original ordered inputs recreates the same floating path. Numerical
crossings retain their first ordinal even if wealth subsequently falls. There is
no implicit rearm or reset, and no alpha allocation is invented. Two-arm wealth
uses a stable log-space mixture, avoiding overflow on long successful paths.

Rational observations project down to binary64, and each exact null mean projects
up, using integer comparisons against the binary64 significand. Alpha projects
down. An interior null that projects to an endpoint refuses before the lifted
constructor can panic. Exact inputs and consumed scalar projections are retained
in each step. The lifted deterministic log-wealth computation remains ordinary
floating arithmetic, not a certified outward enclosure or a finite-precision
proof of the nominal error guarantee.

ProofAdmission::DiagnosticOnly always produces a diagnostic path, even when a
review reference is present. ReviewedConditionalMoments explicitly records the
caller's admission of the exact contract digest and requires a retained review
reference and the ConditionalMoments basis. ProofBacked records that caller
decision; this module does not authenticate or inspect the referenced proof,
verify its study bindings, attest pre-registration, admit a resolution, issue
calibration evidence, or grant authority. A mere document pointer or numerical
crossing therefore supplies no authoritative evidence. The caller must bind the
frozen study's estimand, weights, spans, update calendar and proof to
order_and_scope before using the kernel.

The tests target the plan's coverage known answers: at mean 4/5 and observed
coverage 1/2, e is approximately 26.534139352797673 after 24 units and
103.44663880868332 after 32, first crossing 100 at the 32nd unit. Tests cover
real frozen Brier forecasts, conservative missingness, exact weighted blocks,
ordinal refusal atomicity, refold equality, contract binding, directed projection
and long log-space paths. The monitors_probe example supplies synthetic forecast
and coverage histories with diagnostic labels. The 16 forestry monitor regression tests compile and pass with the pinned
nightly-2026-08-31 toolchain. Synthetic examples do not supply proof admission or
calibration-gate evidence. This does not complete the other BD-274 monitor
variants, FMT-SETTLE-2, ledger publication, forecast admission, proof verification,
or milestone acceptance.

### Sequential randomized drift ranks (partial BD-650)

`monitors::drift` implements ADR-FCST-08 on a fresh stream. Every observed residual
is ranked against all earlier observed residuals in the epoch; signed zeros tie,
and nonfinite residuals refuse before mutation. Unbiased bounded rejection sampling
chooses the insertion rank over the entire tie range, consumes at least one word,
and retains rejected words. The two wealth arms multiply by the exact rational
factors (n + 2R - 1)/(2n) and (3n - 2R + 1)/(2n). Binary64 enclosures round
conservatively, including underflow and overflow. A crossing requires the mixture's
lower bound to reach a conservatively rounded upper threshold 1/alpha; an upper
bound crossing alone has no effect.

DriftRegistration freezes study, segment and monitor references, epoch, first due
ordinal, alpha, allocation reference and randomness kind, bound together with the
exact NullContract. RankProofAdmission records explicit caller admission to a reviewed
rank-exchangeability proof; a document reference alone is insufficient. The driver
authenticates that proof, the frozen fit/score/order and independent live entropy.
PhiloxFixture paths always remain diagnostic. Replay verifies every consumed word
against the keyed (study, segment, epoch, ordinal, "drift-rank") stream. Mechanism
tests and deterministic replay do not establish statistical validity, calibration
or authority.

### SequentialPit calibration monitor (BD-275), InvestigationCase automaton (BD-276), and Honesty K4 core (BD-286)

- `monitors::seqpit` (pure K4, BD-275) owns `UpdateUnit`, `ResolutionOrder`, `PitSlot`,
  `PitObs`, `SequentialPit` (`loc` at `1/2`, `disp` at `1/3`, alarming at `2/alpha = 200`),
  `DiagnosticCusum` (`k = 0.5, h = 6.25`, always `Diagnostic`), `Monitor`, `AlarmLevels`,
  B3D-WP-08-28 `fixture_v` (`derive_key("FFOREST-PHILOX-1/fixture")` over `[question, "seqpit-v"]`),
  10-bin PIT histograms, worst-value missingness (`0` to both complemented arms), and
  `ClaimLabel::Hypothesis` until `GATE-CAL-01` records measured latency.
- `forecast::investigation` (pure K4, BD-276) owns `MonitorKey`, `ProbeRef`, `Correction`,
  `InvestigationState`, `CaseDisposition`, `InvestigationCase`, `InvCaseRecord` (`FMT-INVCASE-1`),
  `case_id` (`FMT-INVCASE-1/case`), `close_subject` (`FMT-INVCASE-1/close`), `scan_alarms`
  (skipping `Diagnostic` monitors, implicit `Armed`), idempotent `open_case`, `add_probe` (`235`),
  exact rational `compute_catch_all_debit` (`3/20 -> 1/10` at `1/20`, `3/20 -> 1/8` at `1/10`,
  `6/100` refused `490`), `close_case` (`330`/exit 7 non-Human, `247` unverified/mismatch, `181`
  on `ValidationOnly` `Recalibrated`, `110`/exit 2 illegal transitions with state in `fix_hint`),
  and `rearm_case` (`epoch + 1`, wealth 1).
- `forecast::honesty` (pure K4, BD-286; zero `fforest_market` imports) owns log-space `weights`
  (strictly positive, KAT `0.5 -> 0.1192`), `SignEFactor::new` enforcing `E_{p0}[f] <= 1` in exact
  `Ratio` (`FFOREST-REF-248` `InvalidEFactor`, exit 3 on the `1.36` skip design), `exclusion`
  (`K=1` bar 20, `K=5` bar 100, `causal_identified = false => Ambiguity`), `discovery_weight`
  (hindcasts never prune), private-constructor `SkillSentence` minted only by `render_skill`
  (`226` on unsupported or estimand-mismatched claims), and `lint_skill_wording_text` exercised by
  the `t-layer` integration test `tests/skill_wording.rs`.

### Lane power, FMT-CALCERT-1, hindcast/regime guards, and cohort settlement (BD-283, BD-284, BD-285)

- `forecast::power` (pure K4, BD-283) owns L-02 `det` fixed-n power (`fixed_n_required`), MDE
  (`mde`), diagnostic-only Kish `n_eff`, exact binomial coverage-alarm power, alpha-spending
  inflation, Poisson catastrophe events, incomplete-beta lower F-quantile and archive `rho` bound,
  capped-bet Philox simulation (`BetSim`/`n80`, `required_n`), and raw-`n` lane admission (`admit`,
  `admit_detailed`, `FFOREST-REF-226`, never admitting on `n_eff`).
- `forecast::calcert` (pure K4, BD-283) owns `FMT-CALCERT-1` `CalibrationCertificate` and
  `CalibrationMetric` P-8 codecs, `cal_cert_scope` delegating to BD-052 `CalCertScope::compute_interval`,
  outward-rounded worst-case-missingness Hoeffding confidence regions, `181` refusal on
  `ValidationOnly` studies, and `230` refusal on unallocated fixed-n certificates over
  `AnytimeValid` repeated looks.
- `forecast::regime` (pure K4, BD-284) owns G-FCST-4 hindcast classification (`is_hindcast`,
  `is_hindcast_bounds`, `refuse_hindcast_as_prospective` `228`/`NL-12`), `vintage_split_id` under
  `FMT-STUDY-1/vintage-split`, and G-FCST-5 mixed-regime conflict checks (`regime_conflict`,
  `check_single_regime`, `FFOREST-REF-230`).

### GATE-CAL world families and `FMT-CALPLAN-1` run plans (BD-292)

- `forecast::cal` (pure K4, BD-292; `B3D-WP-08-01`, `B3D-WP-08-82`, `B3D-WP-08-83`, `B3D-WP-08-84`,
  `B3D-WP-10-37`, `B3D-LEAD-22e`, `B3D-FINAL2-09`) owns `CalChallenge`, `CalTarget`, `CalArm`,
  `CalThresholds`, `CalBudget`, read-only `CalRunPlan` (`design_v1` with fixed `R = 500`, 24 slots,
  onset 13, hidden `(13, 24)`, 2,000 × 24 nulls, exact `1505/36` core-h quote, `decode`,
  `verify_frozen`), `calibration_suite_contracts` / `calibration_suite_digests` (`Coverage`,
  `SequentialPit`, diagnostic `Cusum`), `CalWorldRow`, `CalCampaignKind`, `CalCampaignResult`
  (`FMT-CALPLAN-1/result`), `wedge_slots_on_growth_calendar`, and `encode_wedge_binding_entry`,
  frozen by goldens under `tests/golden/cal_plan/`.
- `gates::cal_plan` (Layer T behind `t-layer`, zero S1 library dependency per `B3D-WP-08-94`) owns
  `PlanCasStore`, idempotent `freeze`, `read_and_verify`, `budget_quote_line`, and
  `write_wedge_binding_entry`, exercised by `examples/cal_plan_probe.rs` and `e2e/wp08_cal_plan.sh`.
- `forecast::settle` (pure K4, BD-285) owns `FMT-SETTLE-2` writer/decoder (`SettlementReceipt`),
  `FMT-SETTLE-1` v1 legacy decoder (`LegacySettlementReceipt`, refusing `229` on pooling),
  frozen `UpdateUnit` partitioning (`QuarterMerge`, `SubQuarterSlice`, `FixedEpisodePeriods`),
  `B3D-WP-08-21` law/rule projection (`score_projected`), `rank_audit_monitor`, and `settle_unit`
  delegating directly to BD-273 `RaceRoster` and BD-274/BD-275 monitors.

Each resolved update returns a FMT-RANKAUDIT-1 record and exact little-endian word
material addressed by the pure S0 FMT-CAS-1 framing. The strict version-1 P-8 codec
rejects malformed ranks, extra/missing/duplicate fields and noncanonical bytes with
218. Replay independently checks registration, expected settlement, monitor, epoch,
ordinal, recomputed full tie range, rank, exact consumed material and its CAS root.
Contradictions refuse 219 atomically. Missing audit or material stays diagnostic.
Immediate identical retries return the original step; changed input on retry refuses
219. Whole-stream replay refuses duplicate or skipped due ordinals.

Missing, Void and Redacted updates retain due ordinals without adding residuals or
changing wealth. They end future proof-backed inference unless the caller separately
admits the contract's selection-preservation proof. Any diagnostic downgrade is
permanent within the instance. Numerical and proof-backed historical crossing
ordinals are separate and sticky: a later diagnostic suffix cannot erase an earlier
valid-prefix alarm. Crossing lookup checks the segment digest and epoch. New
instances start with empty residuals and unit wealth; there is no warm start or
in-place rearm. The driver owns separately charging each new epoch's alpha allocation.

Frozen resource limits bound updates, retained observations, actual predecessor
comparisons (both < and <=), words per draw and total material. Failed validation,
replay or capacity checks leave the monitor unchanged. The 23 tests in tests/drift.rs
cover exact tied-permutation probabilities, rational wealth enclosures, known
crossings, the old stationary false alarm, five 400-by-64 null families, source
separation, audit integrity, missingness and resource/overflow boundaries.
`cargo run -p fforest-verify --example drift_probe` demonstrates diagnostic
monitoring, replay and rejection of substituted fixture material.

This remains a pure partial BD-650 slice. Full SegmentKey/MonitorKey registration,
authenticated proof review, protected entropy acquisition/storage, atomic
settlement/audit ledger publication, rearm allocation accounting, conformal 237
integration and calibration-certificate effects remain driver/integration work.
The lifted eproc::hardening::DriftMonitor is neither changed nor called.

## Public types and formats

`FiniteLaw` admits explicit finite atoms with exact `Ratio` probabilities, equally weighted
ensembles, Dirac and Bernoulli laws. Admission validates every supplied location, removes
zero-weight locations, sorts and merges identical locations, and requires a total probability
of exactly one. `Atom` is an input DTO; admitted laws have private fields. One input roster is
limited to `MAX_ATOMS` (one million) before filtering or merging.

`ScoreDomain` retains both inclusive endpoints and their finite positive width. `ScoreBounds`
records attained minimum/maximum losses over that outcome domain. `IntervalForecast` retains
its two ordered finite quantiles and exact nominal level. `Coverage` reports central 50/80/95%
membership. Exact counterparts `crps_exact` and `interval_score_exact` accept rational scalar
projections; `brier` and the randomized finite-law PIT return exact `Ratio` values.

`crps_pair_bounds_exact` and `brier_pair_bounds` derive the attained signed
range and symmetric span for baseline loss minus candidate loss on a shared
outcome. The finite CRPS kernel evaluates the exact difference at the domain
endpoints and at both laws' atom locations in one sweep after sorting.
Its output is in raw score units. An identical pair has zero span.

`RaceRoster` freezes forecast IDs, positive weights and common or per-slot
spans for one update unit. Evaluation requires an explicit state for every
ID and returns the exact weighted raw difference and bounded race input.
Missing, void and redacted outcomes each contribute the worst normalized
difference. Counts retain the distinction. This arithmetic is upstream of
conditional-null review, e-process updates and ledger settlement.

`ForecastRaceUnit` binds both predictions, weights, and the score rule for
every forecast ID before resolution. A unit admits either binary Brier or
finite rational CRPS divided by the common frozen support width. The caller
can select a common unit span or a tight span derived separately for each pair.
One call scores raw outcomes and accounts for each slot in the race input.
The finite-law input budget is one million atoms across the whole unit.

`StatusSet` freezes an ordered, nonempty set of auction statuses. `StatusLaw` requires exactly
one probability per status in declaration order, summing exactly to one. `AuctionForecast`
retains the status law, conditional normalized-price law, `PriceNorm` and nonnegative price
weight. `PriceObservation` carries the observed price and positive matching normalizer.
`AuctionScore` preserves its exact status term, optional price term, weight and scalar total.
`ScoreOutcome` distinguishes `Scored`, unscored `Void`, and `Missing`.

The shared rational known answers are retained in `tests/golden/scores/crps_kat.json` for future
K1 parity without introducing a dependency from growth into verification. These input kernels
do not yet encode a frozen FMT-FCST-2 scoring rule.

### Forecast identity, procedure segmentation and v1 exclusion (BD-065)

`fforest_verify::forecast` (K4) owns `ForecasterIdentity`, `CorrectionTag`, `SegmentKey`,
`LegacyAuthorSegment`, `StoredSegment`, `PoolingMember`, `pooling_rule_digest`,
`execution_manifest_digest`, and `check_pooling_members` (ADR-LEDGER-05, INV-FCST-5,
B3D-WP-02a-02/-08/-26, B3D-LEAD-02, B3D-WP-08-39):

- **`FMT-FORECASTER-1` (`ForecasterIdentity`):** canonical P-8 v1 object over all six digest fields
  (`data_contract`, `fitting_and_update`, `model`, `pooling_rule`, `prompt_and_config`, `tools`);
  id = `BLAKE3 derive_key("FMT-FORECASTER-1")` over P-8 bytes.
  - Golden P-8 bytes (all 6 digests repeated `0x11`..`0x66`):
    `{"data_contract":"5555555555555555555555555555555555555555555555555555555555555555","fitting_and_update":"4444444444444444444444444444444444444444444444444444444444444444","model":"1111111111111111111111111111111111111111111111111111111111111111","pooling_rule":"6666666666666666666666666666666666666666666666666666666666666666","prompt_and_config":"2222222222222222222222222222222222222222222222222222222222222222","tools":"3333333333333333333333333333333333333333333333333333333333333333"}`
  - Golden id (`FMT-FORECASTER-1`): `33de9919e0205d214c078190e2b446d66bf8cac1a6e50fc8012f9b3cd7bdca02`
- **`FMT-FORECASTER-1/pooling-rule` (`pooling_rule_digest`, B3D-WP-08-39):**
  - Golden P-8 bytes: `{"executions":["agent:codex/*"],"null":"7777777777777777777777777777777777777777777777777777777777777777","slots":["ST-0001"]}`
  - Golden digest: `7192b480b32d551fe5a56e120c6f7ae44a6233bf49b44bbcc25fe31b0a043f12`
- **`FMT-FORECASTER-1/execution` (`execution_manifest_digest`, B3D-WP-08-39):**
  - Golden P-8 bytes: `{"forecaster":"33de9919e0205d214c078190e2b446d66bf8cac1a6e50fc8012f9b3cd7bdca02","info_set":"8888888888888888888888888888888888888888888888888888888888888888","session":"sess-0001"}`
  - Golden digest: `ca13cb844976df63446d8825aeb550e6a18fd0c66c8cd31942c0586a472fda13`
- **`SegmentKey` & `LegacyAuthorSegment`:** `SegmentKey.procedure` is set from `ForecasterIdentity::id()`
  (`SegmentKey::for_forecaster`); no conversion from `Principal` or `LegacyAuthorSegment` exists
  (compile-fail verified). `check_pooling_members` refuses `FFOREST-REF-229` (exit 3), naming the
  v1 record digest, if and only if any member decodes as `LegacyAuthorSegment`.

### Forecast records, studies, registration rules, pairing and resolution (BD-277, BD-278, BD-279, BD-281)

- **`scores::rule`:** `LossSpan` (strictly positive `Ratio`, zero bare `f64` API parameters), `SlotWeights`, `Span`, `ScoringRule` (`Crps`, `Brier`, `Interval`, `Log`, `AuctionOutcome`), plus P-8 `Canonical` codecs for `AuctionStatus`, `StatusSet`, and `PriceNorm`.
- **`forecast::record` (`FMT-FCST-1/2`, BD-277):** `PUBLIC_TENANT`, `public_tenant()`, `public_real_world()`, `RegistrationRule`, `Question` / `question_id` (`derive_key("FMT-QUESTION-1")`), `ForecastRecord` (`encode_v2`/`decode_v2`/`decode_v2_with_codes`/`decode_v2_for_question`), `ForecastRecordV1` (`encode_v1`/`decode_v1`), `ForecastRecordSansWorld` (`encode_without_world`/`decode_without_world`), `forecast_id` (`derive_key("FMT-FCST-2")`), `forecast_id_v1` (`derive_key("FMT-FCST-1")`), and `require_predictive_law` / `require_predictive_law_for_record` (`FFOREST-REF-239`, rejecting bare `Projected`, zero-scale distributions, missing `Dirac` CAS basis, and invalid `AuctionOutcome` `status_p`).
- **`forecast::study` (`FMT-STUDY-1`, BD-277):** `UpdateDesign`, `TestRegime`, `MetricStatistic`, `LanePower`, `StudyPurpose`, `StudyRecord`, `study_id` (`derive_key("FMT-STUDY-1")`), `study_record_digest`, `encode_study`, `decode_study`, and `assign_update_units`.
- **`forecast::rules` (ADR-FCST-02, BD-278):** `counts` (INV-FCST-1, `recorded.hi < available.lo` and for `Strict` also `recorded.hi < valid.lo`) and `rule_wording` (`Foresight`, `Projection`, `Nowcast`; golden in `tests/golden/wording/registration_rules.txt`).
- **`forecast::pairing` (ADR-FCST-01, BD-279):** `is_baseline_author`, `parse_baseline_cli_token`, `pairable` (`FFOREST-REF-224`), `PairingObservation`, and `paired_difference` (`d = S(B, y) - S(F, y)` via L-02 `fforest_core::lift::det` and `scores`).
- **`forecast::resolution` (`FMT-RESOLVE-1`, ADR-FCST-03, BD-281):** `ResolutionKind`, `Resolution`, `encode_resolution`, `decode_resolution`, `resolution_id` (`derive_key("FMT-RESOLVE-1")`), `SnapshotView`, `order_release`, `scoring_choice`, `void_for_status`, and `unpinned_snapshot_refusal`.
  - Golden (`tests/golden/resolution/resolution_v1.{json,id}`): `8cc740e2c111f9f4741d0b2ba77cb2bb450c38f4be81c863d6bb29f853c22d26`.

### Convergence to authoritative formats

- **Existing pure kernels:** `scores` (`ScoreError`, `FiniteLaw`, `IntervalForecast`,
  `AuctionForecast`, `ForecastRaceUnit`) and `monitors` (`drift`, `forestry`, `eproc`), alongside
  authoritative M0 `forecast` (`FMT-FORECASTER-1`, `BD-065`) and `rng` (`BD-046`).
- **Target authoritative B3 formats & beads:** `FMT-FCST-1/2`, `FMT-SETTLE-2`, `FMT-NULL-1`, and
  `FMT-RANKAUDIT-1` (`BD-273..282`, `BD-650`; refusal block `221..248`).
- **Refusal adapter:** `ScoreError::to_refusal(&self) -> Refusal` maps every variant
  deterministically to an owned S0 `FFOREST-REF-nnn` code (including `REF_231` for
  `LossSpanExceeded`, `REF_239` for `InvalidLaw`, `REF_210` for `OutsideSupport`, `REF_221` for
  `RosterMismatch`, and `REF_105` for `NormalizerMismatch`, never exit 1).
- **Ratchet rule:** Zero `FFOREST-SUPPLIED-*` domains exist in `fforest-verify`, and `xtask
  check-formats` forbids introducing any.

### `GATE-LIVE-01` power report, claims audit, and planted-exploit corpus (BD-288, BD-287)

- **`forecast::live_report` (K4, BD-288):** pure per-lane `GATE-LIVE-01` report generator (`live_report`, `LiveReport`, `LiveLaneRow`, `LIVE01_KEYS` frozen in `tests/fixtures/live01/keys.json` with canonical golden `live_report_golden.json`), exact §10.5/§10.9 power primitives (`kish_n_eff`, `mde_at_n`, `rho_from_f_pivot`, `f_stat_from_balanced_quarters`, `approximate_power`, `admit` refusing `FFOREST-REF-226` with exact `what`/`fix_hint`), `audit_claims_beyond_power` (flagging beyond-power claims with `226`, separating estimand overreach, never flagging descriptive claims), and K4 study/calibration guards (`require_prospective_calibration` `228`, `require_single_test_regime` `230`, `admit_calibration_certificate` `232`), plus `check_homogeneous_segment_pool` (`229`).
- **`gates::live01` (`t-layer`, BD-288):** `verify_live01_seeded_row` (`GATE-LIVE-01`, `Reconciliation`, `KILL-FCST-1`), `build_live01_measure_doc` / `validate_live01_measure_doc` (`FFOREST-REF-240`), and `tests/gate_live_01.rs` (S1 dev-dependency only, `B3D-WP-08-94`).
- **`testpit::exploits` (`t-layer`, BD-287):** canonical P-8 `ExploitCase` schema, `load_verified_corpus` (`kind: "planted"` in `tests/fixtures/roots.json`, `capture: null` in `tests/fixtures/exploits/MANIFEST.json`, `FFOREST-REF-218` on flipped byte), `evaluate_case_verdict` (100% refusal, unchanged cell heads, `never_227`, `control_must_pass`), `check_code_range_coverage` (`{221..232 \ {227}, 239, 256, 258}`), and S1 dev-dependency integration target `tests/planted_exploit.rs`.

### Gate revalidation and addenda (BD-270, `t-layer`)

`gates` (layer T, `#[cfg(feature = "t-layer")]`, default off) implements the §36.1 standing
revalidator and projections over S0 `fforest-core::assurance` wire codecs with zero `fforest-ledger`
library dependency (B3D-WP-08-94) and zero direct `std::process::Command` calls (`INV-CX-1`; git
lookups delegate to `testpit::git`). Public entry points: `revalidate_record`,
`revalidate_imported`, `revalidate_kill_export`, `project_gate`, `project_kill`,
`project_closure`, `verify_addendum`, `export_addendum`, and `verify_registered_prior`.
Derive-key contexts enforced: `"FMT-GATE-1"`, `"FMT-GATEREC-1"`, `"FMT-GATEREC-1/kill-assessment"`,
`"FMT-GATEREC-1/support"`, `"FMT-GATEADD-1"`, and `"FMT-ADVCASE-1"`. Closure resolves aliases to
their owner row, honours `EvidenceOutcome::blocks_evidence_use()` (`InvalidMechanism` leaves
dependent runs open), closes required runs only on revalidated `Pass`, predeclared `NotApplicable`
with present evidence, or `Fail` with a `ConfirmedHarmful` armed kill and verified fallback, and
refuses forged/incomplete proofs (`240`) and synthetic `Reconciliation` records (`259`).

### Data-lane kill-switch predicates and drills (BD-112, `t-layer`)

`gates::kill_data` (layer T, `#[cfg(feature = "t-layer")]`, default off) implements pure exact
predicates and synthetic drill assessment builders for `KILL-DATA-01` and `KILL-DATA-02` (§33.10,
B3D-WP-03-14, -58, -79, B3D-WP-10-42):

- `KILL-DATA-01` (`OpenData1QueryLog`, `LaThresholds`, `TtptRedactedShare`, `evaluate_kd01`,
  `evaluate_kd01_on_releases`): exact integer bounds (`C < 20 || P < 200` → pooled Gulf South
  `TX,LA,MS,AL` with `EvidenceClass::Transferred`; W. LA below Data Lead thresholds when supplied,
  else `Untested`, → East TX only; TTPT suspended with verified `FMT-SNAP-1` notice snapshot or
  strict `2 * redacted > denominator` over `Redacted / (Emitted + Redacted + NotObservable)` `qty`
  cells of registered product × region rows in each of the last two expected consecutive issues →
  frozen Replay snapshot with current prices `Indeterminate` and structural `LdafRole::ValidationOnly`,
  no LDAF swap; archived releases accepted at `M0`; `Pending/268` counts as neither suspended nor
  Redacted). Requires provisional `OPEN-DATA-1` query log carrying `sqlite3` version and SHA-256.
  Fired cases emit `EvidenceOutcome::BlockedByData` `KillAssessment` hashed under
  `"FMT-GATEREC-1/kill-assessment"`. Its support retains the query hash, both states' counts,
  the supplied Louisiana thresholds or null, and the ordered price calendar with counts,
  archive flags, pending periods and notice identities. In a wedge run it also binds the
  checked measurements digest. A standalone drill leaves that link null. The disposition
  names only the selected FIA sources and states, their calibration class, and the frozen
  price snapshot when replay is required. Duplicate periods, missing query or tool hashes,
  empty fallback provenance and an unpinned selected replay are refused. Both payloads
  pass the counts-only check. No assessment is emitted on success.
- `KILL-DATA-02` (`calendar_month_age`, `OfficialHaltClaim`, `evaluate_kd02`): exact calendar-month
  difference `12 * (y2 - y1) + (m2 - m1)` on `CivilDate` ignoring day of month (`2024-01-31` →
  `2026-01-30` is `24`, `→ 2026-02-01` is `25`), strict `> 24` in `>= 3` registered FIA states or
  official halt substantiated by an `FMT-SNAP-1` notice snapshot. Operational trigger stays off
  (`operational_fired == false`) before `M2`; fallback freezes the vintage, sets
  `AvailabilityTimeOnly`, and caps post-freeze claims to `EvidenceClass::ModelledUncalibrated`.
  Fired cases emit `EvidenceOutcome::BlockedByData`. Owner W. LA thresholds (`OPEN-DATA-1`) and
  real `BD-099`/`BD-103` inputs remain pending; drill assessments stay marked synthetic.

### Public-data firewall compliance battery (`GATE-DATA-01`, BD-109, `t-layer`)

`gates::data01` (layer T, `#[cfg(feature = "t-layer")]`, default off) implements the pure
deterministic `GATE-DATA-01` evaluator and frozen control table (§33.10, B3D-WP-03-06, -17, -23,
-29, -51, -60, -62, -63, -76, -77, B3D-WP-03F-10, B3D-WP-00F-2, -00F-a) with zero `std::fs` I/O
(never opens `custody/` or reads `custody/dictionary.toml`):

- `ControlTable`, `ControlSpec`, `ExpectedOutcome`, `ObservedOutcome`, `canonical_control_table`:
  freezes and hashes all 15 registered negative-control refusal codes (`251` across all six
  `BanReason`s incl. SK SFVI `RestrictedProvincialLicence`, `252` de-fuzz + TPO below-cell + TPO
  differencing + TPO redacted backfill, `253` P-8 `NoticeBundle` SHA-256, `254`, `255`, `256`,
  `259`, `260`, `261`, `264` raw T3 + `FMT-ORALIC-1` + S0 `verbatim_scan`, `265`, `266`, `273`,
  `274` `from`/`until`/`until+1`, `410` against `BD-092`'s M0 row) plus paired positive and
  uncertain-hold controls, sorted by `(expected_code, fixture_sha256, id)`.
- `evaluate_gate_data_01`, `ScanReceipt`, `RealLaneInput`, `RealLaneCounters`: enforces exact code
  and exit matching, refusal-envelope protected-token leak scanning (`INV-DATA-2`), receipt-only
  `protected_text_hits` summing, `synthetic = true` whenever real-lane inputs are empty or
  synthetic (`INV-DATA-6`), deterministic `FMT-GATEREC-1` `measurements` and `outputs` digests,
  and `(KILL-DATA-03, KillAssessment)` `ConfirmedHarmful` disposition on real-lane linkage or
  excluded-terms triggers.
- `register_run_slot_in_memory`, `verify_seeded_gate_def`, `verify_ref_410_m0_row`,
  `run_over_cap_verbatim_control`, `check_tpo_control`, `check_dictionary_control`: verify the
  seeded `registries/gates.toml` `GATE-DATA-01` row (`claim = Security`, `arms = ["KILL-DATA-03"]`,
  refusing duplicates, `argv`, or non-`runs` mutations with `240` exit 8). No canonical M0 gate
  record is filed while owner `custody/dictionary.toml` and non-synthetic Week-1 mirrors remain
  pending.

### Week-1 mirror completeness and perturbation gate (GATE-DATA-02, BD-110, `t-layer`)

`gates::data02` (layer T, `#[cfg(feature = "t-layer")]`, default off) implements the pure
deterministic `GATE-DATA-02` evaluator, Week-1 manifest/consumer parsers, and scratch perturbation
drill (§33.10, B3D-WP-03-31, -33, -34, -51, -53, -54, -56, B3D-WP-00F-2, -00F-a) with zero
filesystem I/O (never opens `custody/` or performs outbound fetches):

- `parse_week1_manifest` (`FMT-MIRROR-WEEK1-1`, §30.6 TOML subset; `527` on out-of-subset syntax,
  `218` on schema/key/duplicate/hex errors), `week1_receipt_path`
  (`mirror/week1/receipts/<source_id>__<release>.json`), and `parse_source_consumers_csv`
  (`docs/delivery/data/source_consumers.csv`, `source_key,consumer,use`, hashing raw bytes directly
  into `inputs_digest`).
- `evaluate_gate_data_02`, `Week1Snapshot`, `RowEvidence`, `StoredObject`, `RoleVerifyReceipt`,
  `RowDisposition`, `CountingSummary`, `HeldDisposition`: assigns exactly one disposition per row
  (`Verified`, `Missing` `267/8`, `Tampered` `218/8`, `VintageMismatch` `258/6` against admitted
  `DataSourceRecord.vintage_tag`, `Pending` `268/5` for missing receipt, fetch failure, unset
  `FMT-MIRROR-ID-1` contact, or `B3D-WP-03-34` terms change), enforces
  `verified + missing + tampered + vintage_mismatch + pending == manifest_len`, emits held
  dispositions per affected consumer without serializing T3 payload or raw header bytes, and sets
  `Verdict::Pass` iff zero `267`/`218`/`258` rows, all non-Verified rows are held `Pending/268`,
  zero outbound fetches occurred, and all three perturbation controls pass (`run_scratch_perturbation_drill`).
- `verify_seeded_gate_def` plus re-exported `register_run_slot_in_memory` verify the seeded
  `GATE-DATA-02` row (`claim = Discipline`, `arms = []`, `runs = []`, refusing duplicates, `argv`,
  or non-`runs` mutations with `240` exit 8). No canonical M0 record is filed while owner Week-1
  manifest rows and captures remain pending.

### Oracle capture testpit (BD-271, `t-layer`)

`testpit` (layer T, `#[cfg(feature = "t-layer")]`, default off) verifies content-addressed
`FMT-ORACLE-1` captures against `franken-stack.lock` (`FF-ORA-*` rows) and `registries/sources.toml`,
enumerates roots exclusively from `crates/fforest-verify/tests/fixtures/roots.json` (`oracle` vs
`planted`), enforces the exact 7-key `MANIFEST.json` contract (`capture`, `harness`, `id`, `inputs`,
`outputs`, `seeds`, `supersedes`) and `seeds.json` (`seed_root`, `replicates`), and replays candidate
harnesses without ever executing an oracle tool. Check order: (1) Missing (`CaptureError::Missing`,
exit 8, no code; oracle roots only), (2) Canonical/digest (`218`, exit 8), (3) Tool/Published
`tool_sha256` shape (`CaptureError::Malformed`, exit 8, no code), (4) Self-oracle/repro check
(`CaptureError::SelfOracle`, exit 8, no code), (5) Pinned tool version + SHA-256 (`526`, exit 6),
(6) Inputs digest (`218`, exit 8), (7) Outputs digest (`218`, exit 8), (8) Regeneration reviewer and
retained superseded file (`CaptureError::UnreviewedRegeneration`, exit 8, no code); unlisted files in
fixture directories report `CaptureError::Unlisted` (exit 8, no code). Probe exit precedence:
`8 > 6 > 2 > 0`.

### Independent adversarial search and FMT-ADVCASE-1 (BD-735, `t-layer`)

`testpit::adversarial` (layer T, `#[cfg(feature = "t-layer")]`, default off) implements the §35.5
standing independent counterexample search, deterministic Philox generator/minimizer, frozen
5×9 assumption × failure-mode coverage matrix (`tests/fixtures/adv/matrix.json`), reviewer
independence verification against `.beads/issues.jsonl` (B3D-WP-08-19), and candidate replay for
the five §35.5 regressions (`KA-ADV-TIED`, `KA-PROMO-RARE`, `KA-ADV-MOISTURE`, `KA-ADV-INTERIOR`,
`KA-ADV-STALE`). `adversarial::search` imports strictly `std` and `fforest_core::{canonical,
lift::hash, lift::philox, sha256}` with its own exact-rational arithmetic (enforced by
`search_is_candidate_free`); candidate replay is isolated in `adversarial::replay` (BD-650
`DriftMonitor`, BD-032 `dry_from_wet`, BD-049 `apply_card_interval`, BD-270 `gates` witness &
`InvalidMechanism` enforcement) and the S1 dev-dependency integration target
`tests/adversarial_stale.rs` (BD-062/BD-651 `CellJournal` fencing `238`, exit 6; B3D-WP-08-94).
Gap reports list every `Untested` cell as a gap and every `Infeasible` cell with its rationale,
and report generated sample counts strictly as coverage only (never claiming universal assurance
from seed counts). `gates::verify_advcase_witness` checks `AdvVerdict` digests and refuses `240`
whenever a cited case carries `Counterexample` or `InvalidMechanism`.

### Data-lane gate evaluators (`gates::{data01,data02,data03,kill_data,wedge01,wp03_exit}`, `t-layer`)

#### Forest support for Sabine Pine

The Sabine Pine decision requires a checked `fia.fiadb.tx` SQLite snapshot.
Supply a Louisiana member too when selecting LA, reporting western LA support
or testing an LA threshold. Use one corresponding source per state in
`tx_sources` and `la_sources`. Both the bare key and the key followed by
`.<release>` are accepted. The member vintage and manifest release must match
the effective release. Both edition fields must match the reviewed volume
edition. Missing or incompatible pins refuse 258, conflicting digests or
duplicate pins refuse 218. An explicitly pending snapshot may be absent and
the result then remains pending. A pending flag cannot excuse a bad digest.

`FiaCountSummary::from_growth_reports` imports the exact stdout of
`fiadb_counts.py` or `fiadb_capture.py` with `--county-support`. Supply the
independent SHA-256 of that output including the final newline, the reviewed
selection SHA-256 and the checked member pin for each state. The ZIP digest
and the SQLite member digest are distinct. The caller keeps the independent
receipts and passes the same pins and query information to the evaluator.
The import alone establishes neither source approval nor a live gate.

All summaries, including direct pair counts, require sorted, unique county
identifiers and at least one pair per represented county. Both East Texas and
the Texas remainder must account for their own pairs. Inconsistent support
refuses 218 before threshold comparison. Measurements include both state
digests when present, supporting county lists, the query and SQLite identities
and any supplied LA thresholds, even when the fallback excludes a region.

#### Price support for Sabine Pine

The wedge evaluator requires one checked TTPT snapshot per observed issue or
publisher suspension notice. Snapshot storage order is immaterial. The scope lists
issue identifiers and content digests in the supplied calendar order, excluding
pending positions. A missing observation pin or inconsistent vintage refuses 258.
A suspension must match a checked publisher notice by release and digest, even
when the notice has its own release identifier. An unmatched notice, duplicate
pin, unused TTPT pin or scope mismatch refuses 218. Only the private synthetic
replay uses `fixture.ttpt`.

The measurement array `ttpt_evidence` retains the full expected calendar.
Pending entries carry only an issue identifier and status. Observations bind
the checked SHA-256, archive flag and counts of redacted, emitted and
unobservable quantity cells. Their sum uses 128 bits. A zero total supplies no
positive evidence. A suspension binds the checked digest, notice release and
snapshot ID. The measurement names the frozen TTPT snapshot only when that
fallback applies. A zero TTPT content digest or selected replay ID refuses
258. No cell prices, source documents or notice text enter the record.
The evaluator checks the supplied evidence. The mirror role remains
responsible for source selection and extracting counts from the pinned report.

#### Evaluator coverage

- `gates::data03` (`BD-111`, M1 `GATE-DATA-03`): wired directly to `fforest_landbase::manifest::{Producer, TRANSFERRED_ORACLE_LABEL, require_certifiable_producer}` (`BD-120` / `BD-130`, `B3D-WP-04-44`) with zero duplicate producer enum; evaluates the oracle-lane Landbase leg (`Producer::ExternalOracle`, `EvidenceClass::Transferred` per INV-LB-8, unresolved `553` refusal, month-3 timely deadline per `B3D-WP-03-50`), certification hold (`FFOREST-REF-259`, exit 8, naming `LandbaseId` and `"Transferred oracle-lane Landbase"`), the later promoted `FMT-CORPUS-1` MVC-0 manifest leg (`compiled_landbase_digests` binding per `B3D-WP-03-47`, `synthetic == false` else `259`, 0 T4 / 0 CHM-lidar, `rows_dropped == 0` conservation `261`, EVALID `257` & vintage pins, `mill_universe_2county` KAT root binding, `FMT-COVMASK-1` decode per `B3D-WP-03-19`), independent `GATE-GROW-ORACLE-01` reference, Fail trial-replay fallback disposition, M1 run-slot registration guard (`register_run_slot_in_memory`, `240/8`), and M1 unarmed `KILL-DATA-03` `KillAssessment` (`B3D-WP-10-07`).
- `gates::wedge01` (`BD-331`, M0 `GATE-WEDGE-01`): fourth M0 Data exit gate (`Reconciliation`, owner `§2`, arms `["KILL-DATA-01"]`, scope `"wedge"`, unseeded row registration via `register_run_slot_in_memory`, synthetic input refused `259/8`); implements the exact §14.1/§14.4 pair-count predicate (`B3D-WP-10-41`, deduplicating `(state, PLT_CN, PREV_PLT_CN)`, `STDORGCD=1`, `FORTYPCD=161`, `REMPER > 0`, `MEASYEAR` in `2015..=2025`, TX statewide + East TX / W. LA subtotals, counts-only hygiene refusing `252/7`), TTPT suppression share calculator (`B3D-WP-10-42`, `*` suppressed tokens preserved as `Redacted` with zero coercion refusing `254/3`, `Pending/268` counting as neither), delegates `KILL-DATA-01` branch evaluation to `gates::kill_data::evaluate_kd01` (`BlockedByData`, `PooledGulfSouth` / `EastTxOnly` / `FrozenReplay`, zero LDAF swap), emits canonical P-8 `WedgeScopeDoc` (`B3D-WP-10-43`), enforces `BD-099` provisional log recomputation (`B3D-WP-03-14`), and renders `docs/adr/BET-5.md`.
- `gates::wp03_exit` (`BD-119`, M0 WP-03 closure): binds `GATE-DATA-01/02` (`B3D-WP-03-56` pass rule) and `GATE-INT-FSQL-02` + `BD-905` fallback pass, enforces the 11-row §33.10 scope disposition table (`GATE-DATA-03` naming `"Month 3 Landbase"`, `KILL-DATA-02` predicate-only), derives the `source -> consumer` map (manifest membership union `resolvers.toml` `source_key` rows) covering frozen `source_consumers.csv` or explicit retired entries (`B3D-WP-03-54`), checks two-account protected custody (`B3D-WP-03-31`), `FF-SQL-00` `admitted` + `GATE-SUB-01` revalidation (`B3D-WP-03-26`), zero silent stand-ins, `KILL-DATA-01` predicates (`Pending/268` counts neither; LA `Untested` until owner thresholds exist, `B3D-WP-03-58`), `KILL-DATA-02` boundary dates `2024-01-31 -> 2026-01-30` / `2026-02-01` (`B3D-WP-03-79`), `KILL-DATA-03` source form (`B3D-WP-03-78`), over-cap promote `264` with unchanged `exchange/` (`B3D-WP-03-77`), custody-only VAL isolation (`B3D-WP-03-75`), `BD-116` info-set snapshot coverage (`B3D-WP-03-80`), and deterministic P-8 closure encoding.

### WP-08 structural pooling, calibration gates, foil arm, FIA gate, and `GATE-ORACLE-01` (`BD-280`, `BD-293`, `BD-294`, `BD-295`, `BD-296`, `BD-272`, `BD-881`)

- **`forecast::pool` (K4, `BD-280`):** `PoolingRuleDoc`, `ExecutionManifest`, `PoolMember` (compile-fail guard rejecting `LegacyAuthorSegment` and `Principal -> SegmentKey`), `Pool`, `pool`, `pool_under_rule`, `certificate_applies`, and checked-in goldens under `tests/golden/segments/`.
- **`forecast::foil` (K4, `BD-881`):** single-global-posterior foil arm (`FoilProcedureSpec`, `ConjugateNormalFoilInput`, `evaluate_conjugate_normal_foil`, `ArmSharingBinding`, `verify_foil_shares_with_stack`, `build_foil_forecast_record`, `load_cal_foil_kat` verified against `tests/fixtures/cal_foil/cal_foil_kat.json`).
- **`forecast::cal_eval` & `gates::{cal01, cal02, kill_cal1}` (K4 + T, `BD-293`, `BD-294`, `BD-295`):** exact L-02 binomial operating curves, Clopper–Pearson bounds, `cal01_tally` (`375 <= S <= 425` and `S' <= 349` at `R = 500`), `cal02_tally` (`<= 83/80/76` of `2,000` and strict sharpness `< 1/10`), alias checks (`GATE-GYM-RESTORE-01`, `GATE-GYM-NULL-01`), `kill_cal1_count` per-lane control-replay counting, and unarmed `KILL-CAL-1` decision-entry & `KillAssessment` export.
- **`gates::fcst02` (T, `BD-296`):** protected FIA due-roster registration audit (`FiaAuditInput`, `audit_fia_registration`, `validate_fia_slot_registration`), exact-rational Brier sensitivity bounds (`compute_addendum_bounds`), `Fcst02AddendumSpec` / `build_fcst02_addendum` / `verify_and_export_fcst02_addendum` (`240` fail-closed), and owner-sourced `<st>.fia.plot_grm` resolver-row builder.
- **`testpit::gates` (T, `BD-272`):** `GATE-ORACLE-01` `cargo metadata --locked` production & CI closure scanner for `FF-ORA` tools / `lab/` fixture generators / forbidden `t-layer` edges, planted workspace controls, 10 planted negative testpit fixtures (`tests/fixtures/gate_oracle_01/`), and `roots.json` coverage evaluator.

## Invariants and guards

Finite CRPS integrates the constant-CDF segments in O(n) after one O(n log n) admission sort.
Every term is nonnegative, avoiding cancellation between two large expectations. Tail mass is
subtracted in exact rational arithmetic before conversion to binary64. Exact scalar paths never
silently approximate or saturate. Rational capacity exhaustion and non-finite scalar results
are errors. No approximate probability tolerance, renormalization or score clipping is allowed.

Range-normalized CRPS checks both the complete predictive support and the outcome against the
frozen domain. Supplying only its width cannot perform this check and is not an accepted API.
Normalization divides by that domain's width; input breaches return `OutsideSupport`.
Bounds use convexity: a median (clamped to the outcome domain) attains minimum CRPS and a domain
endpoint attains its maximum. Interval-score bounds similarly evaluate its minimizing interval
and the domain endpoints. These are scalar IEEE-754 calculations, not outward certified enclosures.

PIT is exactly F(y-) + v·(F(y)-F(y-)); the caller supplies the independently keyed v. Central
coverage uses the lower inverse CDF at the exact tail probabilities, with inclusive endpoints.
An interval score is proper for its two quantiles only. An incorrect point mass is scored and
penalized; it is never converted to a missing or excluded forecast.

Auction scoring adds multicategory Brier to the declared weight times conditional normalized-price
CRPS only for `AwardPriced`. An award at upset remains an award. `AwardUnpriced` and `NoAward` carry
only the status score. A status outside the frozen set or a `NotObservable` result returns `Void`;
an unpublished result returns `Missing`. Neither is score zero. A published `AwardPriced` without a
price is an input error, as is an unrelated status carrying a price or a mismatched normalizer.
Missing auction bounds enumerate all frozen statuses and require a price domain whenever its
positive-weight price term can occur. Skill is undefined when the common-roster baseline mean is zero.

## Refusals

Typed `ScoreError` distinguishes invalid laws/observations, non-finite inputs, arithmetic
exhaustion, atom limits, invalid levels, nonpositive domain width, out-of-support inputs,
normalizer mismatch and missing bounded-domain support. The future registrar/driver maps these
to its context-specific refusal envelope; this library neither creates a synthetic success nor
silently maps a missing outcome to zero.

## No claims

A computed proper score supplies no calibration, eligibility, evidence class, forecast registration,
authority, or probability that a policy is superior. The scalar law and observation coordinates
must already use the same admitted unit/basis; these projected numbers are not unadmitted
physical-quantity arithmetic APIs. A declared Dirac here does not supply the frozen premise or
degenerate-law record required by the eventual registrar. No normality, interpolation between
unlisted quantiles, continuous density, or independence between outcomes is inferred.

## Stack, lifts and analogues

Uses the existing `fforest_core::units::Ratio`; no third-party dependency. CRPS integrates the
definition directly. Independent test oracles use the quadratic expectation identity.

- L-04 `monitors::eproc` (BD-443): fs-eproc `lib.rs` → `monitors/eproc.rs`, `bernoulli.rs` →
  `monitors/eproc/bernoulli.rs` and `hardening.rs` → `monitors/eproc/hardening.rs` at the FF-SIM-00 pin, each
  the origin blob after its `registries/lifts.toml` patches, replayed by `xtask check-lifts` and never edited
  in place (INV-SCOPE-3): betting e-processes, `PairwiseRace`/`LossSpan`, the Gaussian and Bernoulli mixture
  confidence sequences, e-value arithmetic and e-BH, and the conformal hardening monitors, under their origin
  names (no rename transform, B3D-WP-08-06). Besides the four-line header, the patches change only path
  prefixes: the three `fs_math::det` references (lib.rs:32, bernoulli.rs:17, hardening.rs:221) become L-02's
  `fforest_core::lift::det`, and hardening.rs:23 `use crate::{…}` becomes `use super::{…}`. lib.rs:506–842,
  the inline `#[cfg(test)]` module that imports the dev-dependencies `fs_rand` and `fs_obs`, is excluded
  (`excluded_ranges = ["506–842"]`); bernoulli.rs's own tests are kept and run. lib.rs:27–28
  `#[cfg(feature = "conformal-hardening")] pub mod hardening;` is kept byte for byte, and this crate declares
  `conformal-hardening = []` in `default`, so the hardening monitors always build (B3D-WP-08-07).
  `monitors::eproc::VERSION` is fforest-verify's own version: lib.rs:35 `env!("CARGO_PKG_VERSION")` is kept
  byte-identical and now reads this crate's package version (B3D-WP-14-02). `monitors/mod.rs` is forestry's
  (`#[rustfmt::skip] pub mod eproc;`, no header). The lifted `eproc::PairwiseRace` and
  `eproc::hardening::DriftMonitor` stay as lifted bytes; the forestry monitors of the same names are built
  beside them, not on top of them.

The golden `monitors::eproc_golden::l04_paths_match_origin` (forestry's own) runs exactly 10³ registered
paths (250 betting e-processes, then 150 each of pairwise races, Gaussian and Bernoulli mixture CSs, drift
monitors and coverage claims; 1 to 300 observations each) and compares each path's BLAKE3 trace of per-step
outputs, plus the e-value arithmetic over the paths' ends, bitwise with `tests/golden/lift/L-04/origin.json`,
which `crates/xtask/golden_gen/` generated at the pin from `inputs.json` (SeedRoot domain
"GATE-LIFT-01/L-04/v1"). Because every e-value goes through L-02, it checks both lifts together; a
mismatch first needs L-02's golden checked. With FF-SIM-00 retrievable via its P-10 RemoteRef pin
(`franken-stack.lock`, `7166b38`), `xtask check-lifts` verifies L-04 against the pinned origin blobs;
GATE-LIFT-01 closure is tracked by BD-446.

## Verbs and gates

`cargo test -p fforest-verify` exercises independent CRPS known answers and the quadratic oracle,
truth-minimizing probability grids, extreme probabilities, range breaches, exact PIT ties,
central coverage, interval penalties, missing-slot extrema and the distinct auction outcomes.
`cargo run -p fforest-verify --example scores_probe` demonstrates driver-projected scoring.
Registered forecast verbs, FMT-FCST-2 admission and gate evidence remain pending. Canonical `GATE-DATA-01..03`, `GATE-WEDGE-01` records, `docs/adr/BET-5.md`, M1 unarmed `KILL-DATA-03` export, and `docs/delivery/wp03_m0_closure.json` remain pending live captures (`BD-114`, `BD-179`), owner inputs (`OPEN-DATA-1` LA thresholds, `custody/dictionary.toml`), `BD-149`, and `BD-189`.

### `KILL-GROW-COST` M1 evaluation and unarmed kill export (`BD-886`)

Layer-T `gates::kill_grow_cost` evaluates `W_request` in exact `i128` rationals with `[U]`
bucking-rate accounting, `BD-157` stem-set & host matching, `B3D-WP-06b-107` outcome classification,
and §36.1 decision-entry + unarmed `KillAssessment` export. Exercised via
`fforest-verify --features t-layer --lib gates::kill_grow_cost::tests`, `kill_grow_cost_probe`, and
`e2e/kill_grow_cost_m1.sh`.

## Split or retirement

No split planned through M4 (§31.4).
