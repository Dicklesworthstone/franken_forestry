# Round-4 cross-part items routed from `lead`

Source: `planning/reviews/R4_cod_lead.md`, `planning/reviews/MO/R4_INTEGRATE_lead.md`, `planning/reviews/VALIDATION_PROBE_R3.md` §9, and `planning/reviews/TYPES_R4.md`. Lead integrators do not edit other parts' files or `PART-REGISTERS`; each item below specifies the owning part, exact proposed change, and rationale.

---

## P4 (`planning/plan_parts/P4.md`: §27.19, §27.20, §28.15, §28.16, §29.12, `PART-REGISTERS`)

1. **§27.20 — `PairedT` test law, futility-first precedence, and `GATE-VALUE-01` sample size (Lead ruling #3; Change 1).**
   - *Why:* §27.20 admits `PairedT` with estimated variance (`df = n - 1`), whereas the budget table uses normal quantiles. At `J = 8`, `α_1 = 0.025`, paired SD `81.76 $/ac`, and `$2.1/ac/yr`, `n = 99` gives exact `PairedT` joint lower bound `0.7855` (`0.7854` with futility-first overlap), below `0.80`; `n = 100` gives `0.7952` (`0.7951`); `n = 101` reaches `≥ 0.804` (`0.80435`, design SE `0.529 $/ac/yr`; `planning/repro/r4_lead_checks.py`).
   - *Proposed text (add to §27.20 power register):* State explicitly that the normal-quantile table is budget-planning only and that confirmation dry-run sizing uses the noncentral-t `PairedT` planning law at `df = n − 1`, choosing the smallest `n` (floor 80) meeting `≥ 1 − 0.20/J` per contrast for both lower bound > 0 (at `α_i`) and non-futility upper bound `≥ Δ_alt` (at `α_i/J`) when futility has precedence; note that `fs1-value-robust` (`GATE-VALUE-01`, §2) uses zero null on all eight contrasts, requires `n = 101` at the toy SD (`81.76 $/ac`), re-estimates SD in discovery before freezing `n`, and allows at most one pre-registered `i = 2` fresh-world extension.

2. **§27.19 — Pre-close receipt detail flag for `FFOREST-REF-610` (Lead ruling #2; Change 3, Journey B).**
   - *Why:* Journey B tests `FFOREST-REF-610` (aggregate/condition detail before campaign close), but §27.19 currently defines only `fforest gym receipt show <REC-…>` with no flag to request pre-close condition detail. Lead kept Journey B free of invented flags until P4 pins the flag.
   - *Proposed text (§27.19):* Add `[--details]` (or specify `--view full` interaction) to `fforest gym receipt show <REC-…> [--details]`, stating that before campaign close omitting `--details` returns only the public disposition and permitted metadata, requesting `--details` before close refuses `FFOREST-REF-610` (exit 6, `fix_cmd` `fforest gym campaign status <C>`), and after `qual:admin` closes `<C>` `--details` returns per-condition effects and intervals. Also confirm `613` and `627` fixes preserve budget and α on stale quotes and exact retries.

3. **§28.15 — `fforest-authd authority ratify` argument and approval-input contract (Lead ruling #2; Change 3, Journey C).**
   - *Why:* §28.15 names `fforest-authd authority mint|ratify|revoke|kill` without flags or approval-input contract; lead withheld `--plan <draft>` from Journey C pending P4 ownership.
   - *Proposed text (§28.15):* Specify the exact signature and verification flow, e.g. `fforest-authd authority ratify --plan <draft>` (with approval-input / signing contract under the isolated human-principal fixture) so `fforest plan status <draft>` verifies digest and version without granting the agent access to the authority UID. Clarify that OS-level UID denial is distinct from a `330` envelope unless a registered adapter emits it.

4. **§29.12 & §27.15 & §28.16 — Journey templates, tier-interaction denominator, and `GATE-REVIEW-01` scope (Changes 3, 6, 7; R3_RECONCILE §D #13–#14).**
   - *Why:* `GATE-AGENT-01` and Journeys A–D need frozen per-milestone templates, pinned fixture IDs, separate M2 Shadow recommendation vs Sim fault fixtures, and exact `§27.15` equal-weight / zero-denominator tier-interaction rules; §40.7 now aligns with `INV-AUTH-16` (Real post-M4).
   - *Proposed text:* Freeze §29.12 journey templates (roles, fixture IDs, expected NDJSON, M1 tasks free of M2-only verbs); in §27.15 state equal-weight orthogonal arm convention and undefined disposition when denominator = 0; in §28.16 clarify `GATE-REVIEW-01` is a Sim readiness gate and Real execution stays post-M4 under `INV-AUTH-16`.

5. **`P4.md` `PART-REGISTERS` — `KILL-GYM-7` and `KILL-AUTH-DEVIATE` wording (Change 5).**
   - *Why:* Align generated §37 rows with the exact triggering semantics.
   - *Proposed register lines:*
     - `KILL-GYM-7 | PX recurs after registered fix or POSCTL-01 fails → Workbench | 27.20`
     - `KILL-AUTH-DEVIATE | Median > 10 re-ratifications/month in shocked Sim → R2 per-effect tokens | 28.16`

6. **§27.4 & §28.6 — Literal registry path citations for bidirectional `GATE-REG-01` (Changes 8, 14).**
   - *Why:* Appendix H.1 lists `registries/tasks.toml` (§27.4) and `registries/signature_acts.toml` (§28.6), but neither exact path string currently appears outside H.1.
   - *Proposed text:* Cite literal `registries/tasks.toml` in §27.4 and literal `registries/signature_acts.toml` in §28.6.

---

## P5A (`planning/plan_parts/P5A.md`: §30.6, §30.9, §34.3, `PART-REGISTERS`)

1. **§30.9 & `PART-REGISTERS` — Allocate `FFOREST-REF-528 RegistryCitationMissing` (Change 8, Change 14; VALIDATION_PROBE_R3 §9).**
   - *Why:* P5A owns refusal sub-block `515–549`; `528` is unused. Lead §0.5 defines the implementable `GATE-REG-01` verifier (`xtask check-registries`) and currently points to P5A §30.9 without citing `FFOREST-REF-528` so `check_xrefs.py` stays clean until P5A registers it.
   - *Proposed text (§30.9 table and `PART-REGISTERS`):*
     - Table row: `| FFOREST-REF-528 | RegistryCitationMissing | an H.1 registry row, generated catalogue counterpart, or literal owner-section citation is missing (GATE-REG-01, §0.5) | 8 | add the missing row, regenerate, or cite the path in its owning section (names path and file/section) |`
     - Register line: `FFOREST-REF-528 | RegistryCitationMissing (exit 8) | §30.9`
     - *(Once P5A registers `FFOREST-REF-528`, App. I auto-generates it and lead §0.5 replaces the prose pointer with `FFOREST-REF-528`.)*

2. **§34.3 & `PART-REGISTERS` — `KILL-FA-BRIDGE` no-admitted-pin condition and `e2e/` root (Changes 4, 5, 19).**
   - *Why:* Two failed pins do not cover zero admitted pins reaching M4; also §34.3 currently cites `scripts/e2e/fa_pin.sh` whereas §35.4 standardizes on root `e2e/`.
   - *Proposed text:* Update §34.3 `GATE-FA-01` script path to `e2e/fa_pin.sh`; state explicit M4 no-admitted-pin disposition proving safe outbox/Workpaper fallback and scoping provider-dependent claims; update register line to:
     - `KILL-FA-BRIDGE | §34.3 two failed pins, or no admitted pin by M4 → signed outbox and Workpaper | §34.3`

3. **§30.6 — Confirm P-8 canonical JSON coverage for `FMT-GATEREC-1` and S0 types (Change 9).**
   - *Why:* §36.1 binds `FMT-GATEREC-1` to §30.6 P-8 canonical JSON and S0 `OracleId`/`Milestone`/`GateRecordId`. Confirm P-8 covers `FMT-GATEREC-1` and distinct host/pin scopes on drift rechecks.

---

## P3C (`planning/plan_parts/P3C.md`: §22.9, §24.7, `PART-REGISTERS`)

1. **§22.9 & `PART-REGISTERS` — Confirm `KILL-CARB-RENDER` scope across `GATE-CARB-01` and `GATE-CARB-02` (Changes 4, 5).**
   - *Why:* P3C's concurrent R4 integration registered `KILL-CARB-RENDER` for `GATE-CARB-01` (and added `"KILL-CARB-RENDER": ("GATE-CARB-01", "M3")` to `assemble_plan.py` `ARMS`); lead §40.5 now cites `KILL-CARB-RENDER`. Review Change 5 also proposed arming `KILL-CARB-RENDER` on unpowered `GATE-CARB-02` branches and tightening `KILL-CARB-CFBRANCH`'s register text (`§22.9 TOST-equivalent in ≥ 27/30 cases → on-demand branches`).
   - *Proposed check:* Confirm whether `GATE-CARB-02` unpowered branches should also arm `KILL-CARB-RENDER` (if so, add `GATE-CARB-02` to `ARMS["KILL-CARB-RENDER"]` and update the `KILL-CARB-RENDER` register line).

2. **§24.7 — Separate synthetic core field checks from tenant formats (Change 4).**
   - *Why:* M3 exit gates `GATE-FIELD-01..03` must be closable on frozen synthetic fixtures while tenant harvester/telematics coverage waits on `OPEN-FIELD-2`. Confirm §24.7 separates those two scopes.

---

## P2 (`planning/plan_parts/P2.md`: §7.4, §10.6, §10.9, §12.4, `PART-REGISTERS`)

1. **§10.6 & `PART-REGISTERS` — Register `FMT-SETTLE-1` (Change 14; VALIDATION_PROBE_R3 §9).**
   - *Why:* `SettlementReceipt` has no FMT registration in Appendix H.2.
   - *Proposed register line:* `FMT-SETTLE-1 | SettlementReceipt: frozen update roster, snapshots and resolution slot states | §10.6`

2. **§10.9 — `GATE-FCST-01`, `GATE-FCST-02`, `GATE-FCST-03`, and `OPEN-FCST-1` (Changes 4, 7, 12).**
   - *Why:* Calendar-controlled M0/M1/M3 exits require strict separation from late external publication; App. D.5 and §10.9 must agree on update units and `n_req`.
   - *Proposed edits:*
     - Split `GATE-FCST-01` forecast-availability audit from resolver SLA on due snapshots.
     - For `GATE-FCST-02`, define the strict due FIA roster (eligible `INVYR`/cycle in next `EVALID`; state rule consistent with C052) and file publication-time sensitivity as a dated addendum.
     - Pin quarter-level default update unit; require conditional-null evidence (not just small fitted ICC) for finer blocks; reconcile the two-sale `s/SD = 5` power points (`540` clip vs `546` Gaussian refusal) and single-sale vs block-mean `231` span check; give M3/M4 one shared study identity so M4 re-check spends no extra α.
     - Keep `OPEN-FCST-1` as an `Alias of OPEN-AUTH-10` tombstone (now filtered out of §39.3 by `assemble_plan.py`).

3. **§12.4 — Align S0 types `OracleId`, `Milestone`, and `GateRecordId` (Change 9).**
   - *Why:* §35.2 now defines `pub enum OracleId { Tool { row: String }, Published { source: SourceId } }` and §36.1 defines `pub enum Milestone { M0, M1, M2, M3, M4 }` and `pub type GateRecordId = Digest32;` (P-8 canonical JSON, §30.6). Align §12.4's S0 ID list to cite §35.2 / §36.1 rather than leaving `OracleId` untyped.

4. **§7.4 & §12.4 — Literal registry path citations for bidirectional `GATE-REG-01` (Changes 8, 14).**
   - *Why:* Appendix H.1 lists `registries/refclass.toml` (§7.4) and `registries/ids.toml` (§12.4), but neither exact path string currently appears outside H.1.
   - *Proposed text:* Cite literal `registries/refclass.toml` in §7.4 and literal `registries/ids.toml` in §12.4.

---

## P3A (`planning/plan_parts/P3A.md`: §13.8, §14.8, §15.4, `PART-REGISTERS`)

1. **§13.8 & `PART-REGISTERS` — `KILL-GEO-1` covers all four month-9 geometry gates (Changes 4, 5).**
   - *Why:* `GATE-GEO-03` and `GATE-LB-04` previously had no armed kill; `assemble_plan.py` `ARMS["KILL-GEO-1"]` now arms all four (`GATE-GEO-01`, `GATE-GEO-02`, `GATE-GEO-03`, `GATE-LB-04`) at `M2 (month 9)`.
   - *Proposed text (§13.8 and `PART-REGISTERS`):* Update §13.8 `KILL-GEO-1` to fire if any of `GATE-GEO-01…03` or `GATE-LB-04` is unpassed at month 9, and update register lines:
     - `GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against oracle Landbase by month 9 | 13.8`
     - `GATE-LB-04 | Terrain, bearings and opening fixtures by month 9 | 13.8`
     - `KILL-GEO-1 | Any of GEO-01…03/LB-04 unpassed at month 9 → oracle lane only, no area certification | 13.8`

2. **§14.8 & `PART-REGISTERS` — `KILL-GROW-LIFT` and `KILL-GROW-COST` M0 dispositions (Changes 4, 5).**
   - *Why:* `assemble_plan.py` `ARMS["KILL-GROW-COST"]` now checks at `M0 M1 M2` so M0 kernel overrun is recorded early while compression applies at M1/M2; `KILL-GROW-LIFT` also needs a clean disposition when no admitted lift exists at M0.
   - *Proposed register lines:*
     - `KILL-GROW-LIFT | Two pinned parity failures or no admitted lift at M0 → M-FIA primary, gated surrogate only | 14.8`
     - `KILL-GROW-COST | Record M0 kernel overrun; apply §14.8 compression triggers at M1/M2 | 14.8`

3. **§15.4 — Define S0 `RuleId` and cite `registries/elicitation_protocols.toml` (Change 14; `TYPES_R4.md`).**
   - *Why:* `TYPES_R4.md` flagged `RuleId` as undefined (previously backticked in App. H.1 and used by §14 response types and §15.4 `ElicitationRecord`); also `registries/elicitation_protocols.toml` does not currently appear verbatim outside H.1.
   - *Proposed text (§15.4):* Add `pub struct RuleId(pub String); // S0 validated key in registries/elicitation_protocols.toml` and cite literal `registries/elicitation_protocols.toml` in §15.4.

---

## P3B (`planning/plan_parts/P3B.md`: §19.11, §19.13, §20.1/§20.3, §26.12, `PART-REGISTERS`)

1. **§19.11 — Named CLI/consumer negative invocation for `FFOREST-REF-181` (Change 3, Journey D).**
   - *Why:* Journey D states that calibration on LDAF refuses `FFOREST-REF-181`, and needs an explicit named invocation or consumer test entry point in §19.11 for verbatim execution.

2. **§19.13 — `GATE-MKT-03` no-informative-evidence disposition and `GATE-MKT-01` M4 publication rule (Change 4; R4_RULES §3 #11).**
   - *Why:* `GATE-MKT-03` can be `NotRun`/`Pending` for want of an informative event without failing shipping; M4 `GATE-MKT-01` must report cadence/eligibility even if publication missed and score only eligible TTPT. Also align `GATE-MKT-03` mismatch count with R4_RULES §3 #11 (`8` mismatches cross `100` at `λ = 1.8`, `K = 5`).

3. **§20.1 / §20.3 — Full FS-1 DCF fixture home (Change 7; R4_RULES §3 #12).**
   - *Why:* Appendix D.1 now cites §20 as owner of the FS-1 DCF fixture. Keep full cash streams and carry timing (including the `$1.67` seam) in §20 with a repro script rather than copying rounded totals into D.1.

4. **`P3B.md` `PART-REGISTERS` — `GATE-DEC-01` statement (Change 5).**
   - *Proposed register line:* `GATE-DEC-01 | ≤4/36 failing configs and 0 false feasible; admitted price modes only | 26.12`

---

## P5B (`planning/plan_parts/P5B.md`: §33.7, §33.10, §33.11, `PART-REGISTERS`)

1. **§33.11 & `PART-REGISTERS` — Retire `OPEN-DATA-3` into `OPEN-MKT-2` (Change 12; R4_RULES §4).**
   - *Why:* R4_RULES §4 assigns the trade-remedy market question to P3B's `OPEN-MKT-2`. Changing `OPEN-DATA-3`'s register text to begin with `Alias of OPEN-MKT-2` will cause `assemble_plan.py` to exclude it from §39.3's live OPEN index automatically.
   - *Proposed register line:* `OPEN-DATA-3 | Alias of OPEN-MKT-2 (§19.14). Default Oct 2026 AR7 24.75% all-others + 10% §232 scenario (M1) | §33.11`

2. **§33.10 & `PART-REGISTERS` — Calendar-safe TTPT cutoff and `KILL-DATA-01..03` register alignment (Changes 5, 20).**
   - *Why:* M0 `GATE-WEDGE-01` must audit the last two expected TTPT issues (accepting prior archived releases) and pinned `EVALID` §14 eligible pairs; `assemble_plan.py` `ARMS` now reflects `§33.10`'s ongoing trigger clocks (`M0 M1; on release`, `M2 M3 M4`, `M0 M1 M2 M3 M4; continuous`).
   - *Proposed register lines:*
     - `KILL-DATA-01 | §33.10 wedge eligibility loss → its registered geographic or price fallback | 33.10`
     - `KILL-DATA-02 | §33.10 halt/staleness → freeze vintage, cap claims | 33.10`
     - `KILL-DATA-03 | §33.10 revoke/quarantine and rebuild eligible closure | 33.10`

3. **§33.7 — Journey D manifest/staging handoff and literal `registries/mirror_identity.toml` cite (Changes 3, 8, 14).**
   - *Why:* Pin exact response chain from `data mirror` → `data quarantine` → `data corpus build` → `data verify` → `data license-check --export-path` → mirror `data exchange promote`, and cite literal `registries/mirror_identity.toml` in §33.7 so bidirectional `GATE-REG-01` resolves it outside H.1.
