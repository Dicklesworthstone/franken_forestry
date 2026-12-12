//! Production from compiler witnesses measured in solid cubic feet per acre.
//! This adapter admits explicit single-species Sim inputs. The witness does
//! not preserve a species or diameter distribution within each product.

use super::UNIT_SHORT_TON;
use super::contrast::{
    ConversionContext, PhysicalCardEntry, PhysicalCurrency, PhysicalProduction, UNIT_TONNE_CARBON,
    physical_production, ref_218,
};
use crate::state::{PRODUCTS, ProductVec, StepWitness, product_index};
use fforest_core::ids::{CardRef, Digest32, RegionId};
use fforest_core::refusal::{REF_109, Refusal};
use fforest_core::time::SeasonMask;
use fforest_core::units::{
    AxisBound, AxisKey, BasisTag, CardBinding, CardBook, ConversionCard, MeasUnit, MeasurandId,
    ProductClass, QuantityKind, Ratio, UnitRegistry, check_registered,
};

/// Volume definition used by the stem geometry in the physical compiler.
pub const STEM_VOLUME_METHOD: &str = "fforest-stem-volume-v1";
const CUBIC_METRE: MeasUnit = MeasUnit(11);

#[derive(Debug, Clone, PartialEq)]
pub struct ProductionConversion {
    pub input: MeasurandId,
    pub output: MeasurandId,
    pub input_unit: MeasUnit,
    pub output_unit: MeasUnit,
    pub cubic_metres_per_cubic_foot: Ratio,
    /// Product, immutable card and full coordinate binding, in product order.
    pub cards: Vec<(ProductClass, CardRef, Digest32)>,
    pub opening: PhysicalProduction,
    pub standing: PhysicalProduction,
    pub removals: PhysicalProduction,
    pub standing_plus_removals: f64,
}

fn unsupported(reason: &str) -> Refusal {
    Refusal::at(REF_109, reason).expect("registered REF_109")
}

fn supported(
    card: &ConversionCard,
    species: &str,
    region: &RegionId,
) -> Result<ProductClass, Refusal> {
    let s = card.support();
    if s.species_group.0 != species
        || &s.region != region
        || s.mill.is_some()
        || s.season != SeasonMask::ALL_YEAR
        || s.diameter_class.is_some()
    {
        return Err(unsupported("growth.production.card_support"));
    }
    if card.from().kind != QuantityKind::Volume
        || card.from().method.0 != STEM_VOLUME_METHOD
        || card.from().bases.len() != 1
        || !card.from().bases.contains(&BasisTag::Solid)
    {
        return Err(unsupported("growth.production.stem_method"));
    }
    // apply_card checks the exact input range. Never silently drop another
    // applicability axis when the available stand facts cannot establish it.
    for (axis, bound) in card.validity().axes() {
        match (axis, bound) {
            (AxisKey::Measurand(m), AxisBound::Range { .. }) if m == card.from() => {}
            (AxisKey::Code(k), AxisBound::Codes(ids))
                if k.0 == "species" && ids.iter().any(|id| id.0 == species) => {}
            (AxisKey::Code(k), AxisBound::Codes(ids))
                if k.0 == "region" && ids.iter().any(|id| id.0 == region.0) => {}
            _ => return Err(unsupported("growth.production.validity_axis")),
        }
    }
    s.product
        .ok_or_else(|| unsupported("growth.production.unspecified_product"))
}

/// Evaluate each event separately. A table or curve applied to lifetime
/// volume generally gives a different answer from the sum of the harvests.
pub fn convert_stand_production(
    steps: &[StepWitness],
    currency: PhysicalCurrency,
    species: u16,
    region: &RegionId,
    cards: &[&ConversionCard],
    book: &dyn CardBook,
) -> Result<ProductionConversion, Refusal> {
    let output_unit = match currency {
        PhysicalCurrency::GreenTons => UNIT_SHORT_TON,
        PhysicalCurrency::BiomassCarbonStock => UNIT_TONNE_CARBON,
        _ => return Err(unsupported("growth.production.currency")),
    };
    let Some(first) = cards.first() else {
        return Err(unsupported("growth.production.no_cards"));
    };
    if cards.len() > PRODUCTS.len() {
        return Err(unsupported("growth.production.card_count"));
    }
    let registry = UnitRegistry::embedded().map_err(|_| ref_218("growth.production.registry"))?;
    let species = species.to_string();
    let mut bindings = Vec::new();
    for &card in cards {
        check_registered(book, card.id(), card)?;
        let product = supported(card, &species, region)?;
        let binding = CardBinding::new(card, CUBIC_METRE, output_unit, &registry).map_err(|e| {
            e.refusal()
                .cloned()
                .unwrap_or_else(|| unsupported("growth.production.binding"))
        })?;
        bindings.push((product, card, binding));
    }
    bindings.sort_by_key(|(p, _, _)| product_index(*p));
    let entries: Vec<_> = bindings
        .iter()
        .map(|(product, card, binding)| PhysicalCardEntry {
            product: *product,
            card,
            binding,
        })
        .collect();
    let ctx = ConversionContext {
        book,
        registry: &registry,
        input_unit: CUBIC_METRE,
        input_measurand: first.from(),
        cards: &entries,
    };
    let foot = registry
        .constant("ft-to-m")
        .ok_or_else(|| ref_218("growth.production.ft_to_m"))?
        .factor;
    let scale = foot
        .checked_mul(foot)
        .and_then(|x| x.checked_mul(foot))
        .ok_or_else(|| ref_218("growth.production.volume_scale"))?;
    let convert = |v: ProductVec| {
        physical_production(
            ProductVec(v.0.map(|x| x * scale.as_f64())),
            currency,
            Some(&ctx),
        )
    };
    let first_step = steps
        .first()
        .ok_or_else(|| ref_218("growth.production.empty"))?;
    let opening = convert(first_step.opening)?;
    let standing = convert(steps.last().expect("nonempty steps").closing)?;
    let mut removals = PhysicalProduction {
        by_product: [0.; PRODUCTS.len()],
        total: 0.,
    };
    let mut standing_plus_removals = standing.total;
    for step in steps {
        if step.removals == ProductVec::ZERO {
            continue;
        }
        let removed = convert(step.removals)?;
        removals.total += removed.total;
        standing_plus_removals += removed.total;
        for (acc, value) in removals.by_product.iter_mut().zip(removed.by_product) {
            *acc += value;
        }
    }
    if !standing_plus_removals.is_finite() {
        return Err(ref_218("growth.production.total_overflow"));
    }
    Ok(ProductionConversion {
        input: first.from().clone(),
        output: first.to().clone(),
        input_unit: CUBIC_METRE,
        output_unit,
        cubic_metres_per_cubic_foot: scale,
        cards: bindings
            .iter()
            .map(|(product, card, binding)| (*product, card.card_ref(), binding.id()))
            .collect(),
        opening,
        standing,
        removals,
        standing_plus_removals,
    })
}
