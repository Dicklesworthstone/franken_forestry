# OPEN-UNIT-2 — US survey foot versus international foot in legacy sources

- **item_id:** `OPEN-UNIT-2`
- **owner:** `§33`
- **deadline:** `M0`
- **deciding_evidence:** Owner (`§33`) ruling supplying a pinned factor and source distinguishing US survey foot from international foot (2 ppm; R1:423–424) in legacy sources. None supplied at M0.
- **fail_closed_default:** An undeclared foot is refused with `FFOREST-REF-107` (`UndeclaredUnitOrBasis`, exit 3).
- **outcome:** `default governs (not decided)`

## Ruling status (B3D-WP-01a-29)

default kept, owner §33.

1. **No US survey foot row registered:** `registries/units.toml` registers only the international foot (`MeasUnit(6)`, `si = "381/1250"` m, `ft-to-m = 381/1250`). No US survey foot `[[unit]]` or `[[constant]]` row exists (checked by `units::unit_registry::tests::constant_ids_are_slugs_and_no_k_ba` and `units::logrule::tests::decision_entry_agrees`).
2. **Undeclared foot refusal:** Any imported length whose foot basis is undeclared stays `UNREGISTERED` and refuses `FFOREST-REF-107` (`UndeclaredUnitOrBasis`, exit 3), verified by `units::import::tests::undeclared_foot_refuses_107` (`BD-033`).
3. **Legacy source declaration:** A legacy source declares its foot explicitly through its `§33` dialect's unit identifier; only the international foot exists at M0. Adding a US survey foot row later requires an owner `§33` decision supplying the pinned exact factor and source, after which `BD-033`'s registry format admits the `[[unit]]` and `[[constant]]` rows and `units::constants::tests::survey_foot_distinct` is enabled.
