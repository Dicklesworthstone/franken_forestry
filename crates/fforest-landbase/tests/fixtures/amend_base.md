# `amend_base` Reference Fixture (`BD-140`)

Hand-authored synthetic `2 × 2`-cell single-tile `(0, 0)` `FMT-LB-1` fixture built deterministically
via `tests/common/amend_base.rs`:

- CRS `EPSG:5070`, `NAVD88` (`m`), `cell_m = 30` (9,000,000 cm² per cell, 36,000,000 cm² total),
  `tile_cells = 16`, `tolerances = [10, 5, 100, 250]`, `horizon_start = 2026-01-01T00:00:00Z`.
- Admitted inputs (stage-1 `admit` receipt with `source_role:` tags):
  - `src_stand` (`0x11 * 32`, role `stand`, vintage `2024 / v1`)
  - `src_dem` (`0x22 * 32`, role `dem`, vintage `2024 / v1`)
- Stands and cells:
  - `S1` at `(0, 0)`, also covered by Parcel `P1` (`slots[1] = 1`, for `RefineFace` parcel-boundary test)
  - `S2` at `(0, 1)`
  - `S3` at `(1, 0)` with one pre-horizon `LcmsFastLossInferred` opening (`ExactFaces`, `2020-01-01T00:00:00Z`, `ev_lcms = 0xA1 * 32`)
  - `S4` at `(1, 1)` holding planted split-target face `F7 = FaceId(tile=(0,0), row=1, col=1, idx=0)`
- Stage-8 `openings` receipt tags:
  - `opening_lcms`: `ev_lcms` (`0xA1 * 32`), `ev_lcms_new` (`0xA3 * 32`)
  - `opening_landfire`: `ev_landfire` (`0xA2 * 32`)
  - `opening_owner`: `ev_owner_1` (`0xB1 * 32`), `ev_owner_3` (`0xB3 * 32`)
  - `opening_harvest_notice`: `ev_notice_2` (`0xB2 * 32`)
- Golden 4-op sequence (`golden_ops()`):
  1. `AddOpening(S4, LcmsFastLossInferred, ev_lcms_new)`
  2. `ReclassifyOpening(S4, VerifiedPartialCut, ev_owner_1)`
  3. `ReclassifyOpening(S4, VerifiedClearcut, ev_notice_2)`
  4. `MergeStands([S1, S2])`
