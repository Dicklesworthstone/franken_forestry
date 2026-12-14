//! One observed Sim cruise applied to a supplied stand prior. The journal
//! identifies the selected record. The kernel hashes the observation itself.
use super::*;
use fforest_core::data_contract::{PackedDamage, SpeciesCode};
use fforest_core::ids::{CoverageRef, ObsModelRef, PriorSetRef};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, NeverCancel, WorkBudget};
use fforest_core::units::UnknownWhy;
use fforest_growth::families::{CoherenceMode, WorldDraw};
use fforest_growth::inventory::{
    BeliefScope, BeliefSpec, RealizationSet,
    assimilate::{AssimilateInputs, EvidenceBodies, StandAssimItem, assimilate_r8},
    measurements::Measurements,
};
use fforest_growth::state::{ContentHash, PackedDefect, RecordStage, SeedRoot, StagedRecord};
use fforest_landbase::EcoCrosswalk;
use fforest_market::regime::compile::{InventoryBand, InventoryStock, posterior_inventory};

struct RetainedTally(TallyRef, Vec<u8>);

impl EvidenceBodies for RetainedTally {
    fn tally_bytes(&self, id: &TallyRef) -> Option<&[u8]> {
        (id == &self.0).then_some(self.1.as_slice())
    }
    fn stem_bytes(&self, _: &ContentHash) -> Option<&[u8]> {
        None
    }
    fn treemap_bytes(&self, _: &CoverageRef) -> Option<&[u8]> {
        None
    }
}

fn particle(list: &Value, year: i32) -> Result<RecordStage, Failure> {
    let trees = list
        .as_array()
        .ok_or_else(|| bad("expected a particle tree list"))?;
    let mut stage = RecordStage::with_capacity(trees.len());
    for v in trees {
        let t = tree(v, year)?;
        stage.push(StagedRecord {
            rec_id: t.rec_id,
            species: SpeciesCode(t.species),
            origin: t.origin,
            dbh_in: t.dbh_in,
            ht_ft: t.ht_ft,
            tpa: t.tpa,
            cr_pct: t.cr_pct,
            defect: PackedDefect(t.defect),
            damage: PackedDamage(t.damage),
        });
    }
    Ok(stage)
}

fn band(b: InventoryBand) -> Value {
    obj([
        ("p05", b.p05.to_value()),
        ("p50", b.p50.to_value()),
        ("p95", b.p95.to_value()),
    ])
}

fn measurement(stock: &InventoryStock<InventoryBand>, name: &Value) -> Result<Value, Failure> {
    let (unit, _) = inventory_units(name)?;
    let mut fields = vec![("quantity", name.clone()), ("unit", Value::str(unit))];
    let value = match name.as_str() {
        Some("ba") => stock.basal_area_ft2_ac,
        Some("tpa") => stock.trees_per_acre,
        Some("vol") => {
            let products = PRODUCTS
                .into_iter()
                .zip(stock.by_product_ft3_ac)
                .map(|(product, b)| {
                    obj([
                        ("product", product.to_value()),
                        ("value", b.mean.to_value()),
                        ("quantiles", band(b)),
                    ])
                });
            fields.push(("by_product", Value::Array(products.collect())));
            stock.volume_ft3_ac
        }
        _ => return Err(Failure::usage("unknown inventory quantity")),
    };
    fields.extend([("value", value.mean.to_value()), ("quantiles", band(value))]);
    Ok(obj(fields))
}

type StandPrior = (Vec<WorldDraw>, Vec<[RecordStage; 8]>);

fn parse_prior(source: &Value, year: i32) -> Result<StandPrior, Failure> {
    let roster = rows(source, "draws")?;
    if roster.len() != 64 {
        return Err(bad("expected 64 stand draws"));
    }
    let mut draws = Vec::with_capacity(roster.len());
    let mut particles = Vec::with_capacity(roster.len());
    for pair in roster {
        canonical::require_fields(pair, &["draw", "particles"]).map_err(bad)?;
        draws.push(read::<WorldDraw>(pair, "draw")?);
        let stages = rows(pair, "particles")?
            .iter()
            .map(|list| particle(list, year))
            .collect::<Result<Vec<_>, _>>()?;
        particles.push(
            stages
                .try_into()
                .map_err(|_| bad("expected eight particles per draw"))?,
        );
    }

    Ok((draws, particles))
}

pub(super) fn show(
    base: &Path,
    doc: &Value,
    world: &WorldKind,
    stand: &StandId,
    (cut, events): &(EvidenceCut, CutEvents),
    landbase: &fforest_landbase::Landbase,
    quantities: &[Value],
) -> Result<GrowthEnvelope, Failure> {
    canonical::require_fields(doc, &["world", "stand", "cut", "posterior"]).map_err(bad)?;
    if read::<WorldKind>(doc, "world")? != *world {
        return Err(Failure::refused(308, 7, "stand world mismatch"));
    }
    if !matches!(world, WorldKind::Sim { .. }) {
        return Err(Failure::refused(146, 3, "assumed stand prior requires Sim"));
    }
    if read::<StandId>(doc, "stand")? != *stand {
        return Err(bad("stand prior belongs to a different stand"));
    }
    if !matches!(landbase.stand_footprint(stand.clone()), Known::Is(_)) {
        return Err(Failure::refused(
            217,
            6,
            "no stand footprint in this landbase",
        ));
    }

    let source = field(doc, "posterior")?;
    canonical::require_fields(
        source,
        &[
            "record",
            "assumed_measurements",
            "model",
            "kernel_word",
            "family",
            "site_claim",
            "draws",
        ],
    )
    .map_err(bad)?;
    let record: Digest32 = read(source, "record")?;
    let &(design, tally) = events
        .active_cruises
        .get(&record)
        .ok_or_else(|| bad("expected an active CruisePlot record in the selected cut"))?;
    let Design::Cruise { points, .. } = design else {
        return Err(bad("expected cruise design"));
    };
    let bytes = stored_tally(base, tally.0)?
        .ok_or_else(|| Failure::refused(217, 6, "missing retained cruise tally"))?;
    let observed = CruiseTally::decode_checked(tally, &bytes)?;
    if observed.points.len() != usize::from(points) || observed.points.iter().all(Option::is_none) {
        return Err(bad(
            "cruise point count differs from design or no point was visited",
        ));
    }
    let registry = Measurements::parse(
        "sim/assumed_measurements.toml",
        read::<String>(source, "assumed_measurements")?.as_bytes(),
    )
    .map_err(|e| e.to_refusal())?;
    let model = registry.spec_for(&read::<String>(source, "model")?)?;
    let row = registry.resolve_complete(&model)?;
    if row.design != design || row.stress.is_some() {
        return Err(bad(
            "expected matching, unstressed cruise measurement design",
        ));
    }

    let year = cut.as_of.to_civil().0.year();
    let (draws, particles) = parse_prior(source, year)?;

    // Journal digests are ledger records, not canonical Evidence digests.
    // Apply only this observation, once, to the supplied unconditioned lists.
    let initial = EvidenceCut::from_event_digests(cut.as_of, cut.landbase, &[]);
    let prior = Digest32::derive(
        "fforest.forest.prior",
        &canonical::encode(field(source, "draws")?).map_err(bad)?,
    );
    let law = Digest32::derive(
        "fforest.forest.observation",
        &canonical::to_bytes(&model).map_err(bad)?,
    );
    let word: u32 = read(source, "kernel_word")?;
    let (seed_root, seed) =
        fforest_core::rand::seed_root(&format!("forest/stand-prior/v1/{word}"), word);
    let spec = BeliefSpec::new(
        initial.clone(),
        read(source, "family")?,
        PriorSetRef(prior),
        vec![ObsModelRef(law)],
        SeedRoot(seed_root.0),
        64,
        BeliefScope::SingleStand(stand.clone()),
        8,
        Vec::new(),
        CoherenceMode::CoherentJoint,
    )?;
    let set = RealizationSet::freeze_for_spec(&spec, draws)?;
    let ctl = KernelCtl {
        seed,
        now: cut.as_of,
        budget: WorkBudget {
            stand_years: 0,
            solver_iters: 100_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NeverCancel,
    };
    let item = StandAssimItem {
        stand: stand.clone(),
        evidence: Evidence::CruisePlot { design, tally },
        obs_law: model.clone(),
        site_index_ref: read(source, "site_claim")?,
        site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
        entry_year: year.try_into().map_err(bad)?,
        r8_particles: Some(&particles),
        scale_context: None,
        lot_volumes: None,
        treemap_context: None,
        treatment_context: None,
        crew_id: None,
        treated_arm: false,
    };
    let posterior = assimilate_r8(
        AssimilateInputs {
            cut: &initial,
            prior_event_digests: &[],
            as_of: cut.as_of,
            spec: &spec,
            set: &set,
            registry: &registry,
            landbase,
            crosswalk: &EcoCrosswalk::parse(b"")?,
            world,
            bodies: &RetainedTally(tally, bytes),
            items: &[item],
            ctl: &ctl,
            impute_ht: |_, _| {
                Err(Refusal::at(
                    fforest_core::refusal::REF_218,
                    "forest.posterior.no_imputation",
                )
                .expect("registered REF_218"))
            },
        },
        None,
    )?;
    let stock = posterior_inventory(&ctl, &set, &posterior).map_err(|err| match err {
        KernelStop::Refused(r) => Failure::from(r),
        other => bad(other),
    })?;
    let receipt = posterior.receipt();
    let fields = quantities
        .iter()
        .map(|q| measurement(&stock.pooled, q))
        .collect::<Result<Vec<_>, _>>()?;
    let summary = obj([
        ("record", record.to_value()),
        ("tally_digest", tally.to_value()),
        ("design", design.to_value()),
        ("assumed_model", model.to_value()),
        ("prior", prior.to_value()),
        ("observation_cut", receipt.cut.id.to_value()),
        ("projection", stock.projection.to_value()),
        ("particles_per_draw", Value::Int(8)),
        ("draw_count", Value::Int(set.len() as i128)),
        (
            "resampled_draws",
            Value::Int(receipt.resampled_draws[0].1 as i128),
        ),
    ]);
    let result = obj([
        ("stand", stand.to_value()),
        ("as_of", cut.as_of.to_value()),
        ("belief", stock.belief.to_value()),
        ("posterior", summary),
        ("measurements", Value::Array(fields)),
    ]);
    let mut env = GrowthEnvelope::new(obj([
        ("support", Value::str("stand")),
        (
            "basis",
            Value::str("Sim posterior mean and marginal quantiles under assumed cruise errors"),
        ),
        ("stands", Value::Array(vec![result])),
        ("missing_stands", Value::Array(Vec::new())),
    ]));
    env.evidence_cut = Some(cut.id);
    env.realization_set = Some(set.id);
    env.spec_hash = Some(set.spec);
    env.ess = obj([
        ("mean_before_resampling", receipt.ess[0].1.to_value()),
        (
            "by_draw",
            Value::Array(
                set.draws()
                    .iter()
                    .zip(&receipt.per_r_ess_before[0].1)
                    .map(|(draw, ess)| {
                        obj([
                            ("r", draw.r.to_value()),
                            ("before_resampling", ess.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]);
    Ok(env)
}
