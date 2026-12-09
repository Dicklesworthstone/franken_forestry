# `view_min` Reference Conformance Fixture (`BD-132`)

Hand-authored synthetic `FMT-LB-1` fixture exercising every `LandbaseView` method, reference
consumer read path (`growth`, `regime`, `scheduler`, `woodflow`, `hazard`), `SupportAtoms`,
`AmendmentProof`, `area_gis_claim`, `LandbaseSummary`, and `LandbaseRow`.

## Grid and manifest
- CRS: `EPSG:5070`, vertical ref: `NAVD88` (`m`), `cell_m = 30` (9,000,000 cm² per cell),
  `tile_cells = 16`, single tile `(0, 0)`, convergence `0`, `slope_err_permille = 10`,
  `tolerances = [10, 5, 100, 250]`, `horizon_start = 2026-01-01T00:00:00Z`.
- One admitted source input (`vintage = 2025 / v1`) and one transform digest (`0xA5 * 32`).
- Built identically under either `Producer::FforestGeo` (`Derived`) or `Producer::ExternalOracle`
  (`Transferred { aoa = derive_key("FMT-LB-1/aoa", id) }`) for metamorphic `view_producer_blind`.

## Stands and cells (5 cells = 45,000,000 cm²)
- `S1` (cell `(0,0)` split into `idx=0` 4,000,000 cm² + `idx=1` 5,000,000 cm², total 9,000,000 cm²):
  - Terrain: `slope_permille = 200`, `aspect_ddeg = 900`, `elev_dm = 1000` (clear `Ground`).
  - Eco unit: `232Fb` (admitted in `eco_crosswalk_syn.toml` -> `SYN-ECO-A`).
  - Adjacency: shares 30,000 mm edge with `S2` (`bearing_ddeg = Some(900)`).
  - Openings:
    1. `VerifiedClearcut` at `2011-01-01T00:00:00Z`, `ExactFaces` over `(0,0,0)` (4,000,000 cm²).
    2. `LcmsFastLossInferred` with `opened_at = Unknown(Unrecorded)`, `ConservativeEnvelope` over
       `(0,0,0)` + `(0,0,1)` (`area_slack_cm2 = 50_000`, envelope atom area = 9,000,000 cm²).
- `S2` (cell `(0,1)`, 9,000,000 cm²):
  - Terrain: `slope_permille = 345`, `aspect_ddeg = 0` (`|345 - 350| = 5 <= 10` -> `Indeterminate`
    straddle in Sim!).
  - Eco unit: `221Ja` (no crosswalk row -> Sim default `SYN-ECO-Z` `Assumed`, Real
    `Unknown(NoCrosswalkRow)`).
  - Adjacency: shares 30,000 mm edge with `S1` (reverse bearing `2700`).
- `S_ISO` (cell `(0,2)`, 9,000,000 cm²):
  - Known-empty adjacency (`knownness.topology = Is(())`, zero rows -> `Is(vec![])`).
  - Terrain: `slope_permille = 150`, `aspect_ddeg = 1800` (`Ground`).
- `S_UNK` (cell `(0,3)`, 9,000,000 cm²):
  - Unknown terrain, openings, and topology (`knownness = Unknown(NoEvidence)` across all three).
- `S_STEEP` (cell `(0,4)`, 9,000,000 cm²):
  - Terrain: `slope_permille = 600`, `aspect_ddeg = 2700` (`CableCandidate`).
- `EXT-000001` (slot 5 on cell `(0,1)` `idx=0`): off-property `ExternalOpening` with `area = 4.5e6`
  (`m²`, scale 4), `ExactFaces`, `opened_at = Unknown(Unrecorded)`, `LcmsFastLossInferred`, zero
  owner/parcel identity.

## Harvest units
- `UnitId(0)`: `[S1]` (default `SingleStand`, 9,000,000 cm²).
- `UnitId(1)`: `[S1, S_STEEP]`? No, partition requires disjoint stands:
  - `UnitId(0)`: `[S1]` (`SingleStand`, 9,000,000 cm²).
  - `UnitId(1)`: `[S2]` (`SingleStand`, 9,000,000 cm²).
  - `UnitId(2)`: `[S_ISO, S_STEEP]` (`OwnerLayer`, 18,000,000 cm², union slopes `{150, 600}` ->
    `p90 = 600`, `CableCandidate`).
  - `UnitId(3)`: `[S_UNK]` (`SingleStand`, 9,000,000 cm², `harvest_unit_class = Unknown`).

## Network and routes
- Nodes `N0` (access for `UnitId(0)`), `N1` (`MarketAttach` for `MILL-1`), `N_UNATT` (unattached
  `MILL-2`).
- Edge `E1`: `N0 -> N1`, `12_000_000` mm (`12_000.000` m, scale 3), `Paved`, `GeodesicEllipsoid`,
  open months 1..=6 (`SeasonMask(0x003F)`).
- Route for `(UnitId(0), MILL-1)`:
  - months 1..=6: `RouteRead::Claim` (`distance = 12_000.000 m`, `class_mix = [(Paved, 12_000.000 m)]`).
  - months 7..=12: `RouteRead::Gap` (`reason = RouteGapReason::Closed`).
- Route for `(UnitId(0), MILL-2)`: months 1..=12 `RouteRead::Gap` (`reason = Unattached`).
- Companion no-network variant drops all network tables and stage 9 so `route(..)` reads `Unknown`.
