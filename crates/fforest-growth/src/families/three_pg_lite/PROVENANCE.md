# Provenance — `fforest-growth::families::three_pg_lite` (`BD-170`)

- **Author:** Antigravity agent (for `jemanuel` / `franken_forestry`, clean-room implementation)
- **Clean-room attestation:** **no r3PG code read or copied.** `r3PG` is GPL-2/GPL-3 (App. F.1,
  E283: Oracle or T3 subprocess/IPC only, never linked; excluded from all workspace closures).
  Because this module is an independent clean-room implementation from published mathematical
  equations and plan specifications, it carries no `registries/lifts.toml` row (`B3D-WP-05a-28`).
- **Sources used:**
  1. `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` §14.3 (`ADR-GROW-02`, `H-B2-D`), §14.4
     (`3-PG-lite (clean room; Landsberg–Waring lineage [U])`, `GrowthModel::climate_multiplier`,
     `DdsChain`), §14.5 (`INV-GROW-10`, `G-HCAL`, `G-LINEAGE`, `G-VBOX`), §14.6
     (`FFOREST-REF-700`), §14.9 (`OPEN-GROW-3`), and App. F.1 (`E283`).
  2. Landsberg, J. J., and R. H. Waring (1997). *A generalised model of forest productivity using
     simplified concepts of radiation-use efficiency, carbon balance and partitioning.* Forest
     Ecology and Management 95(3): 209–228 (`[U]`, published mathematical description of the
     Landsberg–Waring physiological modifiers).
  3. Sands, P. J., and J. J. Landsberg (2002). *Parameterisation of 3-PG for plantation grown
     Eucalyptus globulus.* Forest Ecology and Management 163(1–3): 273–292 (`[U]`, published
     temperature response $f_T$ and soil-water response $f_\theta$ equations).
  4. Lead decisions `B3D-WP-05a-28`, `B3D-WP-05a-37`, `B3D-WP-05a-38`, `B3D-WP-05a-39`,
     `B3D-WP-05a-109`, and `B3D-WP-05a-117` (recorded in bead `ff-bd-170-vwe6` / `BD-170`).
- **Determinism:** `BitwisePortable` — all non-rational powers route exclusively through
  `fforest_core::lift::det::pow` (lift `L-02`); no platform `exp`, `ln`, or `pow` calls occur.
- **Claim limits:** Calibration parameters remain unset (`m = 1.0`) until sourced by the growth
  maintainer (`OPEN-GROW-3`). Assumed parameter cards load only in `WorldKind::Sim` worlds with
  `EvidenceClass::Assumed` and `DataLineage::None`.
