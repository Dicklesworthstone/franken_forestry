# Round-2 Integration Report — `P5B.md` (§33, Appendices E and F)

- **Integrator:** `agy_1` (Gemini)
- **File edited:** `planning/plan_parts/P5B.md` (zero sibling or lead files touched; zero files deleted)
- **Inputs integrated:** `R2_cc2_PartV.md` (`C1, C2, C6, C7, C10, C11, C12, C13, C18`), `R2_agy_agent_ergonomics.md` (`ERGO-02, ERGO-06`, plus `ERGO-08/11` notes per `R2_rulings.md`), `DEDUP_AUDIT_R1.md` (all 15 P5B clusters: `D-01, D-02, D-03, D-04, D-06, D-07, D-08, D-13, D-20, D-21, D-28, D-29, D-30, D-34, D-40`), and `VALIDATION_PROBE_R1.md` (Findings #2 `BD-105`, #12 `BD-429`, and `ADR-DATA-02` justification).

---

## 1. Net Byte Change (`R2_RULES §4`)

| Metric | Pre-R2 (`P5B.md`) | Post-R2 (`P5B.md`) | Net Delta |
|---|---:|---:|---:|
| UTF-8 bytes | `120,663` B | **`106,203` B** | **`−14,460` B (`−11.98%`)** |
| Lines | `866` | **`846`** | **`−20` lines** |

Substantive additions (`AnalogMillUniverse` 6-step builder + known answer, full *Why* + *Rejected* clauses on all 10 `ADR-DATA-01..10`, `MirrorReceipt`/`NoticeEntry`/`LicenceTierKey`/`Cadence`, row-conservation identity, in-memory residual PII scan, `--perturb-check`, EDGAR `mirror_identity.toml`, `HOUST` + FR AD/CVD/§232 resolver rules, `FFOREST-REF-271`, `OPEN-DATA-10`, `FMT-MILLEVT-1`, `FMT-MILLU-1`) were more than paid for by the 15 `DEDUP_AUDIT_R1` P5B clusters, `ERGO-02`/`ERGO-06` compaction, and `C13`'s history removal + backtick strip (`553` additional pairs stripped in E.2–E.7 on top of non-code un-backticking across rewritten §33/F).

---

## 2. Independent Re-Derivations

1. **`C10` MDE formula & LDAF 6-vs-7 quarter reconciliation** (`scratch/verify_c1_c10.py`):
   - One-sided `α = 0.05`, power `0.80`: `z_0.95 + z_0.80 = 1.64485 + 0.84162 = 2.48647` (two-sided would be `2.80159`).
   - Exact checks: `n = 290 → 0.1460`, `n = 55 → 0.3353`, `n = 23 → 0.5185` — confirms `cc_2`'s convention.
   - **LDAF discrepancy resolved:** Under `m = 5` areas, `6` quarters gives `n_eff ∈ [30/4.2, 30] = [7.143, 30.0]` → **`MDE ∈ [0.454, 0.930]`** (`0.45–0.93`, matching `P2 §10.5:636`!), whereas `7` quarters gives `n_eff ∈ [8.333, 35.0]` → **`MDE ∈ [0.420, 0.861]`**. The combined `6–7` quarter span `[7.143, 35.0]` therefore has exact MDE **`0.42–0.93`** (`0.94` only if `7.143` is pre-rounded to `7`: `2.48647/√7 = 0.9398`). Stated explicitly in `§33.9`.
2. **`C1` `AnalogMillUniverse` perturbation & known-answer check** (`scratch/verify_c1_c10.py`):
   - Under `cc_2`'s proposed continuous `u ~ Uniform[0.85, 1.15]` (width `0.30`), `P(u ∈ [0.98, 1.02]) = 0.04/0.30 = 13.33%` per facility, so across `5` mills **`P(at least one mill fails OPEN-DATA-10's ±2% re-identification floor) = 1 − (1 − 0.04/0.30)^5 = 51.11%`!**
   - Changing the default band to the symmetric split interval **`[0.85, 0.98] ∪ [1.02, 1.15]`** preserves exact unbiasedness (`E[u] = 1.000000`) while driving re-identification band violations to **`0.00%`** (even for a sole pulpmill in a county/unit, because perturbation runs in step 5 after step 4 conservation).
   - Known-answer fixture verified: 2-county TPO (`1.00 M t/yr` sawlog, `0.60 M t/yr` pulpwood), 3 open facilities (2 sawmills, 1 pulpmill) + 1 WARN closure `≤ as_of` on a 4th sawmill → drops closed mill, allocates `0.50 / 0.50 M t/yr` sawlog + `0.60 M t/yr` pulpwood with `0.00%` conservation residual (`≤ 0.1%`), and step 5 yields `Analog-Mill-1..3` each `≥ 2%` from unperturbed capacity.
3. **`C18` `asupersync` crate count:** Verified directly against `P5A.md:19` (`31 non-optional + 7 non-wasm + 1 unix = 39 direct on unix; ≈ 150 transitive on unix, 175 all targets`, `C091`). Old `F.1` `≈ 40 transitive` was indeed wrong and is fixed.
4. **`C7` `LicenceTier` cross-part check:** Grepped all parts — `P2.md:1066–1067` (`DocRef`) and `P3B.md:701` BOTH already spelled the type `LicenceTier`. Renaming `LicenseTier` → `LicenceTier` (and `LicenseTierKey` → `LicenceTierKey`, `DataSourceRecord.licence`) fixes a live cross-part compile mismatch with P2 and P3B while preserving JSON envelope key `"license_ceiling"` (used in P2/P4 `FMT-ENV-1`).

---

## 3. Disposition of Review Changes

### Agree wholeheartedly (applied as proposed)
- **`C2` (ADRs carry *Why* + *Rejected*; `§33.2` collapses to 1 line) + `D-01` + `D-21` + `VALIDATION_PROBE` (`ADR-DATA-02`):** Every `ADR-DATA-01..10` now contains its decision, a *Why* paragraph grounded in verified plan facts, and inline *Rejected* alternatives with reasons; `§33.2` collapses to one line citing `§33.3`, App. A.2, and App. B. Also cited `FFOREST-REF-553` in `ADR-DATA-07/08` and `GATE-DATA-03`, resolving P5B's baseline uncited-refusal finding.
- **`C6` (staging → mirror promotion into `exchange/`):** `fforest corpus build` stages `ValidationCorpusManifest`, `AnalogMillUniverse`, and Landbase builds under `staging/<format-id>/<blake3>/`; main reads `exchange/` only after `fforest-mirror` runs `fforest exchange promote` (`§30.5`, already landed in `P5A.md:314`). Updated `INV-DATA-9` and agent May/May-not accordingly.
- **`C7` (missing cross-section types & `LicenceTier` spelling):** Added `MirrorReceipt`, `NoticeEntry`, `LicenceTierKey`, and `Cadence` in `§33.4`; renamed `LicenseTier` → `LicenceTier` across all of P5B (unifying with `P2.md` and `P3B.md`).
- **`C11` (quarantine conservation identity, residual PII scan, `--perturb-check`, owner-set EDGAR User-Agent):** All four close concrete implementation ambiguities cleanly. Added `rows_read == rows_emitted + rows_redacted + rows_not_observable + rows_dropped` to `QuarantineReport` / `INV-DATA-8` / `261`, exact in-memory case-folded `≥ 3`-char residual scan to `INV-DATA-2`, concrete 1-byte flip (`P2 218`) + hidden-member (`267`) `--perturb-check` to `§33.7`, and owner-set `registries/mirror_identity.toml` (`[U]` SEC policy text to E.7) to `data mirror` & App. F.2.
- **`C12` + `D-03` (retire `ConfidentialityAxis` → P4 §28.11 `Label`; collapse App. F.3):** Eliminates a redundant type (`DataSourceRecord.confidentiality: Label`), moves `RealEntityAnalog` onto `AnalogMillUniverse`/world specs where it belongs, replaces `PrivateWalled` in `MVC-2` with `Label` walls/tenants (`§28.11`), and collapses F.3 to a single authoritative cross-reference paragraph preserving every statutory penalty (`$10,000`/1 yr, `7 U.S.C. § 2276`) and `PossessionMode::ReferenceOnly`.
- **`DEDUP_AUDIT_R1` P5B clusters (`D-04, D-06, D-07, D-08, D-13, D-20, D-28, D-29, D-30, D-34, D-40`):** Every P5B duplication cluster reduced to its owning home with zero lost requirements, IDs, or URLs. Kept `App. E.7` verbatim (with a 2-line `[U]` pending-URL note) per `R2_RULES §1` and `cc_2`'s "Considered and not proposed".
- **`ERGO-08 / ERGO-11` notes in `§33.7`:** Noted `data` cluster (`corpus`/`resolver` aliases per `P4 §29.4`), marked `fforest corpus build` as `async_job` (`[--wait 30s|--async]`), and added `[--dry-run]` to `fforest data quarantine`.

### Agree somewhat / modified (with reasons)
- **`C1` (`AnalogMillUniverse`):** Applied all 6 steps, `FFOREST-REF-271`, `OPEN-DATA-10`, `FMT-MILLEVT-1`, `FMT-MILLU-1`, and known answer, with **two improvements**: (1) changed `OPEN-DATA-10`'s default perturbation band from continuous `[0.85, 1.15]` to split `[0.85, 0.98] ∪ [1.02, 1.15]` so 0% of draws trip the `±2%` re-identification floor (see §2 re-derivation); (2) addressed `cc_2`'s BC-list route by adding an `MVC-1` PNW/BC step-1 clause (`BBER` + BC Major Primary Timber Processing Facilities list `[U]`, gated on `OPEN-DATA-4` and added to App. E.5/E.7).
- **`C10` + `D-02` + `VALIDATION_PROBE` #12 (`BD-429`):** Adopted `C10`'s single vintage rule (`FirstPublicationHashed` default; `FinalRevisionAtHorizon` only with cited publisher policy), stated MDE convention (`δ = 2.486/√n_eff`), `FRED HOUST` `[U]` + horizons `1` & `3` releases, and Federal Register AD/CVD & §232 descriptive interval-forecast scoring. **Modified layout to satisfy `R2_RULES §3` (`D-02`):** because `cc_2` did not have `DEDUP_AUDIT_R1.md`, `C10` patched the full 9-row `§33.9` table; we replaced it with a compact 6-row supply-quirks + macro/trade table deferring cadences/counts/power/eligibility to `P2 §10.4–10.5`, and refined LDAF's MDE to `0.42–0.93` (`n_eff = 7.14–35`) with explicit reconciliation against `P2 §10.5`'s 6-quarter `0.45–0.93`.
- **`VALIDATION_PROBE` #12 (`OPEN-DATA-3` split):** Moved the EPA GHGRP Subpart AA final-rule check from `OPEN-DATA-3` into `OPEN-DATA-4` (M2 federal/Canadian dataset checks before `MVC-1`), leaving `OPEN-DATA-3` cleanly scoped to AR7 CVD + Section 232 HTS stacking so `BD-429` can close `OPEN-DATA-3` on its own without minting an extra OPEN ID.
- **`C18` (F.1 `asupersync` transitive count) + `D-06`:** Collapsed F.1's 6 sibling-crate rows into 1 row citing `P5A §30.6–30.7` per `D-06` while embedding `C18`'s exact corrected figure (`39 direct on unix, ≈ 150 transitive`, `§30.1`, `C091`) directly in that row.
- **`ERGO-02` (envelope provenance in `§33.7`):** Applied per `R2_rulings.md` — updated citation to name **P2 §11.4** as the single definition of `FMT-ENV-1` and **P4 §29.6** as the example & stream-discipline home (rather than putting the definition in P4 §29.6 as our original draft proposed).
- **`ERGO-06` (`§33.6` `fix_cmd` hygiene):** Applied across all 21 rows (`251..271`, `553`), explicitly adding `requires_input` naming `fforest-mirror` (`258`, `267`) or `owner` (`269`) per `R2_rulings.md`. Modified `262`'s `fix_cmd` from `fforest forecast lanes` to caller-eligible `fforest resolver list --domain <r>` (citing `P2 §10.9` `forecast lanes` in `fix_hint`) because `P2 §10.9` omits the `fforest ` prefix on `forecast lanes` (see P2 route below), eliminating P5B's baseline `check_xrefs` verb finding.
- **`C13` (mechanical backtick strip):** Applied conservatively over non-code IDs, anchors, dates, status tags, and units while preserving backticks on all Rust types/fields, CLI verbs/flags, file paths, and URLs, plus tombstoned `OPEN-DATA-2` (`Retired: FVS licence is FACT (C009)...`) in `PART-REGISTERS`.

### Agree not at all / rejected
- **Continuous `[0.85, 1.15]` perturbation band in `C1` (`OPEN-DATA-10`):** Rejected as-written because it violates its own `±2%` re-identification test `13.3%` of the time per mill (`51.1%` over 5 mills); replaced with split band `[0.85, 0.98] ∪ [1.02, 1.15]`.
- **Retaining full `§33.9`, `App. F.1`, `App. F.2`, and `App. F.4` tables as in `R2_cc2_PartV`:** Rejected because `R2_RULES §3` makes `DEDUP_AUDIT_R1.md` binding (absent when `cc_2` reviewed); deduplicating them recovers ~`10 KB` without dropping any unique data-lane requirement.

---

## 4. Items Routed to Lead and Sibling Parts

1. **Lead (`PH_appendixH_lead.md` Appendix H.1 — clears `assemble_plan --check`):** Add rows for the two new P5B registries (alongside P5A's already-landed `registries/card_conventions.toml`):
   - `| \`registries/mill_events.toml\` (FMT-MILLEVT-1) | dated mill openings, closures and curtailments citing mirrored primary docs by sha256 | §33.8 | AnalogMillUniverse; GATE-DATA-03 |`
   - `| \`registries/mirror_identity.toml\` | owner-set HTTP contact identity (e.g., SEC EDGAR User-Agent); never an agent default | §33.7 | \`fforest data mirror\`; GATE-DATA-02 |`
2. **Lead & P7 (beads):**
   - `BD-090` (`WP-03`): update type list (`LicenseTier` → `LicenceTier`, drop `ConfidentialityAxis` → P4 `Label`, add `MirrorReceipt`/`NoticeEntry`/`LicenceTierKey`/`Cadence`, rename `ForecastStreamSpec` → `ResolverSourceSpec`).
   - `BD-105` (`WP-03`): `done_when` asserts `§33.8` step-6 known answer, `FFOREST-REF-271`, and `FFOREST-REF-266` residual-name check.
   - `BD-106` (`WP-03`): `OPEN-DATA-2` is now retired as `FACT` (`C009`); FVS third-party/NVEL audit is `P3A OPEN-GROW-13`.
   - `BD-199` (`WP-06`): consume `FMT-MILLU-1` (`AnalogMillUniverse`) rather than re-seeding mills.
   - `BD-429` (`WP-13`): drop `(+4 mo revision rule)` in favour of `FirstPublicationHashed`, add `FRED HOUST` `[U]` and horizons `1` & `3` releases, and close `OPEN-DATA-3` (now trade-only; GHGRP AA moved to `OPEN-DATA-4`).
3. **P3B (`§18`, `§19.3`):** Consume `§33.8`'s `AnalogMillUniverse` (`FMT-MILLU-1`) directly; remove duplicate mill-seeding prose.
4. **P2 (`§10.4`, `§10.5`, `§10.8`, `§10.9`):**
   - `§10.4`: note `WPU0811` and `HOUST` `[U]` resolve on `FirstPublicationHashed` (horizons 1 & 3), and add `Federal Register AD/CVD & §232` descriptive row.
   - `§10.5`: reconcile 6-quarter (`7.1–30`, `0.45–0.93`) vs 6–7 quarter (`7.1–35`, `0.42–0.93`) LDAF MDE row.
   - `§10.8:744`: note `fforest resolver snapshot` is `fforest-mirror`-only (ERGO-06 hygiene for `258`/`270`).
   - `§10.9:752`: prefix `fforest ` before `forecast lanes` so `check_xrefs.py` adds `(forecast, lanes)` to the verb inventory (also clears `beads:WP-15 BD-495`).
   - Optional (`cc_2` note): name the `P2 §8` basis type for `ResolverSourceSpec.unit_basis` (`USD/green_short_ton`).
5. **P4 (`§29.4`, `§29.6`):** Register `mill_events.toml`, `mirror_identity.toml`, and `fforest exchange promote` (`§30.5`) in `§29.4` (and `§29.6` cites `§33.7` for the six `epistemic.provenance` fields).

---

## 5. Verification Results (`R2_RULES §5`)

- **`gen_registers.py planning/plan_parts --out /dev/null`:** `parts=19 ids=1172 unique=1172`, **`problems=0`**.
- **`assemble_plan.py --check`:** `0` P5B register, structural, section-order, ARMS, or marker problems (`problems=3` solely from the 3 new Part V `registries/*.toml` paths awaiting lead's Appendix H.1 rows: `P5A`'s `card_conventions.toml` + `P5B`'s `mill_events.toml` and `mirror_identity.toml`).
- **`check_xrefs.py` (pre vs post on scratch assembly):**
  - Pre-R2 P5B findings: **`2`** (`fforest forecast lanes` unregistered verb at `P5B.md:326`; `FFOREST-REF-553` uncited at `P5B.md:842`) + `1` advisory (`BET-DATA-1`).
  - Post-R2 P5B findings: **`0` problems, `0` advisories** (`refs=0, ids=0, verbs=0, uncited=0`).
- **Stale symbol check on `P5B.md`:** `0` hits for `LicenseTier`, `ConfidentialityAxis`, or `PrivateWalled`.
