//! Simulation openings. Compile each realization and conditional list separately.
mod posterior;
use super::*;
use fforest_core::units::{BasisSet, ExactValue, UnitRegistry};
use fforest_core::{ids::RealizationIdx, time::GrowthCalendar, units::EvidenceClass};
use fforest_growth::{
    cards::GrowthValidity,
    inventory::{
        assimilate::{R1RegenConfig, regenerate_r1_from_tally},
        obs::{CruiserBias, DbhSdIn},
    },
    regen::{PlantingEvidence, SurvivalRow, SurvivalTable},
    state::{
        ListKey, PRODUCTS, PackedOrigin, ProductVec, StandMeta, StepWitness, TreeListKey,
        TreeOrigin, TreeRecord, WorldTreeSlab,
    },
};
use fforest_landbase::{AreaGis, LandbaseView, UNIT_SQUARE_METRE, UnitRef};
use fforest_market::regime::{
    AnnualGrowthRates, CompileContext, LegalityReceipt, RegimeColumn, RegimeCurrency, RegimeSpec,
    StandBeliefRef, StandCompileInput, compile_regime_columns,
};
pub(super) use posterior::project as project_posterior;
pub use posterior::{SimPosteriorPair, sim_posterior_pair, sim_posterior_value};

fn bad(why: impl std::fmt::Display) -> Failure {
    Failure::refused(218, 8, format!("invalid forest input: {why}"))
}
fn field<'a>(doc: &'a Value, k: &str) -> Result<&'a Value, Failure> {
    doc.get(k).ok_or_else(|| bad(format!("missing {k}")))
}
fn read<T: Canonical>(doc: &Value, k: &str) -> Result<T, Failure> {
    T::from_value(field(doc, k)?).map_err(|e| bad(format!("{k}: {e}")))
}
fn rows<'a>(doc: &'a Value, k: &str) -> Result<&'a [Value], Failure> {
    field(doc, k)?
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or_else(|| bad(k))
}
fn real(v: &Value, k: &str) -> Result<f32, Failure> {
    let x = read::<f64>(v, k)? as f32;
    if !x.is_finite() {
        return Err(bad(k));
    }
    Ok(x)
}
fn tree(v: &Value, year: i32) -> Result<TreeRecord, Failure> {
    let origin = match field(v, "origin")?.as_str() {
        Some("Planted") => TreeOrigin::Planted,
        Some("Natural") => TreeOrigin::Natural,
        Some("Ingrowth") => TreeOrigin::Ingrowth,
        _ => return Err(bad("origin")),
    };
    let cohort = read::<u16>(v, "cohort_year")?;
    if i32::from(cohort) > year {
        return Err(bad("future tree cohort"));
    }
    Ok(TreeRecord {
        rec_id: read(v, "rec_id")?,
        species: read(v, "species")?,
        origin: PackedOrigin::from_year(origin, cohort)?,
        dbh_in: real(v, "dbh_in")?,
        ht_ft: real(v, "ht_ft")?,
        tpa: real(v, "tpa")?,
        cr_pct: read(v, "cr_pct")?,
        defect: read(v, "defect")?,
        damage: read(v, "damage")?,
    })
}
fn survival(v: &Value, digest: Digest32) -> Result<SurvivalTable, Failure> {
    let rows = rows(v, "survival")?
        .iter()
        .map(|row| {
            Ok(SurvivalRow {
                group: read(row, "group")?,
                site_prep: read(row, "site_prep")?,
                stock: None,
                first_year_survival: read(row, "first_year_survival")?,
                stock_dbh_in: real(row, "stock_dbh_in")?,
                stock_ht_ft: real(row, "stock_ht_ft")?,
                stock_cr_pct: read(row, "stock_cr_pct")?,
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    SurvivalTable::new(
        PlantingEvidence {
            source: digest,
            class: EvidenceClass::Assumed,
        },
        vec![],
        rows,
    )
    .map_err(|e| bad(format!("{e:?}")))
}
pub(super) fn stand_doc(base: &Path, id: &StandId) -> Result<Value, Failure> {
    let path = base
        .join("forest/stands")
        .join(format!("{}.json", safe_key(id.as_str())?));
    let doc = parse_p8_value(&read_input(&path)?)?;
    // Model bounds and typed SiteDraw fields are not agent overrides.
    if let Value::Object(fields) = &doc {
        for (k, v) in fields {
            guard_agent_settable_key(k)?;
            if k == "projection" {
                let Value::Object(settings) = v else {
                    return Err(bad("expected projection settings"));
                };
                for (key, value) in settings {
                    guard_agent_settable_key(key)?;
                    if !matches!(key.as_str(), "meta" | "validity") {
                        guard_agent_settable_value(value)?;
                    }
                }
            } else if !matches!(k.as_str(), "meta" | "validity") {
                guard_agent_settable_value(v)?;
            }
        }
    }
    Ok(doc)
}
fn select(
    base: &Path,
    args: &Invocation,
    cut: EvidenceCutId,
) -> Result<Vec<(StandId, Value)>, Failure> {
    match (args.flags.get("--stand"), args.flags.get("--class")) {
        (Some(raw), None) => {
            let id = StandId::new(raw).map_err(|e| Failure::usage(e.to_string()))?;
            Ok(vec![(id.clone(), stand_doc(base, &id)?)])
        }
        (None, Some(key)) if !key.is_empty() => {
            let mut found = Vec::new();
            let dir = base.join("forest/stands");
            if dir.is_dir() {
                let mut files = fs::read_dir(&dir)
                    .map_err(|e| Failure::io(e.to_string()))?
                    .map(|p| p.map(|e| e.path()))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|e| Failure::io(e.to_string()))?;
                files.sort();
                for path in files {
                    if path.extension().and_then(|s| s.to_str()) != Some("json") {
                        continue;
                    }
                    let raw = path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .ok_or_else(|| bad("stand name"))?;
                    let id = StandId::new(raw).map_err(bad)?;
                    let doc = stand_doc(base, &id)?;
                    // An inventory-only stand has no projection class.
                    if doc.get("posterior").is_some() && doc.get("class_key").is_none() {
                        continue;
                    }
                    if read::<String>(&doc, "class_key")? == *key {
                        if read::<EvidenceCutId>(&doc, "cut")? != cut {
                            return Err(bad(format!(
                                "stand {} in the selected class has a different evidence cut",
                                id.as_str()
                            )));
                        }
                        found.push((id, doc));
                    }
                }
            }
            if found.is_empty() {
                Err(Failure::refused(
                    217,
                    6,
                    "no stand matches class and evidence cut",
                ))
            } else {
                Ok(found)
            }
        }
        _ => Err(Failure::usage("specify exactly one of --stand or --class")),
    }
}
pub(super) struct Run {
    pub column: RegimeColumn,
    pub details: Value,
    pub digest: Digest32,
}
fn balance_digest(body: &Value) -> Result<Digest32, Failure> {
    Ok(Digest32::derive(
        "fforest.forest.step",
        &canonical::encode(body).map_err(bad)?,
    ))
}

fn witness(w: &StepWitness, storage: &ProductVec) -> Result<Value, Failure> {
    w.validate(&mut WorkBudget::default())
        .map_err(|e| Failure::from(e.to_refusal()))?;
    let vector = |v: &ProductVec| Value::Array(v.0.iter().map(Canonical::to_value).collect());
    let body = obj([
        ("opening", vector(&w.opening)),
        ("accretion", vector(&w.accretion)),
        ("mortality", vector(&w.mortality)),
        ("removals", vector(&w.removals)),
        ("reclass_in", vector(&w.reclass_in)),
        ("reclass_out", vector(&w.reclass_out)),
        ("storage_adjustment", vector(storage)),
        ("closing", vector(&w.closing)),
    ]);
    let id = balance_digest(&body)?;
    Ok(obj([("digest", id.to_value()), ("balance", body)]))
}

/// Only opt in when the stand pins the exact cards for this currency.
/// Keep the resolved inputs alongside the result for offline explanation.
fn converted_production(
    base: &Path,
    doc: &Value,
    slab: &WorldTreeSlab,
    column: &RegimeColumn,
    calendar: &GrowthCalendar,
    currency: RegimeCurrency,
) -> Result<Option<Value>, Failure> {
    use fforest_core::ids::CardRef;
    use fforest_growth::{inventory::production::convert_stand_production, state::PRODUCTS};

    let (kind, key, unit) = match currency {
        RegimeCurrency::Physical(kind @ PhysicalCurrency::GreenTons) => {
            (kind, "GreenTons", "green short ton/ac")
        }
        RegimeCurrency::Physical(kind @ PhysicalCurrency::BiomassCarbonStock) => {
            (kind, "BiomassCarbonStock", "tC/ac")
        }
        _ => return Ok(None),
    };
    let Some(sets) = doc.get("production_cards") else {
        return Ok(None);
    };
    for (name, refs) in sets.as_object().ok_or_else(|| bad("production_cards"))? {
        if !matches!(name.as_str(), "GreenTons" | "BiomassCarbonStock") || refs.as_array().is_none()
        {
            return Err(bad("production_cards entry"));
        }
    }
    let Some(pins) = sets.get(key) else {
        return Ok(None);
    };
    let pins = pins.as_array().ok_or_else(|| bad(key))?;
    let unsupported = |why| Failure::refused(109, 3, why);
    if pins.is_empty() || pins.len() > PRODUCTS.len() {
        return Err(unsupported(
            "expected one conversion card per supported product",
        ));
    }
    let mut species = std::collections::BTreeSet::new();
    for row in slab
        .stand(&slab.keys()[0])
        .ok_or_else(|| bad("no stand list"))?
        .records()
    {
        if row.tpa > 0.0 {
            species.insert(row.species);
        }
    }
    for batch in &column.planting_reports {
        for c in &batch.cohorts {
            species.insert(c.record.species);
        }
    }
    if species.len() != 1 {
        return Err(unsupported(
            "conversion requires one species across the opening and all plantings",
        ));
    }
    let mut book = BTreeMap::new();
    for card in crate::handlers::units::load_cards(base)? {
        if book.insert(card.id().clone(), card).is_some() {
            return Err(unsupported("duplicate conversion card id"));
        }
    }
    let by_ref: BTreeMap<_, _> = book.values().map(|card| (card.card_ref(), card)).collect();
    let selected = pins
        .iter()
        .map(|pin| {
            let id = CardRef::from_value(pin).map_err(bad)?;
            by_ref
                .get(&id)
                .copied()
                .ok_or_else(|| unsupported("missing or changed conversion card"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let result = convert_stand_production(
        &column.step_witnesses,
        kind,
        *species.first().expect("one species"),
        calendar.region(),
        &selected,
        &book,
    )?;
    let cards = result
        .cards
        .iter()
        .map(|(product, id, binding)| {
            obj([
                ("product", product.to_value()),
                ("card_ref", id.to_value()),
                ("binding", binding.to_value()),
                ("card", by_ref[id].to_value()),
            ])
        })
        .collect();
    let rows = PRODUCTS
        .iter()
        .enumerate()
        .map(|(i, product)| {
            obj([
                ("product", product.to_value()),
                ("opening", result.opening.by_product[i].to_value()),
                ("standing", result.standing.by_product[i].to_value()),
                ("removals", result.removals.by_product[i].to_value()),
            ])
        })
        .collect();
    Ok(Some(obj([
        ("unit", Value::str(unit)),
        ("input_measurand", result.input.to_value()),
        ("output_measurand", result.output.to_value()),
        ("input_unit", result.input_unit.0.to_value()),
        ("output_unit", result.output_unit.0.to_value()),
        (
            "cubic_metres_per_cubic_foot",
            result.cubic_metres_per_cubic_foot.to_value(),
        ),
        ("cards", Value::Array(cards)),
        ("opening", result.opening.total.to_value()),
        ("standing", result.standing.total.to_value()),
        ("removals", result.removals.total.to_value()),
        (
            "standing_plus_removals",
            result.standing_plus_removals.to_value(),
        ),
        ("by_product", Value::Array(rows)),
    ])))
}

/// INV-GROW-10 counts terminal stock once and all removals. These witnesses
/// are cubic even when the requested currency requires a separate card.
fn cubic_totals(steps: &[StepWitness]) -> Result<Vec<(&'static str, Value)>, Failure> {
    use fforest_growth::inventory::contrast::{arm_production, scalar_production};
    use fforest_growth::state::PRODUCTS;

    let opening = steps
        .first()
        .ok_or_else(|| bad("no step witnesses"))?
        .opening;
    let standing = steps
        .last()
        .ok_or_else(|| bad("no step witnesses"))?
        .closing;
    let mut removed = ProductVec::ZERO;
    for step in steps {
        for (sum, volume) in removed.0.iter_mut().zip(step.removals.0) {
            *sum += volume;
        }
    }
    let by_product = PRODUCTS
        .iter()
        .enumerate()
        .map(|(i, product)| {
            obj([
                ("product", product.to_value()),
                ("opening", opening.0[i].to_value()),
                ("standing", standing.0[i].to_value()),
                ("removals", removed.0[i].to_value()),
            ])
        })
        .collect();
    let scalar = |v| scalar_production(v, PhysicalCurrency::Cubic, None);
    let total = arm_production(steps, PhysicalCurrency::Cubic, None)?;
    Ok(vec![
        ("unit", Value::str("ft3/ac")),
        ("opening", scalar(opening)?.to_value()),
        ("standing", scalar(standing)?.to_value()),
        ("removals", scalar(removed)?.to_value()),
        ("standing_plus_removals", total.to_value()),
        ("by_product", Value::Array(by_product)),
    ])
}

/// Reconstruct the quantities a saved comparison can price without reading
/// a live stand or assuming the outer column digest proves a valid balance.
pub(super) fn verify_balances(doc: &Value, production: &Value) -> Result<(), Failure> {
    let saved = rows(doc, "step_witnesses")?;
    if saved.len() != usize::from(read::<u16>(doc, "horizon_y")?) + 1 {
        return Err(bad("expected one balance per growth boundary"));
    }
    let mut steps = Vec::<StepWitness>::with_capacity(saved.len());
    for entry in saved {
        let body = field(entry, "balance")?;
        if read::<Digest32>(entry, "digest")? != balance_digest(body)? {
            return Err(bad("saved step digest mismatch"));
        }
        let vector = |name| -> Result<ProductVec, Failure> {
            Ok(ProductVec(
                read::<Vec<f64>>(body, name)?
                    .try_into()
                    .map_err(|_| bad("expected six product volumes"))?,
            ))
        };
        let step = StepWitness {
            opening: vector("opening")?,
            accretion: vector("accretion")?,
            mortality: vector("mortality")?,
            removals: vector("removals")?,
            reclass_in: vector("reclass_in")?,
            reclass_out: vector("reclass_out")?,
            closing: vector("closing")?,
        };
        if steps
            .last()
            .is_some_and(|prev| prev.closing != step.opening)
        {
            return Err(bad("discontinuous saved stand balances"));
        }
        step.validate(&mut WorkBudget::default())
            .map_err(|e| bad(e.to_refusal()))?;
        steps.push(step);
    }
    for (name, expected) in cubic_totals(&steps)? {
        // P-8 decodes whole-valued floats as integers.
        if canonical::encode(field(production, name)?).map_err(bad)?
            != canonical::encode(&expected).map_err(bad)?
        {
            return Err(bad(format!(
                "saved {name} disagrees with the step balances"
            )));
        }
    }
    Ok(())
}

fn production(
    column: &RegimeColumn,
    world: &WorldKind,
    horizon: u16,
    currency: RegimeCurrency,
    converted: Option<Value>,
    cruise: Option<Value>,
) -> Result<Value, Failure> {
    let basis = obj([
        ("world", world.to_value()),
        ("belief", column.belief.to_value()),
        ("realization", column.r.to_value()),
        ("horizon_y", horizon.to_value()),
        ("terminal_at", column.terminal_meta.at.to_value()),
        ("currency", currency.to_value()),
    ]);
    let conversion = match currency {
        RegimeCurrency::Physical(PhysicalCurrency::Cubic | PhysicalCurrency::ProductEnvelope) => {
            "native"
        }
        RegimeCurrency::Physical(_) if converted.is_some() => "applied",
        RegimeCurrency::Physical(_) => "conversion_cards_required",
        RegimeCurrency::Evaluated { .. } => "unevaluated",
    };
    let mut fields = cubic_totals(&column.step_witnesses)?;
    fields.extend([
        ("basis", basis),
        ("conversion", Value::str(conversion)),
        ("product_envelope", column.envelope.to_value()),
    ]);
    if let Some(source) = cruise {
        fields.push(("cruise", source));
    }
    if let Some(result) = converted {
        fields.push(("converted", result));
    }
    Ok(obj(fields))
}

/// Keep short projections byte-stable. A method without explicit planting
/// still shows the cut and an empty list of established batches.
fn rotation(column: &RegimeColumn) -> Option<Value> {
    use fforest_growth::harvest::HarvestPrescription;
    if column.openings.is_empty() && column.planting_reports.is_empty() {
        return None;
    }
    let cuts = column
        .committed_harvests
        .iter()
        .map(|(idx, receipt)| {
            let r = receipt.report();
            let kind = match r.prescription {
                HarvestPrescription::FinalHarvest { .. } => "FinalHarvest",
                _ => "Thin",
            };
            obj([
                ("step_idx", idx.to_value()),
                ("kind", Value::str(kind)),
                ("cut_on", r.context.from.to_civil().0.to_value()),
                ("opening", Digest32(r.opening.0).to_value()),
                ("closing", Digest32(r.closing.0).to_value()),
                ("opening_tpa", r.summary.opening_tpa.to_value()),
                ("removed_tpa", r.summary.removed_tpa.to_value()),
                ("residual_tpa", r.summary.residual_tpa.to_value()),
                ("packing_tpa", r.summary.tpa_rounding.to_value()),
            ])
        })
        .collect();
    let batches = column
        .planting_reports
        .iter()
        .map(|r| {
            let cohorts = r
                .cohorts
                .iter()
                .map(|c| {
                    obj([
                        ("step_idx", c.entry.step_idx.to_value()),
                        ("rec_id", c.record.rec_id.to_value()),
                        ("species", c.record.species.to_value()),
                        ("planted_tpa", c.entry.trees_per_acre.to_value()),
                        (
                            "first_year_survival",
                            c.survival.first_year_survival.to_value(),
                        ),
                        ("stored_tpa", f64::from(c.record.tpa).to_value()),
                    ])
                })
                .collect();
            obj([
                ("planted_on", r.request.planted_on.to_value()),
                ("established_on", r.request.established_on.to_value()),
                ("site_prep", Value::str(&r.request.spec.site_prep)),
                ("input_digest", Digest32(r.input_digest.0).to_value()),
                ("survival_table", Digest32(r.survival_table.0).to_value()),
                ("opening", Digest32(r.opening.0).to_value()),
                ("closing", Digest32(r.closing.0).to_value()),
                ("planted_tpa", r.summary.planted_tpa.to_value()),
                ("loss_tpa", r.summary.establishment_loss_tpa.to_value()),
                ("stored_tpa", r.summary.stored_surviving_tpa.to_value()),
                ("packing_tpa", r.summary.packing_tpa.to_value()),
                ("cohorts", Value::Array(cohorts)),
            ])
        })
        .collect();
    Some(obj([
        ("harvests", Value::Array(cuts)),
        ("plantings", Value::Array(batches)),
    ]))
}

struct CruiseSource {
    record: Digest32,
    summary: Value,
}

struct Opening {
    input: StandCompileInput,
    calendar: GrowthCalendar,
    year: i32,
    digest: Digest32,
    cruise: Option<CruiseSource>,
}

// This is a measured Sim opening. No height model, fitted error law or
// posterior weights are available on the single-realization adapter.
fn cruise_opening(
    stand: &StandId,
    source: &Value,
    events: &CutEvents,
    year: i32,
    spec: SpecHash,
) -> Result<(WorldTreeSlab, CruiseSource), Failure> {
    canonical::require_fields(source, &["cohort_year", "record", "tally"]).map_err(bad)?;
    let record: Digest32 = read(source, "record")?;
    let &(design, expected) = events
        .active_cruises
        .get(&record)
        .ok_or_else(|| bad("expected an active CruisePlot record in the selected cut"))?;
    let Design::Cruise { points, .. } = design else {
        return Err(bad("expected a cruise design"));
    };
    let bytes = canonical::encode(field(source, "tally")?).map_err(bad)?;
    let tally = CruiseTally::decode_checked(expected, &bytes)?;
    let visited = tally.points.iter().flatten().count();
    if tally.points.len() != usize::from(points) || visited == 0 {
        return Err(bad(
            "cruise point count differs from design or no point was visited",
        ));
    }
    let cohort: u16 = read(source, "cohort_year")?;
    if i32::from(cohort) > year {
        return Err(bad("future cruise cohort"));
    }
    let r = RealizationIdx(0);
    let config = R1RegenConfig {
        stand,
        design,
        tally: &tally,
        spec,
        r,
        cruiser_bias: CruiserBias(0.0),
        dbh_sd_in: DbhSdIn(0.0),
        kernel_word: 0,
        entry_year: cohort,
    };
    let stage = regenerate_r1_from_tally(&config, |_, _| {
        Err(Refusal::at(
            fforest_core::refusal::REF_218,
            "forest.cruise.measured_height_required",
        )
        .expect("registered REF_218"))
    })?;
    let summary = obj([
        ("record", record.to_value()),
        ("tally_digest", expected.to_value()),
        ("design", design.to_value()),
        ("visited_points", Value::Int(visited as i128)),
        ("measured_trees", Value::Int(stage.len() as i128)),
        ("cohort_year", cohort.to_value()),
        ("origin", Value::str("Natural")),
        ("cruiser_bias", Value::Int(0)),
        ("dbh_sd_in", Value::Int(0)),
    ]);
    let key = ListKey {
        r,
        j: 0,
        stand: stand.clone(),
    };
    let slab = WorldTreeSlab::from_lists(vec![(key, stage)]).map_err(|e| e.to_refusal())?;
    Ok((slab, CruiseSource { record, summary }))
}

// Expand the shorthand before hashing the opening. A retained tally and
// the same explicit points must define the same belief and physical run.
fn expand_cruise(base: &Path, doc: &mut Value, events: &CutEvents) -> Result<(), Failure> {
    let Some(source) = doc.get("cruise") else {
        return Ok(());
    };
    if source.get("tally").is_some() || doc.get("trees").is_some() {
        return Ok(());
    }
    canonical::require_fields(source, &["cohort_year", "record"]).map_err(bad)?;
    let record: Digest32 = read(source, "record")?;
    let (_, expected) = events
        .active_cruises
        .get(&record)
        .ok_or_else(|| bad("expected an active CruisePlot record in the selected cut"))?;
    let bytes = stored_tally(base, expected.0)?.ok_or_else(|| {
        Failure::refused(
            217,
            6,
            "no retained cruise tally, supply the original tally on the stand",
        )
    })?;
    // parse_p8_value rejects noncanonical bytes. cruise_opening checks
    // the digest against the selected record before regenerating any tree.
    let rows = parse_p8_value(&bytes)?;
    if let Value::Object(fields) = doc
        && let Some((_, Value::Object(cruise))) = fields.iter_mut().find(|(k, _)| k == "cruise")
    {
        cruise.push(("tally".into(), rows));
    }
    Ok(())
}

fn opening(
    base: &Path,
    stand: StandId,
    doc: &mut Value,
    world: &WorldKind,
    cut: &EvidenceCut,
    events: &CutEvents,
    landbase: &fforest_landbase::Landbase,
) -> Result<Opening, Failure> {
    if doc.get("posterior").is_some() {
        return Err(bad("a posterior is not a single projection opening"));
    }
    let class = read::<String>(doc, "class_key")?;
    if class.trim().is_empty() {
        return Err(bad("empty class key"));
    }

    if read::<WorldKind>(doc, "world")? != *world {
        return Err(Failure::refused(308, 7, "stand world mismatch"));
    }
    if !matches!(world, WorldKind::Sim { .. }) {
        return Err(Failure::refused(
            146,
            3,
            "only simulation editions are provisioned",
        ));
    }
    if read::<EvidenceCutId>(doc, "cut")? != cut.id {
        return Err(bad("stand cut mismatch"));
    }
    if !matches!(landbase.stand_footprint(stand.clone()), Known::Is(_)) {
        return Err(Failure::refused(
            217,
            6,
            "no stand footprint in this landbase",
        ));
    }
    let meta: StandMeta = read(doc, "meta")?;
    let calendar: GrowthCalendar = read(doc, "calendar")?;
    let year = calendar.growth_year_of(meta.at.to_civil().0).map_err(bad)?;
    let (start, _) = calendar.growth_year_range(year).map_err(bad)?;
    if stand != meta.stand
        || meta.at != cut.as_of
        || Some(meta.at) != ForestTime::from_civil(start, 0)
    {
        return Err(bad("stand, cut and growth boundary must match"));
    }
    expand_cruise(base, doc, events)?;
    let raw = canonical::encode(doc).map_err(bad)?;
    let digest = Digest32::derive("fforest.forest.opening", &raw);
    let (opening_slab, cruise) = match (doc.get("trees"), doc.get("cruise")) {
        (None, Some(source)) => {
            let (slab, source) = cruise_opening(&stand, source, events, year, SpecHash(digest))?;
            (slab, Some(source))
        }
        (Some(_), None) => (
            WorldTreeSlab::new(vec![(
                TreeListKey {
                    stand: stand.clone(),
                    realization: 0,
                    particle: 0,
                },
                rows(doc, "trees")?
                    .iter()
                    .map(|v| tree(v, year))
                    .collect::<Result<Vec<_>, _>>()?,
            )])
            .map_err(|e| bad(format!("{e:?}")))?,
            None,
        ),
        _ => return Err(bad("supply exactly one of trees or cruise")),
    };
    let input = StandCompileInput {
        stand: stand.clone(),
        class_key: class.clone(),
        climate_class: read(doc, "climate_class")?,
        opening_slab,
        opening_meta: meta,
        belief: StandBeliefRef {
            stand,
            cut: cut.id,
            spec: SpecHash(digest),
            set: RealizationSetId(Digest32::derive("fforest.forest.single-realization", &raw)),
        },
        observations: Vec::new(),
        thinning_endogenous_release: None,
        external_final_yield_claim: None,
    };

    Ok(Opening {
        input,
        calendar,
        year,
        digest,
        cruise,
    })
}

// Sum represented quantities in sealed stand order. Keep cm² integral
// through coverage accounting. Only the simulation rates and their
// weighted reductions are binary64.
#[derive(Default, Clone)]
struct WeightedRate {
    sum: f64,
    error: f64,
}

impl WeightedRate {
    fn add(&mut self, rate: f64, cm2: i128) {
        use fforest_core::lift::eft::{two_prod, two_sum};
        let (product, residual) = two_prod(rate, cm2 as f64);
        let (sum, error) = two_sum(self.sum, product);
        self.sum = sum;
        self.error += residual + error;
    }

    fn amounts(&self, mapped: i128, cm2_per_acre: f64) -> Result<(f64, f64), Failure> {
        let weighted = self.sum + self.error;
        let value = weighted / mapped as f64;
        let total = weighted / cm2_per_acre;
        if !value.is_finite() || !total.is_finite() {
            return Err(bad("nonfinite ownership inventory"));
        }
        Ok((value, total))
    }
}

struct Ownership {
    registry: UnitRegistry,
    mapped: ExactValue,
    covered: ExactValue,
    bound: ExactValue,
    rates: Vec<WeightedRate>,
    products: [WeightedRate; PRODUCTS.len()],
}

impl Ownership {
    fn new(landbase: &fforest_landbase::Landbase, count: usize) -> Result<Self, Failure> {
        // LB-1 conserves area within each stand. Multiple stands may
        // still name the same face, with no basis to apportion its trees.
        let t = landbase.tables();
        if t.atoms
            .iter()
            .flat_map(|tile| &tile.atoms)
            .any(|atom| atom.area_cm2 > 0 && t.dict_stand[atom.slots[0] as usize].len() > 1)
        {
            return Err(bad("overlapping stand areas in ownership inventory"));
        }
        let registry = UnitRegistry::embedded().map_err(bad)?;
        let zero = registry
            .bind_exact(ExactQty::new(0, 4, UNIT_SQUARE_METRE), BasisSet::new())
            .map_err(bad)?;
        Ok(Self {
            registry,
            mapped: zero.clone(),
            covered: zero.clone(),
            bound: zero,
            rates: vec![WeightedRate::default(); count],
            products: Default::default(),
        })
    }

    fn include(&mut self, area: &AreaGis, supplied: bool) -> Result<(), Failure> {
        let bind = |q| self.registry.bind_exact(q, BasisSet::new()).map_err(bad);
        let weight = bind(area.area)?;
        self.mapped = self.mapped.checked_add(&weight).map_err(bad)?;
        self.bound = self.bound.checked_add(&bind(area.bound)?).map_err(bad)?;
        if supplied {
            self.covered = self.covered.checked_add(&weight).map_err(bad)?;
        }
        Ok(())
    }

    fn summary(self, quantities: &[Value], cut: &EvidenceCut) -> Result<Value, Failure> {
        use fforest_core::units::QuantityKind;
        use fforest_growth::inventory::belief::UNIT_ACRE;
        let si = |id| {
            self.registry
                .row(id)
                .filter(|r| r.dimension == QuantityKind::Area && r.bases.is_empty())
                .and_then(|r| r.si)
                .ok_or_else(|| bad("expected a registered area unit"))
        };
        let m2_per_acre = si(UNIT_ACRE)?
            .checked_div(si(UNIT_SQUARE_METRE)?)
            .ok_or_else(|| bad("invalid acre conversion"))?;
        let cm2_per_acre = 10_000.0 * m2_per_acre.as_f64();
        let mapped = self.mapped.value().mantissa;
        let covered = self.covered.value().mantissa;
        let complete = mapped == covered;
        let mut measurements = Vec::new();
        if complete {
            for (name, rate) in quantities.iter().zip(self.rates) {
                let (unit, total_unit) = inventory_units(name)?;
                let (value, total) = rate.amounts(mapped, cm2_per_acre)?;
                let mut measurement = vec![
                    ("quantity", name.clone()),
                    ("unit", Value::str(unit)),
                    ("value", value.to_value()),
                    ("total_unit", Value::str(total_unit)),
                    ("total", total.to_value()),
                ];
                if name.as_str() == Some("vol") {
                    let mut rows = Vec::with_capacity(PRODUCTS.len());
                    for (product, rate) in PRODUCTS.into_iter().zip(&self.products) {
                        let (value, total) = rate.amounts(mapped, cm2_per_acre)?;
                        rows.push(obj([
                            ("product", product.to_value()),
                            ("value", value.to_value()),
                            ("total", total.to_value()),
                        ]));
                    }
                    measurement.push(("by_product", Value::Array(rows)));
                }
                measurements.push(obj(measurement));
            }
        }
        Ok(obj([
            ("landbase", cut.landbase.to_value()),
            ("as_of", cut.as_of.to_value()),
            ("gis_area_cm2", Value::Int(mapped)),
            ("gis_bound_cm2", Value::Int(self.bound.value().mantissa)),
            ("gis_acres", (mapped as f64 / cm2_per_acre).to_value()),
            ("covered_area_cm2", Value::Int(covered)),
            ("missing_area_cm2", Value::Int(mapped - covered)),
            ("complete", Value::Bool(complete)),
            (
                "measurements",
                if complete {
                    Value::Array(measurements)
                } else {
                    Value::Null
                },
            ),
        ]))
    }
}

fn inventory_units(name: &Value) -> Result<(&'static str, &'static str), Failure> {
    match name.as_str() {
        Some("tpa") => Ok(("trees/ac", "trees")),
        Some("ba") => Ok(("ft2/ac", "ft2")),
        Some("vol") => Ok(("ft3/ac", "ft3")),
        _ => Err(Failure::usage("unknown inventory quantity")),
    }
}

pub(super) fn inventory(
    base: &Path,
    world: &WorldKind,
    stand: Option<&str>,
    quantities: &[Value],
) -> Result<GrowthEnvelope, Failure> {
    let id = landbase_id(base)?;
    let landbase = fforest_landbase::load(&read_input(&base.join("forest/landbase.lb1"))?, &id)?;
    let mut owner = stand
        .is_none()
        .then(|| Ownership::new(&landbase, quantities.len()))
        .transpose()?;
    let ids = if let Some(raw) = stand {
        vec![(
            StandId::new(raw).map_err(|e| Failure::usage(e.to_string()))?,
            None,
        )]
    } else {
        // The loader checks the areas against the positive coverage atoms.
        // An unused dictionary entry does not define a mapped stand.
        landbase
            .tables()
            .areas
            .iter()
            .filter_map(|row| match &row.unit {
                UnitRef::Stand(id) => Some((id.clone(), Some(&row.area))),
                _ => None,
            })
            .collect()
    };
    let mut result = Vec::new();
    let mut missing = Vec::new();
    // Every supplied stand must share one verified journal and CAS snapshot.
    let mut same_cut: Option<(EvidenceCut, CutEvents)> = None;
    let mut assigned = BTreeSet::new();
    for (id, area) in ids {
        let mut doc = match stand_doc(base, &id) {
            Ok(d) => d,
            Err(e) if stand.is_none() && e.code == Some(217) => {
                if let (Some(owner), Some(area)) = (&mut owner, area) {
                    owner.include(area, false)?;
                }
                missing.push(id);
                continue;
            }
            Err(e) => return Err(e),
        };
        let cut_id = read(&doc, "cut")?;
        let snapshot = match &same_cut {
            Some((prior, _)) if prior.id != cut_id => return Err(bad("mixed inventory cuts")),
            Some(prior) => prior,
            None => same_cut.insert(read_cut(base, cut_id, world)?),
        };
        if doc.get("posterior").is_some() {
            if owner.is_some() {
                return Err(bad("stand posteriors have no joint ownership distribution"));
            }
            return posterior::compute(base, &doc, world, &id, snapshot, &landbase, quantities)
                .map(|(report, _)| report);
        }
        let (cut, events) = snapshot;
        let Opening { input, cruise, .. } =
            opening(base, id.clone(), &mut doc, world, cut, events, &landbase)?;
        let slab = &input.opening_slab;
        let key = &slab.keys()[0];
        let density = slab
            .stand(key)
            .ok_or_else(|| bad("no stand list"))?
            .density();
        // Classify and weight once per stand, even for repeated selectors.
        let volume = quantities
            .iter()
            .any(|q| q.as_str() == Some("vol"))
            .then(|| fforest_market::regime::compile::slab_product_vec(slab, key))
            .transpose()?;
        if let (Some(owner), Some(area), Some(vector)) = (&mut owner, area, volume) {
            for (rate, v) in owner.products.iter_mut().zip(vector.0) {
                rate.add(v, area.area.mantissa);
            }
        }
        let mut fields = Vec::new();
        for (index, name) in quantities.iter().enumerate() {
            let mut measurement = vec![("quantity", name.clone())];
            let value = match name.as_str() {
                Some("tpa") => density.trees_per_acre,
                Some("ba") => density.basal_area_ft2_ac,
                Some("vol") => {
                    let vector = volume.ok_or_else(|| bad("missing product vector"))?;
                    let rows = PRODUCTS.into_iter().zip(vector.0).map(|(product, v)| {
                        obj([("product", product.to_value()), ("value", v.to_value())])
                    });
                    measurement.push(("by_product", Value::Array(rows.collect())));
                    vector.0.into_iter().sum()
                }
                _ => return Err(Failure::usage("unknown inventory quantity")),
            };
            if let (Some(owner), Some(area)) = (&mut owner, area) {
                owner.rates[index].add(value, area.area.mantissa);
            }
            let (unit, _) = inventory_units(name)?;
            measurement.extend([("value", value.to_value()), ("unit", Value::str(unit))]);
            fields.push(obj(measurement));
        }
        let mut row = vec![
            ("stand", id.to_value()),
            ("belief", input.belief.to_value()),
            ("as_of", cut.as_of.to_value()),
            ("measurements", Value::Array(fields)),
        ];
        if let (Some(owner), Some(area)) = (&mut owner, area) {
            owner.include(area, true)?;
            row.push(("gis_area_cm2", Value::Int(area.area.mantissa)));
            row.push(("gis_bound_cm2", Value::Int(area.bound.mantissa)));
            row.push(("gis_class", area.class.to_value()));
        }
        if let Some(source) = cruise {
            if !assigned.insert(source.record) {
                return Err(bad("one cruise record assigned to multiple stands"));
            }
            row.push(("cruise", source.summary));
        }
        result.push(obj(row));
    }
    let (selected, _) =
        same_cut.ok_or_else(|| Failure::refused(217, 6, "no supplied stand in this inventory"))?;
    let mut target = vec![
        (
            "support",
            Value::str(if stand.is_some() {
                "stand"
            } else {
                "ownership"
            }),
        ),
        ("basis", Value::str("per-stand simulation opening")),
        ("stands", Value::Array(result)),
        ("missing_stands", missing.to_value()),
    ];
    if let Some(owner) = owner {
        target.push(("ownership", owner.summary(quantities, &selected)?));
    }
    let mut env = GrowthEnvelope::new(obj(target));
    env.evidence_cut = Some(selected.id);
    env.next_actions.push(
        "fforest forest growth project --stand <id> --cut <id> --regime <id> --horizon 30y --currency cubic"
            .to_owned(),
    );
    Ok(env)
}

struct RunInputs {
    cut: EvidenceCut,
    events: CutEvents,
    landbase: fforest_landbase::Landbase,
    spec: RegimeSpec,
    legality: LegalityReceipt,
    editions: SimEditionTable,
    cards: CardSet,
}

pub(super) fn run(
    args: &Invocation,
    base: &Path,
    world: WorldKind,
    cut_id: EvidenceCutId,
    request: Option<(u16, PhysicalCurrency)>,
) -> Result<Run, Failure> {
    let mut runs = run_batch(args, base, world, cut_id, request)?;
    if runs.len() != 1 {
        return Err(Failure::usage("this projection requires exactly one stand"));
    }
    Ok(runs.pop().expect("one compiled stand"))
}

/// Every selected stand uses the same verified cut and retained domain inputs.
/// Compute the entire class before the caller publishes any column.
pub(super) fn run_batch(
    args: &Invocation,
    base: &Path,
    world: WorldKind,
    cut_id: EvidenceCutId,
    request: Option<(u16, PhysicalCurrency)>,
) -> Result<Vec<Run>, Failure> {
    let selected = select(base, args, cut_id)?;
    let (cut, events) = read_cut(base, cut_id, &world)?;
    let landbase = fforest_landbase::load(
        &read_input(&base.join("forest/landbase.lb1"))?,
        &cut.landbase,
    )?;
    let spec = if request.is_some() {
        let id = args.required("--regime")?;
        let digest = parse_digest(id.strip_prefix("R-").unwrap_or(id))?;
        let spec = decode_spec(&read_input(
            &base
                .join("forest/regimes")
                .join(format!("{}.json", digest.to_hex())),
        )?)?;
        if spec.id.0 != digest {
            return Err(bad("regime id mismatch"));
        }
        spec
    } else {
        decode_spec(&read_input(Path::new(args.required("--spec")?))?)?
    };
    let editions = SimEditionTable::load_builtin()?;
    let legality = check_regime_legality(&spec, &world, &editions)?;
    let cards = load_card_set(args, base)?;
    let inputs = RunInputs {
        cut,
        events,
        landbase,
        spec,
        legality,
        editions,
        cards,
    };
    selected
        .into_iter()
        .map(|(stand, doc)| run_selected(base, &world, &inputs, stand, doc, request))
        .collect()
}

fn run_selected(
    base: &Path,
    world: &WorldKind,
    inputs: &RunInputs,
    stand: StandId,
    mut doc: Value,
    request: Option<(u16, PhysicalCurrency)>,
) -> Result<Run, Failure> {
    let Opening {
        input,
        calendar,
        year,
        digest,
        cruise,
    } = opening(
        base,
        stand,
        &mut doc,
        world,
        &inputs.cut,
        &inputs.events,
        &inputs.landbase,
    )?;
    let class = input.class_key.clone();
    let spec = &inputs.spec;
    let horizon = match request {
        Some((years, currency)) => {
            if spec.currency != RegimeCurrency::Physical(currency) {
                return Err(Failure::usage("currency must match the physical regime"));
            }
            years
        }
        None => read::<u16>(&doc, "horizon_y")?,
    };
    if !(1..=200).contains(&horizon) {
        return Err(bad("horizon_y"));
    }
    let survival = survival(&doc, digest)?;
    let rates = field(&doc, "rates")?;
    let validity: GrowthValidity = read(&doc, "validity")?;
    let ctx = CompileContext {
        world: world.clone(),
        landbase_id: inputs.cut.landbase,
        landbase: &inputs.landbase,
        calendar,
        start_year: year,
        horizon_years: horizon,
        realizations: &[RealizationIdx(0)],
        active_member: read(&doc, "member")?,
        supports_counterfactual_covariates: read(&doc, "supports_counterfactual_covariates")?,
        member_validity: &validity,
        growth_rates: AnnualGrowthRates {
            dds_in2_5y: real(rates, "dds_in2_5y")?,
            bark_ratio: real(rates, "bark_ratio")?,
            height_increment_ft_5y: real(rates, "height_increment_ft_5y")?,
            mortality_probability_5y: read(rates, "mortality_probability_5y")?,
        },
        editions: &inputs.editions,
        cards: &inputs.cards,
        survival: &survival,
    };
    let result = compile_regime_columns(spec, &inputs.legality, std::slice::from_ref(&input), &ctx)
        .map_err(|r| {
            if r.code() == REF_143 {
                Failure::refused_at(
                    143,
                    3,
                    r.where_().as_str(),
                    format!(
                        "{r}. Try {}",
                        next_actions_for_regime_refusal(143, &class).join(", ")
                    ),
                )
            } else {
                Failure::from(r)
            }
        })?;
    let [column] = result
        .columns
        .try_into()
        .map_err(|_: Vec<RegimeColumn>| bad("expected one physical column"))?;
    if column.step_witnesses.len() != column.step_storage_adjustments_cuft_ac.len() {
        return Err(bad("step and storage adjustment counts differ"));
    }
    let witnesses = column
        .step_witnesses
        .iter()
        .zip(&column.step_storage_adjustments_cuft_ac)
        .map(|(step, storage)| witness(step, storage))
        .collect::<Result<Vec<_>, _>>()?;
    let observations = column
        .observation_reads
        .iter()
        .map(|o| {
            obj([
                ("measurement", o.measurement.to_value()),
                ("quantity", o.quantity.to_value()),
                ("at", o.observed_at.to_value()),
                ("available_at", o.available_at.to_value()),
                ("fired", o.fired.to_value()),
                ("value", o.noisy_value.to_value()),
            ])
        })
        .collect();
    let converted = converted_production(
        base,
        &doc,
        &input.opening_slab,
        &column,
        &ctx.calendar,
        spec.currency,
    )?;
    let core = parse_p8_value(&column.to_p8_bytes()?)?;
    let mut fields = vec![
        ("world", world.to_value()),
        ("opening_digest", digest.to_value()),
        ("class_key", class.to_value()),
        ("horizon_y", horizon.to_value()),
        ("currency", spec.currency.to_value()),
        ("column", core),
        (
            "production",
            production(
                &column,
                world,
                horizon,
                spec.currency,
                converted,
                cruise.map(|s| s.summary),
            )?,
        ),
        ("column_ref", column.column_ref.to_value()),
        (
            "cards_used",
            Value::Array(
                column
                    .cards_used
                    .iter()
                    .map(|c| c.card_ref.to_value())
                    .collect(),
            ),
        ),
        ("observations_read", Value::Array(observations)),
        ("step_witnesses", Value::Array(witnesses)),
    ];
    if let Some(summary) = rotation(&column) {
        fields.push(("rotation", summary));
    }
    let details = obj(fields);
    let digest = Digest32::derive(
        "fforest.forest.compilation",
        &canonical::encode(&details).map_err(bad)?,
    );
    Ok(Run {
        column,
        details,
        digest,
    })
}
