//! Test-only embedded bytes of the committed pinned seed-v1 corpus, twin corpus,
//! and registries (zero `std::fs` in K0; passes `xtask check-caps` cleanly).

use std::collections::BTreeMap;

pub const CARDPIN_JSON: &[u8] = include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/cardpin.json");
pub const CARD_CONVENTIONS_TOML: &[u8] = include_bytes!("../../../../registries/card_conventions.toml");
pub const UPSTREAM_ASKS_TOML: &[u8] = include_bytes!("../../../../registries/upstream_asks.toml");
pub const UNITS_TOML: &[u8] = include_bytes!("../../../../registries/units.toml");
pub const CORE_CONTRACT_MD: &str = include_str!("../../../fforest-core/CONTRACT.md");

pub const PINNED_FILES: &[(&str, &[u8])] = &[
    ("data/matdb/seed-v1/ash-white-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/ash-white-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/ash-white-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/ash-white-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/baldcypress-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/baldcypress-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/baldcypress-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/baldcypress-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/balsa-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/balsa-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/balsa-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/balsa-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/basswood-american-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/basswood-american-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/basswood-american-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/basswood-american-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/birch-yellow-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/birch-yellow-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/birch-yellow-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/birch-yellow-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/cedar-northern-white-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/cedar-northern-white-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/cedar-northern-white-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/cedar-northern-white-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/cedar-western-red-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/cedar-western-red-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/cedar-western-red-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/cedar-western-red-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/cherry-black-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/cherry-black-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/cherry-black-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/cherry-black-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/cottonwood-eastern-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/cottonwood-eastern-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/cottonwood-eastern-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/cottonwood-eastern-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/douglas-fir-coast-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/douglas-fir-coast-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/douglas-fir-coast-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/douglas-fir-coast-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/fir-subalpine-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/fir-subalpine-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/fir-subalpine-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/fir-subalpine-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/hemlock-western-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/hemlock-western-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/hemlock-western-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/hemlock-western-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/larch-western-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/larch-western-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/larch-western-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/larch-western-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/mahogany-african-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/mahogany-african-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/mahogany-african-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/mahogany-african-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/mahogany-honduras-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/mahogany-honduras-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/mahogany-honduras-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/mahogany-honduras-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/maple-red-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/maple-red-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/maple-red-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/maple-red-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/maple-sugar-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/maple-sugar-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/maple-sugar-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/maple-sugar-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/oak-northern-red-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/oak-northern-red-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/oak-northern-red-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/oak-northern-red-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/oak-white-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/oak-white-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/oak-white-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/oak-white-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/pine-loblolly-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-loblolly-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/pine-loblolly-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-loblolly-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/pine-longleaf-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-longleaf-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/pine-longleaf-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-longleaf-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/pine-ponderosa-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-ponderosa-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/pine-ponderosa-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-ponderosa-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/pine-slash-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-slash-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/pine-slash-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-slash-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/pine-sugar-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-sugar-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/pine-sugar-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/pine-sugar-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/redwood-old-growth-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/redwood-old-growth-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/redwood-old-growth-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/redwood-old-growth-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/rosewood-brazilian-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/rosewood-brazilian-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/rosewood-brazilian-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/rosewood-brazilian-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/rosewood-indian-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/rosewood-indian-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/rosewood-indian-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/rosewood-indian-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/sapele-fpl-gtr190/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/sapele-fpl-gtr190/manifest.tsv")),
    ("data/matdb/seed-v1/sapele-fpl-gtr190/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/sapele-fpl-gtr190/properties.tsv")),
    ("data/matdb/seed-v1/spruce-engelmann-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/spruce-engelmann-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/spruce-engelmann-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/spruce-engelmann-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/spruce-sitka-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/spruce-sitka-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/stick-hickory-shagbark-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/stick-hickory-shagbark-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/stick-hickory-shagbark-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/stick-hickory-shagbark-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/sweetgum-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/sweetgum-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/sweetgum-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/sweetgum-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/teak-fpl-gtr190/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/teak-fpl-gtr190/manifest.tsv")),
    ("data/matdb/seed-v1/teak-fpl-gtr190/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/teak-fpl-gtr190/properties.tsv")),
    ("data/matdb/seed-v1/walnut-black-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/walnut-black-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/walnut-black-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/walnut-black-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/wood-emc-hailwood-horrobin-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/wood-emc-hailwood-horrobin-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/wood-emc-hailwood-horrobin-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/wood-emc-hailwood-horrobin-fpl-gtr282/properties.tsv")),
    ("data/matdb/seed-v1/yellow-poplar-fpl-gtr282/manifest.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/yellow-poplar-fpl-gtr282/manifest.tsv")),
    ("data/matdb/seed-v1/yellow-poplar-fpl-gtr282/properties.tsv", include_bytes!("../../../../corpus/fsim-seed-v1/f2cc89fb856c8a187c5ff93f786ab399ffb9fa87/data/matdb/seed-v1/yellow-poplar-fpl-gtr282/properties.tsv")),
];

pub type TwinPackBytes = (&'static str, &'static [u8], &'static [u8]);

pub const TWIN_PACKS: &[TwinPackBytes] = &[
    ("douglas-fir-coast-fpl-gtr282-twin", include_bytes!("../../../../corpus/twins/douglas-fir-coast-fpl-gtr282-twin/manifest.tsv"), include_bytes!("../../../../corpus/twins/douglas-fir-coast-fpl-gtr282-twin/properties.tsv")),
    ("hemlock-western-fpl-gtr282-twin", include_bytes!("../../../../corpus/twins/hemlock-western-fpl-gtr282-twin/manifest.tsv"), include_bytes!("../../../../corpus/twins/hemlock-western-fpl-gtr282-twin/properties.tsv")),
    ("pine-loblolly-fpl-gtr282-twin", include_bytes!("../../../../corpus/twins/pine-loblolly-fpl-gtr282-twin/manifest.tsv"), include_bytes!("../../../../corpus/twins/pine-loblolly-fpl-gtr282-twin/properties.tsv")),
];

pub fn pinned_file_map() -> BTreeMap<String, Vec<u8>> {
    PINNED_FILES
        .iter()
        .map(|(p, b)| ((*p).to_owned(), (*b).to_vec()))
        .collect()
}
