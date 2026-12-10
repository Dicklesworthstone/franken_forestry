# fforest-growth::cards contract

Status: implemented (M0 wood-property cards BD-449/460/451/450/821; partial BD-150/151/171 FS-1 response-card application, `FMT-ELICIT-1`, human-only `ElicitationRecord`, interaction rules, and `BET-REG-1` validator). Version: `0.1.0`. Determinism: `BitwisePortable` (L-02 `fforest-core::lift::det::pow` for Eq. 5-3 and Reineke SDI; pure IEEE-754 arithmetic for Eq. 4-5, Eq. 4-9, and response-card interpolation/interactions; canonical P-8 JSON outputs).

## Purpose, layer, closure and unlock

Boundary module of `fforest-growth` (§31.6) owning the §32.5 `material-tsv-v1` card reader, typed SG/moisture basis mapping, downstream twin lookup (`INV-CARD-1`), wood-moisture law analogues (`Eq. 4-5`, `Eq. 4-9`, `Eq. 5-3`, `LawCompleteness`), `FMT-ASK-1` upstream-ask decoder, and the four M0 read-only substrate verb leaves. Layer: K0 once split (`fforest-cards`, §31.5); inside `fforest-growth` (K1) until M2 (§31.5). Imports only `fforest-core` (S0) and `std` with zero filesystem, environment, or network I/O. Closure: main. Unlocked at M0.

## Ownership and exclusions

Owns:
- `cards::reader`: `FMT-CARDPIN-1` byte verification before parse (`verify_pin_bytes`, `read_pinned`), inline §32.5 `material-tsv-v1` manifest/source parser (`parse_pack`), 10-dimension SI scaling (`MeasUnit(21..=30)`), typed basis resolution (`parse_basis`, `basis_string`, `basis_of`), B3D-WP-14-18 spatial-key guard (`538`), B3D-WP-14-43 `*_cv`/`*_sd` and integer-selector checks, B3D-WP-14-61 `EvidenceClass` classification, and `corpus_p8_digest`.
- `cards::twins`: `upstream_card` (`537` guard preventing silent twin substitution), `twin_card`, `twin_for_species`, and `verify_published_capture_match` (`FMT-ORACLE-1` second-principal check).
- `cards::law`: `WoodEquation`, `LawCompleteness`, `law_completeness`, `emc_eq4_5`, `shrinkage_eq4_9`, `property_eq5_3`, and `moisture_adjusted_property`.
- `cards::asks`: std `FMT-ASK-1` decoder/encoder (`decode_asks_toml`, `encode_asks_canonical`) and `ask_list`.
- `cards::verbs`: pure P-8 JSON leaves `card_show`, `card_explain`, and `card_verify`.
- `cards::growth`, `cards::response`, `cards::elicit` (partial `BD-150`, `BD-151`, `BD-171`): §14.4 `ResponseCard`/`GrowthValidity` DTOs, `ResponseCardEnvelope` (`GrowthCard` P-8 v1 `CardRef` verification), `applicable_card` (`FFOREST-REF-143`/`109`), `WorldKind::Sim`-only `Assumed` cards, `B3D-WP-05a-11` cohort-age/Reineke-SDI helpers, `B3D-LEAD-21e` planting-density dose summing, `ResponseTarget` no-double-counting thinning semantics, `InteractionRule` composition without silent multiplication, `FMT-ELICIT-1` (`registries/elicitation_protocols.toml`) reader, human-only `ElicitationRecord` upgrade (`Principal::Agent` refused `143` keeping quarantined `Assertion`), trial-vs-elicited lineage separation (`709`), and `BET-REG-1` P-8 decision-log evaluation.

Excludes: filesystem I/O (owned by `xtask cards` in layer T and `fforest-cli::handlers::substrate` in layer U), git subprocesses, cache edits, upstream pushes, `constitutive-v1` compilation, pack-v9 features, and spatial data storage (owned by Landbase/Claims).

## Public types and formats

- Formats consumed: `FMT-CARDPIN-1` (`fforest-core::assurance::{CardPin, CardPinFile}`), `material-tsv-v1` (`frankensim.matdb-manifest.v1`/`.v3`, `frankensim.matdb-source.v1`), `FMT-CARDCONV-1` (`registries/card_conventions.toml`), `FMT-ASK-1` (`registries/upstream_asks.toml`), `FMT-ELICIT-1` (`registries/elicitation_protocols.toml`), `FMT-GATEREC-1` (`fforest-core::assurance::GateMeasurementRecord`), `FMT-ORACLE-1` (`fforest-core::assurance::OracleCaptureRecord`).
- Public types: `SpeciesId`, `PackSource`, `CardSource`, `CardBasis`, `CardColour`, `MaterialQty`, `CardValue`, `CardUncertainty`, `CardConvention`, `ObservationRow`, `CardClaim`, `Pack`, `CardCorpus`, `CardRefusalDetail`, `TempCelsius`, `RelativeHumidity`, `DryMoisturePct`, `PropertyValue`, `WoodEquation`, `LawCompleteness`, `AskRow`, `TreatmentKind`, `GrowthValidity`, `ReleaseSupport`, `StandMetrics`, `BoxEdge`, `ResponseTarget`, `InteractionRule`, `StandResponseMetric`, `StandLevelResponse`, `ResponseForm`, `ResponseCard`, `ResponseCardEnvelope`, `ResponseCardEntry`, `CardSet`, `StandFacts`, `CardChoice`, `ResponseInput`, `WoodQualityEffect`, `ActiveCardApplication`, `ResolvedInteraction`, `CombinedResponse`, `SpeciesGroupDef`, `PlantingEntry`, `CohortOrigin`, `CohortSummary`, `ElicitationProtocol`, `ElicitationRecord`, `CardLineage`, `UpgradedResponseCard`, `BetReg1SourceRow`, `BetReg1Status`, `BetReg1Outcome`, `BetReg1DecisionEntry`.
- Public entry points: `verify_pin_bytes`, `read_pinned`, `parse_pack`, `parse_basis`, `basis_string`, `basis_of`, `parse_ref_539_detail`, `corpus_p8_digest`, `upstream_card`, `twin_card`, `twin_for_species`, `verify_published_capture_match`, `law_completeness`, `emc_eq4_5`, `shrinkage_eq4_9`, `property_eq5_3`, `moisture_adjusted_property`, `decode_asks_toml`, `encode_asks_canonical`, `ask_list`, `card_show`, `card_explain`, `card_verify`, `decode_protocols_toml`, `encode_protocols_canonical`, `upgrade_card`, `attempt_upgrade_or_quarantine`, `validate_card_lineage`, `evaluate_bet_reg_1`, `applicable_card`, `apply_thinning_response`, `combine_responses`, `eval_response_input`, `eval_multiplier_path`, `eval_band_point`, `resolve_planting_doses`, `stand_age_from_cohorts`, `reineke_sdi`.

## Invariants and guards

- `INV-CARD-1`: `verify_pin_bytes` checks every pinned file's `derive_key("FMT-CARDPIN-1/file")` digest and exact cache membership before parsing (`530`); `upstream_card` never silently substitutes a downstream twin (`537`); `twin_of` rows are accepted only under `PackSource::Downstream` (`539` in upstream bundles).
- `INV-CARD-2`: Every consumed SG and moisture property/axis resolves an explicit `CardBasis` via basis-named property, `moisture-dry-mass` kind, or cited `FMT-CARDCONV-1` row (`531` otherwise); non-canonical ratios refuse `218`.
- `INV-CARD-3`: Law analogues run only on complete cards (`LawCompleteness`, `532`), require dry-basis moisture (`531`), enforce positive parameter domains (`532`), and intersect admitted validity boxes with equation domains (`533`).
- `INV-REG-5` / `ADR-REG-04` / `INV-GROW-10` / `INV-GROW-16`: Any treatment lacking an in-box, stand-type-matching, world-eligible card refuses `143`; `Assumed` cards apply in `WorldKind::Sim` only with `contrasts_indeterminate = true`; `Assertion` drafts never apply; neutral responses (`1.0` / `0.0`) short-circuit bit-identically; `TotalEffect` vs `ResidualOverReference` prevents thinning double-counting; multi-treatment composition never silently multiplies; human-only `ElicitationRecord` upgrades require `>= min_experts` distinct `Principal::Human` experts excluding the elicitor; FVS outputs as card sources refuse `709`; zero price or LEV types appear in `cards`.
- Parser safety caps: 1 MiB manifest/line, 64 MiB source, 256 MiB bundle, 256 sources, 200k rows, `10^6` knots, 128 B IDs; grammar (`539`) checked before normalised 22-key spatial refusal (`538`).

## Refusals

- `FFOREST-REF-109` (exit 3): dose unit or `Some`/`None` mismatch against a response card's declared dose unit (`B3D-WP-05a-03`).
- `FFOREST-REF-110` (exit 2): unknown property/law argument in card verb leaves.
- `FFOREST-REF-143` (exit 3): no applicable response card for stand type, validity box, climate, target capability, or `WorldKind`; or `Principal::Agent` / non-Human elicitation attempt (`ADR-REG-04`, `INV-REG-5`).
- `FFOREST-REF-218` (exit 8): non-canonical basis ratio string, malformed/duplicate `FMT-ASK-1` or `FMT-ELICIT-1` row, `CardRef` mismatch, stand-level metric pairing mismatch, invalid elicitation record, `FMT-GATEREC-1` digest mismatch, or failed `FMT-ORACLE-1` capture match.
- `FFOREST-REF-527` (exit 8): `FMT-CARDCONV-1`, `FMT-ASK-1`, or `FMT-ELICIT-1` input outside the §30.6 TOML subset.
- `FFOREST-REF-529` (exit 8): abbreviated or tag-only `--pin <rev>` in `card_verify`.
- `FFOREST-REF-530` (exit 6): pin manifest mismatch, missing/unlisted cached file, or `FMT-CARDPIN-1/file` BLAKE3 mismatch.
- `FFOREST-REF-531` (exit 3): consumed SG or moisture property/axis without an explicit basis or convention row.
- `FFOREST-REF-532` (exit 3): missing required claim or invalid parameter domain for Eq. 4-5 / 4-9 / 5-3 (names sorted missing claims and twin id when present).
- `FFOREST-REF-533` (exit 3): law query outside admitted validity box ∩ equation domain (names nearest in-box point).
- `FFOREST-REF-537` (exit 6): upstream card not landed at the pin (names labelled twin id when present, or `none`).
- `FFOREST-REF-538` (exit 3): exact match of a normalised property, axis, or manifest `src`/`dst` key against the 22 forbidden spatial keys.
- `FFOREST-REF-539` (exit 8): malformed `material-tsv-v1` row, cap violation, bad decimal/unit/dimension/uncertainty/selector, or invalid `twin_of` (`(pack, path, line, field)`).
- `FFOREST-REF-709` (exit 3): FVS output offered as a response-card source outside testpit.

## No claims

Does not assert that downstream twins are upstream-landed packs, that a `Drafted` ask has landed, that a single convention row certifies other species packs, that `GATE-CARD-01a` has passed while `FF-SIM-00` remains `Unverified` (P-10), or that any FS-1 treatment has trial-calibrated response cards before the month-3 growth-maintainer `BET-REG-1` source table is filed (`BD-171` remains open).

## Stack, lifts and analogues

- Stack: std + `fforest-core` (S0) only; zero external crates; zero `fs-matdb` / `fs-material` link (ADR-FSIM-02).
- Lifts: `fforest-core::lift::det::pow` (L-02) for Eq. 5-3; `fforest-core::lift::hash` (L-01) via `Digest32::derive`.
- Analogues: Eq. 4-5 (Hailwood–Horrobin EMC), Eq. 4-9 (shrinkage below fibre saturation), and Eq. 5-3 (property moisture adjustment) are pure forestry analogues over pinned cards, paired against `fs-material` by M2 `GATE-CARD-01b`.

## Verbs and gates

- M0 verbs (`registries/verbs.toml`, BD-821): `fforest substrate card show`, `fforest substrate card explain`, `fforest substrate card verify`, `fforest substrate ask list`.
- Gates & probes: `GATE-CARD-01a` (M0 offline pin/reader/law gate, BD-453), `GATE-CARD-01b` (M2 worker parity, BD-906), `GATE-PARITY-01` (registry/CLI parity), `cargo test -p fforest-growth --lib cards::tests::` + `--test bd171_response_cards`, and `e2e/wp05_cards.sh` (`cards_probe`). Live month-3 `BET-REG-1` decision-log filing (`docs/delivery/decisions/<date>-bet-reg-1.json`) remains open pending growth-maintainer Week-1 RDA mirror sources.

## Split or retirement

At M2 this boundary becomes `fforest-cards` (K0, BD-781, ADR-GROW-06); move this contract and its tests/goldens with it. `corpus_p8_digest` and law goldens must remain byte-identical across the move.
