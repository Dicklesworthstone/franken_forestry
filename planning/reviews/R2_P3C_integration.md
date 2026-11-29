# Round-2 integration report: `P3C.md` (§21–§25)

- **File edited:** `planning/plan_parts/P3C.md` only. No other part, bead file or lead file was touched, and no file was
  deleted.
- **New scripts:** `planning/repro/acct01_known_answers.py` (exact `Fraction`s, half-even cents, exit 8 on any
  mismatch) and `planning/repro/p3c_gate_arith.py`.
- **Inputs:** `R2_cc3_P3A_P3C.md` (RV-04, 06, 07 §22 side, 09, 10, 12, 14, 16, 18, 19); `VALIDATION_PROBE_R1.md`
  (findings 4, 7, 8 and the ADR-justification rows for P3C); `DEDUP_AUDIT_R1.md` (D-01, D-02, D-03, D-09, D-17,
  D-35); `XREF_REPORT_R1b.md`; `R2_agy_agent_ergonomics.md` (ERGO-06; ERGO-08 hunks noted only); the coordinator's
  QoE / GATE-DEC-04 item from `R1_P3B_integration.md`; and R2_RULES §1–§2 applied to the whole part.

## 1. Net bytes

| | Before R2 | After R2 | Delta |
|---|---:|---:|---:|
| `P3C.md`, UTF-8 bytes | 101,249 | **101,200** | **−49** |
| Lines | — | 1,246 | — |

All lines are ≤ 118 columns. The additions were paid for by three things. First, the five verdict tables became
one-line pointers (RV-14 / D-01). Second, D-35, D-02 and D-17 became citations. Third, the PART-REGISTERS block was
tightened from 16,009 B to 14,887 B, with no ID dropped and every § ref unchanged. The additions were: *Why* and
*Rejected* on every ADR, the KA-ACCT fixtures, the nine QoE formulas, §404(f)'s conditions, the canopy profile,
TOST, `DisturbancePath`, `CapacityPath`, `RegimePath` and OPEN-RISK-6.

## 2. Re-derivations (all re-computed; the review's byte counts were not reused)

- **KA-ACCT-1, §194.** $25,000 spent, $10,000 expensed, $15,000 amortized over 84 months from July 2027. The rule is
  remaining basis × months in the year ÷ months left, half-even. The schedule is 1,071.43; 2,142.86; 2,142.86;
  2,142.86; 2,142.85; 2,142.86; 2,142.85; 1,071.43, which sums to 15,000.00. Rounding each year on its own sums to
  15,000.02. Year 1 is 1,428.57 when married filing separately and 1,785.71 for a trust.
- **KA-ACCT-2, Reg. 1.611-3.** The unit is 100/7 $/t, kept exact. Depletion is 114,285.71, remaining basis is
  485,714.29, and 34,000 t remain. A unit rounded to the cent first would give 114,320.00, so the fixture keeps the
  unit exact.
- **KA-ACCT-3, §631(a).** The gain is 224,000 − 114,285.71 = 109,714.29. $224,000 becomes the cost of the cut timber,
  so a $240,000 log sale gives 16,000 of ordinary income.
- **RV-16.** 1 − 0.95ⁿ is 0.878 at n = 41 and 0.884 at n = 42. The smallest n giving ≥ 0.95 is 59 (0.9515).
- **RV-10.** With d = 0.67h and z0 = 0.10h at h = 15–25 m, d is 10.05–16.75 m and z0 is 1.5–2.5 m. z0 exceeds 1 m for
  any stand above 10 m.
- **RV-04.**
  - The SE target is max(0.10·|gap|, 0.04·C). At s = C it needs N = 1,250 / 625 / 125 pairs for ρ = 0 / 0.5 / 0.9.
    The gap-only target would need 5,000 / 2,500 / 500 at gap/s = 0.2.
  - The pilot uses the Fisher-z lower bound: at ρ̂ = 0.9 with n = 50 it is 0.8432, a 1.568× pair multiplier.
  - TOST passes when |ĝ| < 0.0842·C. Per case it passes 0.9647 at a zero gap and 0.0500 at a 0.15·C gap; "within one
    SE" would pass only 0.6827.
  - P(≥ 27 of 30) is 0.9796 at a zero gap and below 1e-12 at 0.15·C.
- **RV-12.** A 100 t final harvest plus §15.1's 20 t/ac thin gives 428,571 t/yr in 16,483.5 loads of 26 t, which is 66
  loads per workday. The review's original 30 t/ac thin gives 464,286 t and 17,857 loads.
- **GATE-ACCT-02 (coordinator item).**
  - Unambiguous fixtures: 20/20 bounds the miss rate at 0.1391, since 0.861²⁰ = 0.050.
  - Perturbed fixtures, n = 142, thresholds 134/8: each arm passes 0.9976 and all 18 arms pass 0.9583. An arm at
    0.90/0.10 passes 0.0476.
  - There are 9 × 324 = 2,916 fixtures.

## 3. Dispositions

### Agreed wholeheartedly (applied)

- **RV-06.** GATE-ACCT-01 now names KA-ACCT-1…3 to the cent, and §631(a) without an adopted election is refused (508).
  Each known answer comes from the script. `ReforestationSchedule.amortized` is `Vec<(u16, Money)>`, and
  `depletion_unit` is exact. This is a done_when with a fixture, which R2 §1 requires.
- **RV-09.** ADR-OBL-06 states its conditions:
  - §404(f)(1)(A) with 33 CFR 323.4(a)(1)(ii);
  - for roads, §404(f)(1)(E) with the 15 baseline BMPs of 323.4(a)(6);
  - state manuals under OPEN-OBL-2;
  - recapture under §404(f)(2) and 323.4(c);
  - pinned texts under OPEN-OBL-4.

  The exemption was previously a name with no predicate.
- **RV-10.** ADR-RISK-05 now uses the log-law u(z) with κ = 0.41, d = 0.67h and z0 = 0.10h. The fixed [U] ranges fitted
  25–55 m canopies, not FS-1's stands.
- **RV-14.** Every verdict table (§21.2–§25.2) is now a one-line pointer. Each of the 45 ADRs carries *Why* and
  *Rejected*, and the four whose "why" was an inline "because" were checked. ADR-CARB-02 gained an explicit *Why*.
  This applies R2 §2 to every table, as the ruling requires.
- **RV-16.** The derivation is stated in ADR-RISK-03 (numbers above).
- **RV-18.** §21.4 and §21.6 cite P4 §27.4's `ScenarioIndex` and `MisspecKind::DisturbanceRegime` and no longer extend
  them. The field list is an ask to P4 (§4). P3C defines only the path payloads it owns: `DisturbancePath`,
  `CapacityPath` and `RegimePath`.
- **RV-19.** ADR-ACCT-07 cites ADR-GROW-08's identity and REF-711, and names its rejected alternative.
- **Coordinator, QoE / GATE-DEC-04.**
  - The 5-flag × 4 mapping is gone. §25.3 states all nine checks with DESIGN thresholds, and P3B's G-QOE-1 runs all
    nine.
  - §25.7 makes GATE-DEC-04 an alias of GATE-ACCT-02 with no pass rule of its own. P3B §26.12 supplies 20 + 20 +
    142 + 142 fixtures per class (2,916).
- **Probe finding 4 (BD-475).**
  - The `Channel` enum is now `Market | Contractor | Access | Mill | Insurance`. Timber destroyed is `damage`, and
    degrade is §17's `DegradeRule`.
  - Kernel lag and effect intervals are OPEN-RISK-6 (new, with a fail-closed default).
  - "Insurance above Assumed" now refuses P2's 213 CalibrationRequired.
  - `CapacityPath` and `InsuranceTerms` (the `--terms` input) are typed, and the `B6 §6.2` citation is removed.
- **Probe finding 7 (BD-516).** There are nine formulas with thresholds (above).
- **Probe finding 8 (BD-367).** KILL-RISK-PHYS now has:
  - a case schema: treatment pair, hazard, outcome measurand, interval and source;
  - a definition of "unambiguous": an interval that excludes zero;
  - the risk maintainer named as curator by M2;
  - a rule that fewer than 41 cases means the fallback.

  `q_min` is P2's (§4).
- **Probe ADR rows.** ADR-FIELD-02 rejects sanitize-then-trust and model filtering. ADR-RISK-07 rejects fitted kernels
  and omission. ADR-ACCT-10 has a protocol-level *Why* and *Rejected*.
- **DEDUP D-35.** The §21.1 source table is now one line citing App. E.2–E.5.
- **DEDUP D-02.** The disturbance-release lag sentence now cites P2 §10.4.
- **DEDUP D-17.** ADR-FIELD-01..03 cite P5B §33, P4 INV-AUTH-8/-9 and P2 ADR-CLAIM-05 without restating them, and
  §24.4's `DialectRow` redefinition of P5B's row is removed.
- **DEDUP D-01.** Brenner and IW rows survive only as lineage tags inside the ADRs.
- **DEDUP D-03, D-09 (P3C is the home).** OCAP stays in §23 and the FA caps stay in the §25.1 table. §25.3 now cites
  §25.1 for the caps instead of restating them.
- **ERGO-06.**
  - The preface rule now reads: a `fix_cmd` is a verb the receiving role may run; otherwise it is null and the
    `fix_hint` names the role that can act.
  - 414 no longer sends an agent to the human-only `contractor verify`; it gives `contractor show` and "a human
    verifies".
  - 410, 412 and 508 are null and name the owner or human role. 409 and 418 hints name the human step.
  - Retired 421 and 422 now carry "(exit 6)", so Appendix I shows 6, not `?`.
- **XREF.** R1b's §34.7 citations and the uncited KILL-FIELD-1 and OPEN-ACCT-2 are resolved. OPEN-OBL-2, OPEN-ACCT-3
  and OPEN-RISK-6 are cited in the body. P3C's check_xrefs count is now 0.
- **R2 §1 sweep.**
  - Outside citations were removed or stated: `B6 §6.2`, the Cornell URLs (moved to `tax_rules.toml`), and the
    resolved SPINE-CONFLICT paragraph.
  - Undefined types now cite their owners: `SignatureClass` became P4's `SignatureActId`, and `HumanActId` names
    P2 §12.4's `HumanAct` record.
  - Every tested refusal has a code. Drought-versus-insect attribution is 104, and a pool residual is P2's 101.
  - Review history was removed from the body: "probe's 51", the 0.9⁶ history, the 12-case history, the 0.380 note,
    "(was NNN)" in the code tables, and the old ACCT-02 rule. Retired and alias register lines stay.

### Agreed somewhat (modified)

- **RV-04.** Accepted, with the floor written as SE ≤ max(0.10·|gap|, 0.04·C) and pilot sizing at the Fisher-z lower
  bound of ρ̂. A point estimate of ρ under-sizes N by 1.57× at n = 50. The kill uses TOST against ±0.15·C in ≥ 27 of
  ≥ 30 planted cases, so it can fire when the true gap is zero, which the old rule could not.
- **RV-07 (§22 side).** The edition rule is in §22.4: FIA NSVB since September 2023, editions never differenced, and
  a protocol-prescribed edition winning [U]. The review routed an edition mix to P5B FFOREST-REF-258, but 258 is
  SnapshotUnpinned. The refusal is P2's 113 MeasurandFamilyMix.
- **RV-06's §1231 wording.** Dropped. P3C lists §1231 character as [U] (OPEN-ACCT-1), so KA-ACCT-3 says "gain", not
  "§1231 gain".
- **RV-12.** The Fermi figure uses §15.1's 20 t/ac thin: 428,571 t and 16,484 loads, as the review asked. P3C also
  cites OPEN-ACCT-3 in ADR-ACCT-02. The 66-per-workday figure was re-derived (65.9).

### Not agreed

- **ERGO-08 hunks 4–7** (§21.8, §22.8, §24.6, §25.6 verb renames into the `risk`, `carbon`, `field` and `acct`
  clusters). Not applied, per the ruling: the lead applies `R2_VERB_MAP.tsv` in one pass. One non-rename fact from
  hunk 6 was kept: `verify` is human-only.

## 4. Items for other parts

- **P4 §27.4 (RV-18).**
  - `ScenarioIndex` should own `disturbance: DisturbancePathId`, `regulatory: RegimePathId` and
    `insurance: CapacityPathId`. The path types are defined in P3C §21.6 and §23.4.
  - `MisspecKind::DisturbanceRegime(HazardShift)` should take P3C §21.4's variants.
- **P4 §28.1 (RV-12).** The FS-1 Fermi row should read 428,571 t/yr and 16,484 loads (20 t/ac thin).
- **P4 (ERGO-11/-13).** Mark P3C's long or batch verbs when the job contract lands: `hazard eventset build`,
  `hazard generator fit`, `carbon render` and `field import`. P3C did not mark them, because the brief limited ERGO
  to refusals.
- **P5A line 56.** Cite "ADR-ACCT-01, P3C §25.3" rather than §25.2, which is now a pointer.
- **P5B FMT-DIALECT-1.** Add `vendor` and `version` (the export edition) columns. P3C ADR-FIELD-01 relies on them and
  no longer defines `DialectRow`. Also confirm 258's scope; P3C no longer cites it for edition mixes.
- **P2 §7.5–7.6.** Give `q_min` (G-ABS / INV-RISK-4) a value or an OPEN id with a default.
- **P3B.**
  - Give `DegradeRule` (§17) default degrade deadlines; P3C §21.5 cites it for degrade.
  - Take §26.9 G-QOE-1's thresholds from P3C §25.3's nine formulas, and supply §26.12's FS-3 fixtures
    (20 + 20 + 142 + 142 per class).
- **P3A.** OPEN-GROW-10's tax-depletion note should cite KA-ACCT-2, and ADR-GROW-10 should carry RV-07's §14 text;
  P3C cites only the §22 side.
- **Lead / App. I.** None. 421 and 422 now parse as exit 6.

## 5. Items for beads (not edited)

- **BD-475:** use the channel list `Market | Contractor | Access | Mill | Insurance`; have
  `insurance_above_assumed_refused` assert P2's 213; add OPEN-RISK-6's default to done_when.
- **BD-489:** `contractor verify` is human-only; the agent path asserts 414 with a `contractor show` fix.
- **BD-516:** add the nine formulas and thresholds from §25.3, and one FS-3 company-period fixture per class.
- **BD-367:** add KILL-RISK-PHYS's case schema, the "unambiguous" rule and the curator.
- **BD-485:** cites P5B 252 where the real-entity refusal is 266.

## 6. Checks (`R2_RULES §5`)

- `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null`: problems=0 (1,181 unique ids).
- `python3 -I planning/tools/assemble_plan.py --check`: problems=0. The plan-wide 1.15 MB size warning is still
  there: 1,162,513 B with other parts mid-integration.
- The plan was assembled to `$BUILD_SSD/tmp/r2p3c/plan.md`, then `check_xrefs.py` was run on it. P3C went
  from **2 to 0** (13 plan-wide, none P3C's).
- `acct01_known_answers.py`: ALL OK. `p3c_gate_arith.py`: runs clean. Max line width in P3C: ≤ 118.
