# OPEN-UNIT-1 — Pinned log-rule tables (Doyle, Scribner Decimal C, International ¼-inch)

- **item_id:** `OPEN-UNIT-1`
- **owner:** `§33`
- **deadline:** `M0`
- **deciding_evidence:** Owner (`§33`) pinned log-rule tables for `doyle`, `scribner-decimal-c`, and `international-quarter-inch`, recording for each pinned family the source locator, `[[rule_edition]].id`, SHA-256 of the mirrored table bytes (computed via `fforest_core::sha256`), the published diameter/length domain and steps, and the `[[merch_spec]]` `limits`/`deductions` string grammar. None supplied at M0.
- **fail_closed_default:** Import labelled log scale without rendering or mapping it (no renderer; board feet enter only as imported claims with a declared rule). Actual lumber conversion is independent.
- **outcome:** `default governs (not decided)`

## Branch in force: Branch B (fail-closed default)

Owner `§33` has not pinned any log-rule table as of M0 (`§39.1`: nothing is decided by silence; the default governs until the owner rules).

1. **Registry state (`registries/units.toml`, FMT-UNITS-1, B3D-WP-01a-28):** No `[[rule_edition]]` row carries a `sha256` pin. Any `[[rule_edition]]` rows added for labelled imports remain label-only (no `sha256`), and their `[[merch_spec]]` `limits` and `deductions` arrays stay empty.
2. **Renderer refusal (`fforest-core::units::logrule`):** `renderer_status` returns `RendererStatus::Unpinned` for every edition in the embedded registry. Every call to `logrule::render` refuses `FFOREST-REF-109` (`UnregisteredConversion`, exit 3), naming the edition and family in `where_`, stating the `OPEN-UNIT-1` default in `fix_hint`, and carrying the registered `units cards` repair command template. No arithmetic is attempted.
3. **App. D.11 Doyle formula (B3D-WP-01a-33):** `BF = (D − 4)²·L/16` is a cross-check only, never a renderer known answer, unless `OPEN-UNIT-1` pins it as the table. It is not reachable through `logrule::render`.
4. **Recovery mappings (`fforest-claim::claim::map`, B3D-WP-01b-32):** Every log-scale recovery mapping from a `LogScaleBoardFeet` claim to a physical quantity (solid volume, green tons, ovendry tons, or lumber BF) refuses `FFOREST-REF-109` (exit 3), whether no card is registered or a recovery card exists on an unpinned rule edition.
5. **Actual lumber conversion independence:** `LumberBoardFeet::actual` → `SolidVolume` (`144 in³ = 0.002359737216 m³` per BF; `18435447/7812500000`) is unaffected by `OPEN-UNIT-1`.

## BET-UNIT-1 input rule (B3D-WP-01a-34)

Under the `OPEN-UNIT-1` default, `BET-UNIT-1` scales FS-1 sales by Doyle-labelled Contract scale values that the FS-1 sale terms supply as imported `LogScaleBoardFeet` under a label-only rule edition, never rendered from log dimensions; the typed path maps Doyle to weight only through a registered recovery card, or refuses 109; and the BET record states that no renderer was used. No bead runs `BET-UNIT-1`; the lead assigns its M2 owner.

## Branch A activation contract (future owner ruling)

A family moves to Branch A only when owner `§33` supplies a pinned source locator, `[[rule_edition]].id`, mirrored table bytes with `sha256` matching `fforest_core::sha256::sha256`, the published `(D, L)` domain (with out-of-domain logs refusing `FFOREST-REF-210` at `domain.small_end_diameter_in` or `domain.length_ft`), and the `[[merch_spec]]` `limits`/`deductions` string grammar (B3D-WP-01a-28, B3D-WP-01a-33). Partially pinned states are legal per edition; adding any pinned renderer requires new KAT fixtures and a re-run of `GATE-UNIT-01` arm (c) (`BD-054`).
