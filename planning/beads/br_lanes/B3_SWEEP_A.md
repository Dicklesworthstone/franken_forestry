# B3 final sweep A

Worker A covered lanes WP-00, WP-01b, WP-03, WP-04, WP-05a, WP-05b, WP-06a, WP-06b, WP-07a, WP-07b, WP-08 and WP-09.

| Item | Count |
|---|---|
| Pending route rows | 235 |
| Beads touched | 121 |
| Route rows not found in br descriptions | 0 |
| Descriptions over 40,000 B | 0 |

Checks after `br sync --flush-only`:
- `br_check --phase B3`: problems=0.
- `check_open_b3`: the only stale line is in WP-16 (BD-528, B3D-WP-15b-06), which is outside this sweep's lanes. None of this sweep's beads has a stale line or a label without a line.

Scratch files: $BUILD_SSD/tmp/brconv/b3/sweepA/ (check.md, open.tsv, p/, work/, before/, before2/).

## Beads

- BD-007 (ff-bd-007-zw2, WP-00): B3D-WP-15b-55; 40,000 B.
- BD-018 (ff-bd-018-aob, WP-00): B3D-FINAL-01; 28,765 B.
- BD-051 (ff-bd-051-zn3, WP-01b): B3D-FINAL-02; 30,943 B.
- BD-092 (ff-bd-092-5nv, WP-03): B3D-FINAL-10; 33,014 B.
- BD-105 (ff-bd-105-cqi, WP-03): B3D-FINAL-22; 39,967 B; open-b3 kept; OPEN-B3 B3D-WP-03-43 and -71 have no register entry.
- BD-107 (ff-bd-107-4kj, WP-03): B3D-FINAL-22; 37,399 B.
- BD-108 (ff-bd-108-a49, WP-03): B3D-FINAL-22; 39,988 B.
- BD-117 (ff-bd-117-4cu, WP-03): B3D-FINAL-22; 39,988 B.
- BD-121 (ff-bd-121-c36, WP-04): B3D-WP-04-100, B3D-WP-04-101, B3D-WP-04-106, B3D-FINAL-04; 39,414 B.
- BD-122 (ff-bd-122-9ll, WP-04): B3D-WP-04-100, B3D-WP-04-101, B3D-WP-00F-3, B3D-FINAL-04; 30,330 B.
- BD-123 (ff-bd-123-pj2, WP-04): B3D-WP-15a-04, B3D-WP-04-102, B3D-WP-04-113, B3D-WP-04-29; 29,995 B.
- BD-126 (ff-bd-126-ig2, WP-04): B3D-WP-04-102, B3D-WP-04-103, B3D-WP-04-29; 39,930 B.
- BD-127 (ff-bd-127-ncj, WP-04): B3D-WP-15a-04, B3D-WP-04-104, B3D-WP-04-106, B3D-WP-04-113; 39,994 B.
- BD-128 (ff-bd-128-wid, WP-04): B3D-FINAL-04; 32,242 B.
- BD-130 (ff-bd-130-p3l, WP-04): B3D-WP-15b-14, B3D-WP-04-100, B3D-WP-04-101, B3D-WP-04-104, B3D-WP-04-106, B3D-WP-04-107, B3D-WP-04-109, B3D-WP-04-113, B3D-WP-04-115, B3D-FINAL-04; 39,993 B.
- BD-131 (ff-bd-131-qzj, WP-04): B3D-WP-10-51, B3D-LEAD-15a, B3D-WP-04-105, B3D-FINAL-04, B3D-FINAL-05, B3D-WP-06b-01; 34,349 B.
- BD-132 (ff-bd-132-i12, WP-04): B3D-WP-04-101, B3D-WP-04-103, B3D-WP-04-106, B3D-WP-00F-3; 39,993 B.
- BD-137 (ff-bd-137-9gp, WP-04): B3D-WP-04-100, B3D-WP-04-101, B3D-WP-04-104, B3D-WP-04-106, B3D-WP-04-107, B3D-WP-04-110, B3D-FINAL-04; 39,987 B.
- BD-138 (ff-bd-138-dza, WP-04): B3D-WP-04-104, B3D-WP-04-113; 39,968 B.
- BD-139 (ff-bd-139-z7v, WP-04): B3D-WP-11a-84, B3D-WP-04-105, B3D-WP-04-109, B3D-FINAL-04, B3D-FINAL-05, B3D-WP-06b-01; 28,415 B.
- BD-140 (ff-bd-140-6i7, WP-04): B3D-WP-04-106, B3D-WP-04-108, B3D-WP-04-114; 39,982 B.
- BD-141 (ff-bd-141-hin, WP-04): B3D-WP-04-108, B3D-WP-04-115; 37,956 B.
- BD-143 (ff-bd-143-ces, WP-04): B3D-WP-04-111; 27,583 B.
- BD-145 (ff-bd-145-pw0, WP-04): B3D-WP-11a-76; 39,380 B.
- BD-146 (ff-bd-146-9rq, WP-04): B3D-WP-04-112, B3D-WP-04-116, B3D-WP-06b-01; 36,785 B.
- BD-149 (ff-bd-149-mrv9, WP-04): B3D-WP-04-103, B3D-WP-06b-01; 22,514 B.
- BD-155 (ff-bd-155-crew, WP-05a): B3D-FINAL-21; 39,987 B.
- BD-158 (ff-bd-158-w4p8, WP-05a): B3D-LEAD-13; 28,369 B.
- BD-171 (ff-bd-171-obpi, WP-05a): B3D-WP-06b-01; 39,979 B.
- BD-173 (ff-bd-173-cm9l, WP-05b): B3D-FINAL-09, B3D-LEAD-09; 23,693 B.
- BD-174 (ff-bd-174-lu8w, WP-05b): B3D-LEAD-09; 16,963 B.
- BD-175 (ff-bd-175-e1mu, WP-05b): B3D-LEAD-09, B3D-FINAL-20; 14,503 B.
- BD-181 (ff-bd-181-cofc, WP-05b): B3D-FINAL-23; 26,677 B.
- BD-182 (ff-bd-182-hhlo, WP-05b): B3D-LEAD-09; 13,423 B.
- BD-191 (ff-bd-191-n6sz, WP-06a): B3D-LEAD-22c, B3D-WP-06a-100, B3D-WP-06a-101, B3D-WP-06a-103, B3D-WP-06a-104; 36,837 B.
- BD-192 (ff-bd-192-d63x, WP-06a): B3D-LEAD-22c, B3D-WP-06a-104; 24,738 B.
- BD-193 (ff-bd-193-ta4y, WP-06a): B3D-LEAD-22c, B3D-WP-06a-102; 30,480 B.
- BD-194 (ff-bd-194-7ugy, WP-06a): B3D-WP-06a-103; 22,298 B.
- BD-196 (ff-bd-196-1cqd, WP-06a): B3D-LEAD-22c, B3D-WP-06a-104, B3D-WP-06a-105; 36,041 B.
- BD-197 (ff-bd-197-7s6x, WP-06a): B3D-LEAD-22c, B3D-WP-06a-102, B3D-WP-06a-105, B3D-WP-06a-106; 24,769 B.
- BD-198 (ff-bd-198-b6qo, WP-06a): B3D-WP-06a-107; 22,220 B.
- BD-199 (ff-bd-199-qgmh, WP-06a): B3D-LEAD-22c; 21,091 B.
- BD-201 (ff-bd-201-jwj3, WP-06a): B3D-LEAD-22c, B3D-WP-06a-107; 17,024 B.
- BD-202 (ff-bd-202-d0bd, WP-06a): B3D-LEAD-22c; 17,776 B.
- BD-203 (ff-bd-203-ep3v, WP-06a): B3D-LEAD-22c, B3D-WP-06a-108, B3D-WP-06a-109; 26,811 B.
- BD-207 (ff-bd-207-4lxi, WP-06a): B3D-LEAD-21f, B3D-LEAD-21g, B3D-WP-06a-103, B3D-WP-06a-110, B3D-WP-06a-111, B3D-WP-06a-112; 24,292 B.
- BD-208 (ff-bd-208-gq5i, WP-06a): B3D-WP-06a-114; 17,038 B.
- BD-209 (ff-bd-209-muq0, WP-06a): B3D-WP-06a-113; 22,074 B.
- BD-210 (ff-bd-210-dhl4, WP-06a): B3D-WP-06a-114, B3D-WP-06a-115; 22,421 B.
- BD-212 (ff-bd-212-z46b, WP-06a): B3D-LEAD-22c, B3D-WP-06a-116, B3D-WP-06a-117; 23,117 B.
- BD-215 (ff-bd-215-ysm9, WP-06b): B3D-WP-06b-101, B3D-WP-06a-103, B3D-WP-06a-104; 18,697 B.
- BD-216 (ff-bd-216-dp4e, WP-06b): B3D-WP-06b-100, B3D-WP-06b-102, B3D-WP-06b-104; 20,030 B.
- BD-217 (ff-bd-217-vh1q, WP-06b): B3D-WP-06b-100; 20,912 B.
- BD-218 (ff-bd-218-eb1h, WP-06b): B3D-WP-06b-102; 14,765 B.
- BD-219 (ff-bd-219-wzs7, WP-06b): B3D-WP-06b-102, B3D-WP-06b-104; 18,045 B.
- BD-221 (ff-bd-221-mc6v, WP-06b): B3D-WP-06b-108; 20,409 B.
- BD-222 (ff-bd-222-202i, WP-06b): B3D-WP-06b-103, B3D-WP-06b-104, B3D-WP-06b-105; 25,989 B.
- BD-223 (ff-bd-223-ryc5, WP-06b): B3D-WP-06b-102; 13,944 B.
- BD-224 (ff-bd-224-ocs3, WP-06b): B3D-WP-06b-102; 13,800 B.
- BD-225 (ff-bd-225-nrv8, WP-06b): B3D-WP-06b-102; 19,572 B.
- BD-227 (ff-bd-227-xwqn, WP-06b): B3D-WP-06b-106; 15,342 B.
- BD-230 (ff-bd-230-x6tb, WP-07a): B3D-WP-02a-01; 39,914 B.
- BD-231 (ff-bd-231-xwzi, WP-07a): B3D-WP-05b-24, B3D-WP-07a-101; 32,587 B.
- BD-233 (ff-bd-233-i73i, WP-07a): B3D-WP-05b-24, B3D-WP-07a-87; 34,291 B; open-b3 lifted.
- BD-234 (ff-bd-234-xks4, WP-07a): B3D-WP-05b-24, B3D-FINAL-03; 27,497 B.
- BD-235 (ff-bd-235-7dqf, WP-07a): B3D-WP-07a-100, B3D-FINAL-06; 32,753 B.
- BD-238 (ff-bd-238-3xk3, WP-07a): B3D-WP-05b-24, B3D-WP-07a-103; 21,282 B.
- BD-239 (ff-bd-239-wc53, WP-07a): B3D-WP-05b-24; 26,756 B.
- BD-240 (ff-bd-240-z3s5, WP-07a): B3D-WP-10-27; 39,235 B.
- BD-241 (ff-bd-241-5xiy, WP-07a): B3D-WP-07a-87; 26,750 B; open-b3 lifted.
- BD-243 (ff-bd-243-cw0b, WP-07a): B3D-WP-07a-85; 23,708 B; open-b3 lifted.
- BD-244 (ff-bd-244-xfvn, WP-07a): B3D-WP-05b-24, B3D-WP-07a-86; 25,612 B; open-b3 lifted.
- BD-246 (ff-bd-246-v094, WP-07a): B3D-WP-12-04, B3D-WP-07a-101; 28,052 B.
- BD-248 (ff-bd-248-rgqu, WP-07a): B3D-WP-07a-102; 14,864 B.
- BD-250 (ff-bd-250-tvqh, WP-07a): B3D-WP-07a-103; 17,787 B.
- BD-253 (ff-bd-253-lpal, WP-07b): B3D-WP-07a-86; 31,886 B; open-b3 lifted.
- BD-254 (ff-bd-254-q6h2, WP-07b): B3D-WP-07a-86; 18,441 B; open-b3 lifted.
- BD-255 (ff-bd-255-udnu, WP-07b): B3D-WP-07a-86, B3D-WP-07b-100, B3D-WP-07b-101; 27,289 B; open-b3 lifted.
- BD-258 (ff-bd-258-ihr7, WP-07b): B3D-WP-10-23; 19,832 B.
- BD-260 (ff-bd-260-pdou, WP-07b): B3D-WP-10-37, B3D-LEAD-22e; 19,932 B.
- BD-261 (ff-bd-261-guh4, WP-07b): B3D-WP-10-37, B3D-LEAD-22e, B3D-WP-07b-102; 20,781 B.
- BD-262 (ff-bd-262-q0p5, WP-07b): B3D-WP-07b-103, B3D-LEAD-09; 25,374 B.
- BD-265 (ff-bd-265-2jsb, WP-07b): B3D-WP-07b-101; 14,631 B; open-b3 kept; OPEN-B3 B3D-WP-07b-16 has no register entry.
- BD-266 (ff-bd-266-gl3a, WP-07b): B3D-LEAD-22f, B3D-WP-07b-101; 19,380 B.
- BD-267 (ff-bd-267-ha9q, WP-07b): B3D-WP-07a-101, B3D-WP-07b-104; 16,138 B.
- BD-270 (ff-bd-270-3ir1, WP-08): B3D-LEAD-18b, B3D-LEAD-21d, B3D-WP-18-03; 39,985 B.
- BD-271 (ff-bd-271-kcoj, WP-08): B3D-LEAD-21d; 31,457 B.
- BD-276 (ff-bd-276-6ngb, WP-08): B3D-LEAD-22f; 39,986 B; LEAD-22f: Recalibrated on a ValidationOnly study refuses 181; test `recalibrated_validation_only_study_181`.
- BD-277 (ff-bd-277-m2dn, WP-08): B3D-LEAD-19a, B3D-LEAD-22f; 39,991 B; StudyPurpose field (EDITS_LEAD-22 text) and tests `study_purpose_goldens` and `study_binding_by_lead_horizon`.
- BD-281 (ff-bd-281-qqe7, WP-08): B3D-WP-13-08, B3D-WP-00-47; 39,492 B.
- BD-283 (ff-bd-283-bob2, WP-08): B3D-LEAD-22f, B3D-FINAL-19; 39,858 B; trimmed 40,069 -> 39,858 B with no test, number, code or fixture lost (B3D-FINAL-19): eight LEAD lines that re-quoted register text now point into Scope C-G; LEAD-22f adds Scope E item 7 and `calcert_validation_only_study_181`.
- BD-285 (ff-bd-285-8g02, WP-08): B3D-LEAD-15c-2; 39,991 B; own `forecast score` adapter; test `forecast_score_adapter_calls_verbs`.
- BD-286 (ff-bd-286-7xzp, WP-08): B3D-LEAD-18c, B3D-LEAD-22f; 37,130 B.
- BD-289 (ff-bd-289-qkfx, WP-08): B3D-LEAD-15a, B3D-LEAD-15c-2, B3D-LEAD-22f; 39,973 B; own M0 adapters; e2e leaf steps run through the bin; M0 studies Calibration; tests `forecast_m0_adapters_call_verbs` and `m0_studies_purpose_calibration`; the edge to BD-301 was already in br.
- BD-292 (ff-bd-292-2wfn, WP-08): B3D-WP-10-37, B3D-LEAD-22e; 35,869 B; open-b3 kept; OPEN-B3 B3D-WP-10-37-fam has no register entry.
- BD-294 (ff-bd-294-zr9r, WP-08): B3D-LEAD-18a, B3D-WP-07b-102; 29,235 B.
- BD-295 (ff-bd-295-jyr6, WP-08): B3D-WP-07b-102; 24,927 B.
- BD-296 (ff-bd-296-okud, WP-08): B3D-WP-13-02, B3D-WP-13-43, B3D-LEAD-19c; 39,969 B; AL/SC/VA resolver rows (test `fcst02_fia_resolver_rows_owner_values`); live addendum and outcome snapshot go to BD-297.
- BD-297 (ff-bd-297-pjv8, WP-08): B3D-LEAD-19c; 20,106 B; open-b3 lifted; written up as a full nine-heading bead (extra task).
- BD-300 (ff-bd-300-mwr5, WP-09): B3D-LEAD-22c, B3D-FINAL-01, B3D-FINAL-27; 39,981 B.
- BD-301 (ff-bd-301-jyjo, WP-09): B3D-WP-14-47, B3D-LEAD-21c, B3D-FINAL-25; 38,545 B.
- BD-302 (ff-bd-302-gr9t, WP-09): B3D-FINAL-26; 27,420 B.
- BD-306 (ff-bd-306-olmy, WP-09): B3D-FINAL-26; 22,836 B.
- BD-307 (ff-bd-307-ih9v, WP-09): B3D-WP-09-73; 33,773 B.
- BD-310 (ff-bd-310-ktef, WP-09): B3D-FINAL-28; 33,711 B.
- BD-311 (ff-bd-311-4lj3, WP-09): B3D-FINAL-29; 21,935 B.
- BD-312 (ff-bd-312-w5fo, WP-09): B3D-FINAL-01; 19,106 B.
- BD-315 (ff-bd-315-93n4, WP-09): B3D-FINAL-26; 27,110 B.
- BD-316 (ff-bd-316-6di6, WP-09): B3D-FINAL-30; 22,651 B.
- BD-627 (ff-bd-627-jl23, WP-00): B3D-WP-20-10; 20,541 B.
- BD-700 (ff-bd-700-f0xj, WP-01b): B3D-WP-20-62; 39,998 B.
- BD-732 (ff-bd-732-90ve, WP-07b): B3D-WP-07a-85; 30,164 B; open-b3 lifted.
- BD-734 (ff-bd-734-gtyr, WP-01b): B3D-FINAL-24; 20,713 B.
- BD-735 (ff-bd-735-rgki, WP-08): B3D-LEAD-21d; 29,077 B.
- BD-770 (ff-bd-770-bzll, WP-08): B3D-LEAD-15c-2; 31,760 B.
- BD-810 (ff-bd-810-1rgk, WP-09): B3D-FINAL-27; 27,561 B.
- BD-811 (ff-bd-811-g9sb, WP-09): B3D-FINAL-27; 25,459 B.
- BD-846 (ff-bd-846-zrug, WP-05b): B3D-LEAD-13; 23,254 B.
- BD-847 (ff-bd-847-2fku, WP-05a): B3D-LEAD-19c, B3D-FINAL-20; 14,823 B; written up as a full nine-heading bead (extra task); open-b3 lifted.
- BD-882 (ff-bd-882-z456, WP-07b): B3D-WP-10-37, B3D-LEAD-22e; 21,115 B.
- BD-886 (ff-bd-886-1b0y, WP-06b): B3D-WP-06b-107; 20,366 B.

## Flags for the lead

- BD-277 (B3D-LEAD-19a): the decision does not say how `fill_from_study(question, dist, rule, baselines, author)` learns the forecast's info-set lead when several open studies of one lane list the question. The signature has no lead argument, so the lead should pick one.
- BD-277: `study_resolution_by_roster` now reads "rosters of two lanes" so that it agrees with LEAD-19a. The B3D-WP-08-21 LEAD line keeps the refused laws but points to Scope §4 for the supported set. BD-273's full (law, rule) pair list now lives only in BD-273.
- BD-283: B3D-FINAL-19 condensed these LEAD lines into pointers: 01a-49, 08-03, 01b-12, 08-26, 08-27, 08-46, 08-47 and 08-50. The full values remain in Scope C to G and under Tests.
- BD-276: the 02b-26 and 08-61 LEAD lines were condensed. 08-58 dropped "BD-329 generates help; no WP-08 -> WP-09 edge"; B3D-LEAD-15a amended that clause in any case.
- BD-285: B3D-LEAD-15c-2 supersedes the B3D-WP-08-54 route text "no fforest-cli code"; the bead now writes the `forecast score` adapter. The BD-040 refusal-builder field names were condensed to "fields from the refusals.toml row".
- BD-289: under the new e2e, the leaf steps run through the generated bin. `study_commit` and the import steps stay on the `forecast_m0_probe` example, because the import has no verb row (B3 reading). The P-8 forms and the `ForecastRecord` field list, which restated BD-058's and BD-277's text, are now pointers; the 137 B golden SHA-256 is kept in full.
- BD-296: "GA uses BD-108's ga.fia.plot_grm" comes from 13-02's list of M0 spellings. "BD-296's tests use a fixture outcome snapshot" is a B3 reading of B3D-WP-13-43. The 00F-a and 08-51 LEAD lines were condensed, so BD-007's list of `--register` 240 cases now lives only in BD-007. The Considerations line on the live-addendum gap was removed, since B3D-LEAD-19c closed it.
- BD-270: four changes from this sweep.
  - The 01a-55 LEAD line was condensed; the TransformCap fields and the NL-2 meet are deferred to BD-044.
  - Its plan hashes are abbreviated.
  - Interfaces still says "BD-296's publication addendum", which is now BD-297's (B3D-LEAD-19c); this was not routed to BD-270.
  - The 01a-49 context still says BD-286 mints, where B3D-LEAD-18c reads "carries".
- BD-292: OPEN-B3 B3D-WP-10-37-fam is kept, but B3D-LEAD-22e has settled it in substance; the lead should close it. The Added acceptance line about the frozen plan's digest and the `output=` close reason is ambiguous now that the campaign freeze is BD-882's.
- BD-294: "the foil's descriptive sharpness" was dropped, because Null rows carry no foil (B3D-WP-07b-102).
- BD-265 and BD-266 adopt the "closes output=" reading. BD-266 closes with output= only "when it writes the M2 entry"; the close when FAM-01 did not fire is unstated.
- BD-770: the B3D-WP-08-58 note "no edge to WP-09" is annotated as amended by B3D-LEAD-15a.
- BD-243: `loader_tolerates_absent_scope` is superseded by `ka_scope_required_218` (B3D-WP-07a-85).
- BD-267: "BD-417 depends+ BD-348" (B3D-WP-07b-104) belongs to BD-417's WP-12 lane and was not added here.
- BD-297: some readings are B3 readings, not register text (recorded in its Considerations).
- BD-108: a test supersession is recorded in the bead.
- BD-007: the description is exactly 40,000 B, at the cap.
- BD-315: FINAL-26 and B3D-WP-09-71 name the map file differently.
- BD-123: two B3 readings: the guard `need_m: Option<u16>` and the SIM_THRESHOLDS value.
- BD-301: the eighth substrate verb has no stated adapter owner.
- BD-311: its fix_cmd uses `fforest brief stand`; please confirm.
- BD-131: the order of the mill_universe source against B3D-WP-10-51.
- BD-140: `recompiling_op_needs_tables` is superseded.
- BD-138: the 1984 date in -27 was replaced.
- BD-146: BET-LB-1 is now a CAS object plus an ADR.
- BD-149: stand_footprint is not routed.
- The deps BD-366 -> BD-139 and BD-360 -> BD-145 were not added; they lie outside this sweep's lanes.
- B3D-WP-04-107: "before reading any input" is a B3 reading.
- BD-130: stale line numbers were dropped.
- BD-201: `role_input_need_178` is superseded (expected warn).
- BD-222: tests named `_218` were renamed `_142` (expected warn).
- BD-207: the merged stem position is a B3 reading, and the 218 recompute is not routed to BD-192.
- BD-210: check-caps comes through BD-013.
- BD-216: the salt-custody flag is kept.
- BD-218: the crash-point flag for the §28 owner is kept.
- BD-212: the road appraise row gained 210, 218 and exit 8.
- BD-197: the check row lists 165.
- Gate beads BD-216, 218, 219, 223, 224 and 225: dependency reachability to BD-007 was not re-checked.
- BD-235: its done_when already reads gym-gen.
- Shortened wording throughout: in beads near the cap, the plan_now and plan_final hashes in Provenance are abbreviated (head…tail), and some LEAD lines that restated Scope now point to it. Test names, numbers, codes and fixtures are unchanged.

B3 SWEEP A DONE planning/beads/br_lanes/B3_SWEEP_A.md
