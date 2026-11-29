# Steady-state check: plan_after_R3.md → plan.md

Prose without §42: 11,751 → 11,176 lines; removed 4,626, added 4,051; churn 0.378; worst section 0.936. **Verdict: STRUCTURAL.**

| Section | Old lines | New lines | Removed | Added | Churn |
|---|---:|---:|---:|---:|---:|
| front | 4 | 4 | 0 | 0 | 0.000 |
| 0 | 307 | 73 | 260 | 26 | 0.753 |
| 1 | 122 | 107 | 40 | 25 | 0.284 |
| 2 | 47 | 45 | 38 | 36 | 0.804 |
| 3 | 75 | 76 | 55 | 56 | 0.735 |
| 4 | 20 | 20 | 0 | 0 | 0.000 |
| 5 | 46 | 47 | 7 | 8 | 0.161 |
| 6 | 29 | 29 | 0 | 0 | 0.000 |
| 7 | 254 | 246 | 97 | 89 | 0.372 |
| 8 | 254 | 270 | 93 | 109 | 0.385 |
| 9 | 112 | 111 | 46 | 45 | 0.408 |
| 10 | 398 | 394 | 247 | 243 | 0.619 |
| 11 | 161 | 147 | 127 | 113 | 0.779 |
| 12 | 200 | 223 | 87 | 110 | 0.466 |
| 13 | 340 | 325 | 111 | 96 | 0.311 |
| 14 | 831 | 812 | 292 | 273 | 0.344 |
| 15 | 278 | 264 | 105 | 91 | 0.362 |
| 16 | 315 | 314 | 126 | 125 | 0.399 |
| 17 | 361 | 384 | 109 | 132 | 0.323 |
| 18 | 277 | 267 | 51 | 41 | 0.169 |
| 19 | 252 | 246 | 114 | 108 | 0.446 |
| 20 | 277 | 286 | 116 | 125 | 0.428 |
| 21 | 296 | 287 | 122 | 113 | 0.403 |
| 22 | 233 | 241 | 95 | 103 | 0.418 |
| 23 | 215 | 228 | 56 | 69 | 0.282 |
| 24 | 162 | 164 | 58 | 60 | 0.362 |
| 25 | 412 | 424 | 166 | 178 | 0.411 |
| 26 | 303 | 294 | 91 | 82 | 0.290 |
| 27 | 820 | 776 | 388 | 344 | 0.459 |
| 28 | 486 | 514 | 185 | 213 | 0.398 |
| 29 | 312 | 343 | 181 | 212 | 0.600 |
| 30 | 328 | 304 | 142 | 118 | 0.411 |
| 31 | 181 | 186 | 55 | 60 | 0.313 |
| 32 | 292 | 287 | 70 | 65 | 0.233 |
| 33 | 528 | 486 | 145 | 103 | 0.245 |
| 34 | 88 | 90 | 9 | 11 | 0.112 |
| 35 | 73 | 60 | 29 | 16 | 0.338 |
| 36 | 180 | 181 | 53 | 54 | 0.296 |
| 37 | 62 | 63 | 58 | 59 | 0.936 |
| 38 | 38 | 38 | 4 | 4 | 0.105 |
| 39 | 183 | 48 | 152 | 17 | 0.732 |
| 40 | 251 | 185 | 113 | 47 | 0.367 |
| 41 | 84 | 79 | 23 | 18 | 0.252 |
| Appendix A | 77 | 75 | 5 | 3 | 0.053 |
| Appendix B | 48 | 43 | 11 | 6 | 0.187 |
| Appendix C | 134 | 131 | 5 | 2 | 0.026 |
| Appendix D | 194 | 165 | 83 | 54 | 0.382 |
| Appendix E | 249 | 243 | 143 | 137 | 0.569 |
| Appendix F | 53 | 40 | 35 | 22 | 0.613 |
| Appendix G | 78 | 80 | 6 | 8 | 0.089 |
| Appendix H | 112 | 112 | 9 | 9 | 0.080 |
| Appendix I | 319 | 319 | 13 | 13 | 0.041 |

## Lead note: word-level churn (wrap-insensitive companion, `planning/tools/word_churn.py`)

Line churn counts a re-wrapped paragraph as rewritten, and R4 opened with a de-duplication pass (230 cuts, −52 KB)
that re-wrapped many paragraphs. Word-level churn removes that effect. The registered verdict above is unchanged.

| Round | Line churn | Word churn | Worst section (words) | Sections < 0.15 (words) |
|---|---:|---:|---|---:|
| R2 → R3 | 0.266 | 0.151 | §25 0.41 | 33 of 52 |
| R3 → R4 | 0.378 | 0.249 | §0 0.77 (generated indexes) | 16 of 52 |

Sections at ≥ 0.40 by words in R4: §0 (compact generated indexes), §2 (bets and gate arithmetic), §3 (journeys),
§10, §11, §29 (agent surface), §39 (generated OPEN index) and App. F. Reading: R4 changed more content than R3 did,
so the plan has not converged on either metric. Most of the change is correctness and self-containment work aimed
at defects the R3 probe found, not new architecture; the R4 validation probe will say whether it bought
buildability.
