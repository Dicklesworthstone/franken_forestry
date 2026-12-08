# `lb_unknown_min` synthetic fixture (`BD-123`, `INV-LB-7`)

Hand-specified single-tile `FMT-LB-1` fixture built in `tests/unknown.rs` and `examples/unknown_probe.rs`,
sealed with `fforest_landbase::encode`, and loaded through `fforest_landbase::load`:

- Grid: `EPSG:5070`, `cell_m = 30` (1 full cell = `9,000,000` cm²), `tile_cells = 4`, single tile `(0, 0)`.
- Manifest defaults: `terrain_subgrid_m = None`, `metric.slope_err_permille = 0`, `tolerances = [10, 5, 100, 250]`,
  `horizon_start = 2026-01-01T00:00:00Z` (`1,767,225,600,000,000` µs).
- Stands (one full cell = `9,000,000` cm² each; all other grid cells are no-data):
  - `S1` at `(0, 0)`: all three layers known; `Dem30` `p90 = 320`‰ (`Ground`); adjacent to `S2` (shared edge 30,000 mm, bearing 900 ddeg); `openings_known_from = 1984-01-01T00:00:00Z` (`441,763,200,000,000` µs); one `VerifiedClearcut` opened `2010-06-01T00:00:00Z` (`1,275,350,400,000,000` µs).
  - `S2` at `(0, 1)`: all three layers known; `Dem30` `p90 = 520`‰ (`CableCandidate`); adjacent to `S1`; openings known-empty from `1984-01-01T00:00:00Z`.
  - `S3` at `(2, 0)`: `terrain`, `openings`, and `topology` all `Unknown(NoEvidence)`.
  - `S4` at `(3, 3)`: all three layers known; `Dem30` `p90 = 0`‰ (flat ground, known, `Ground`); topology known-empty (zero adjacency rows; neighbouring cells `(2, 2)`, `(2, 3)`, `(3, 2)` are no-data); openings known-empty.
  - `S5` at `(1, 3)`: all three layers known; `Dem30` `p90 = 200`‰ (`Ground`); topology known-empty; one `VerifiedClearcut` whose `opened_at = Unknown(Unrecorded)`.
- MVC-0 `openings_known_from` reference constant (`B3D-WP-04-113`): `1985-01-01T00:00:00Z` (`473,385,600,000,000` µs).
- Expected `unknown_counts()`: `(UnknownTally { terrain: 1, openings: 1, topology: 1 }, 1)`.
