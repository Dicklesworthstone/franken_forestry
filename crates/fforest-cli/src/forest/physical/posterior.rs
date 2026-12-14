//! Apply retained Sim cruises to one stand at one instant. Record IDs select
//! the observations. The growth kernel conditions on the actual evidence.
mod project;
use super::*;
use fforest_core::data_contract::{PackedDamage, SpeciesCode};
use fforest_core::ids::{CoverageRef, ObsModelRef, PriorSetRef};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, NeverCancel, WorkBudget};
use fforest_core::units::UnknownWhy;
use fforest_growth::families::{CoherenceMode, WorldDraw};
use fforest_growth::inventory::{
    BeliefScope, BeliefSpec, RealizationSet,
    assimilate::{AssimilateInputs, EvidenceBodies, R8Posterior, StandAssimItem, assimilate_r8},
    measurements::Measurements,
};
use fforest_growth::state::{ContentHash, PackedDefect, RecordStage, SeedRoot, StagedRecord};
use fforest_landbase::EcoCrosswalk;
use fforest_market::regime::compile::{
    InventoryBand, InventoryStock, PosteriorInventory, posterior_inventory,
};
use fforest_market::value::stand_cash::value_posterior;
pub(crate) use project::project;
pub use project::{SimPosteriorPair, sim_posterior_pair};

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

fn select(
    source: &Value,
    events: &CutEvents,
) -> Result<Vec<(Digest32, Design, TallyRef)>, Failure> {
    let many = source.get("records").is_some();
    canonical::require_fields(
        source,
        &[
            if many { "records" } else { "record" },
            "assumed_measurements",
            "model",
            "kernel_word",
            "family",
            "site_claim",
            "draws",
        ],
    )
    .map_err(bad)?;
    let selected = if many {
        rows(source, "records")?
    } else {
        std::slice::from_ref(field(source, "record")?)
    };
    // A strict subsequence allows unrelated records between observations.
    // Resampling makes it unsafe to silently reorder the user's selection.
    let mut journal = events.digests.iter();
    selected
        .iter()
        .map(|value| {
            let record = Digest32::from_value(value).map_err(bad)?;
            let &(design, tally) = events
                .active_cruises
                .get(&record)
                .ok_or_else(|| bad("expected an active CruisePlot record in the selected cut"))?;
            if !journal.any(|id| id == &record) {
                return Err(bad("expected distinct cruise records in journal order"));
            }
            Ok((record, design, tally))
        })
        .collect()
}

fn retained(base: &Path, design: Design, tally: TallyRef) -> Result<RetainedTally, Failure> {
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
    Ok(RetainedTally(tally, bytes))
}

pub(super) fn compute(
    base: &Path,
    doc: &Value,
    world: &WorldKind,
    stand: &StandId,
    snapshot: &(EvidenceCut, CutEvents),
    landbase: &fforest_landbase::Landbase,
    quantities: &[Value],
) -> Result<(GrowthEnvelope, PosteriorInventory), Failure> {
    let (env, stock, _, _) = replay(base, doc, world, stand, snapshot, landbase, quantities)?;
    Ok((env, stock))
}

fn replay(
    base: &Path,
    doc: &Value,
    world: &WorldKind,
    stand: &StandId,
    (cut, events): &(EvidenceCut, CutEvents),
    landbase: &fforest_landbase::Landbase,
    quantities: &[Value],
) -> Result<
    (
        GrowthEnvelope,
        PosteriorInventory,
        RealizationSet,
        R8Posterior,
    ),
    Failure,
> {
    let fields: &[&str] = if doc.get("projection").is_some() {
        &["world", "stand", "cut", "posterior", "projection"]
    } else {
        &["world", "stand", "cut", "posterior"]
    };
    canonical::require_fields(doc, fields).map_err(bad)?;
    if read::<WorldKind>(doc, "world")? != *world {
        return Err(Failure::refused(308, 7, "stand world mismatch"));
    }
    if !matches!(world, WorldKind::Sim { .. }) {
        return Err(Failure::refused(146, 3, "assumed stand prior requires Sim"));
    }
    if read::<StandId>(doc, "stand")? != *stand {
        return Err(bad("stand prior belongs to a different stand"));
    }
    if read::<EvidenceCutId>(doc, "cut")? != cut.id {
        return Err(bad("stand prior belongs to a different evidence cut"));
    }
    if !matches!(landbase.stand_footprint(stand.clone()), Known::Is(_)) {
        return Err(Failure::refused(
            217,
            6,
            "no stand footprint in this landbase",
        ));
    }

    let source = field(doc, "posterior")?;
    let selected = select(source, events)?;
    let registry = Measurements::parse(
        "sim/assumed_measurements.toml",
        read::<String>(source, "assumed_measurements")?.as_bytes(),
    )
    .map_err(|e| e.to_refusal())?;
    let model = registry.spec_for(&read::<String>(source, "model")?)?;
    let row = registry.resolve_complete(&model)?;
    if row.stress.is_some() || selected.iter().any(|&(_, design, _)| design != row.design) {
        return Err(bad(
            "expected matching, unstressed cruise measurement design",
        ));
    }

    let year = cut.as_of.to_civil().0.year();
    let (draws, particles) = parse_prior(source, year)?;

    // Hold the stand time and roster fixed across the selected measurements.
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
    let crosswalk = EcoCrosswalk::parse(b"")?;
    let mut previous: Option<R8Posterior> = None;
    let mut digests = Vec::with_capacity(selected.len());
    let mut history = Vec::with_capacity(selected.len());
    for &(record, design, tally) in &selected {
        let bodies = retained(base, design, tally)?;
        let item = StandAssimItem {
            stand: stand.clone(),
            evidence: Evidence::CruisePlot { design, tally },
            obs_law: model.clone(),
            site_index_ref: read(source, "site_claim")?,
            site_index_claim: Known::Unknown(UnknownWhy::NoEvidence),
            entry_year: year.try_into().map_err(bad)?,
            r8_particles: previous.is_none().then_some(particles.as_slice()),
            scale_context: None,
            lot_volumes: None,
            treemap_context: None,
            treatment_context: None,
            crew_id: None,
            treated_arm: false,
        };
        // The kernel verifies this accumulated canonical content against its
        // previous cut and rejects repeat measurements even across record IDs.
        let digest = Digest32(
            fforest_core::lift::hash::hash_bytes(
                &canonical::to_bytes(&item.evidence).map_err(bad)?,
            )
            .0,
        );
        let posterior = assimilate_r8(
            AssimilateInputs {
                cut: previous.as_ref().map_or(&initial, |p| &p.receipt().cut),
                prior_event_digests: &digests,
                as_of: cut.as_of,
                spec: &spec,
                set: &set,
                registry: &registry,
                landbase,
                crosswalk: &crosswalk,
                world,
                bodies: &bodies,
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
            previous.as_ref(),
        )?;
        let step = posterior.receipt();
        history.push(obj([
            ("record", record.to_value()),
            ("tally_digest", tally.to_value()),
            ("observation_cut", step.cut.id.to_value()),
            ("mean_before_resampling", step.ess[0].1.to_value()),
            (
                "resampled_draws",
                Value::Int(step.resampled_draws[0].1 as i128),
            ),
        ]));
        digests.push(digest);
        previous = Some(posterior);
    }
    let posterior = previous.ok_or_else(|| bad("expected at least one cruise"))?;
    let stock = posterior_inventory(&ctl, &set, &posterior).map_err(|err| match err {
        KernelStop::Refused(r) => Failure::from(r),
        other => bad(other),
    })?;
    let receipt = posterior.receipt();
    let fields = quantities
        .iter()
        .map(|q| measurement(&stock.pooled, q))
        .collect::<Result<Vec<_>, _>>()?;
    let mut summary = vec![
        ("design", row.design.to_value()),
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
    ];
    if source.get("records").is_some() {
        summary.push(("observations", Value::Array(history)));
    } else {
        let (record, _, tally) = selected[0];
        summary.extend([
            ("record", record.to_value()),
            ("tally_digest", tally.to_value()),
        ]);
    }
    let result = obj([
        ("stand", stand.to_value()),
        ("as_of", cut.as_of.to_value()),
        ("belief", stock.belief.to_value()),
        ("posterior", obj(summary)),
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
    Ok((env, stock, set, posterior))
}

/// Read a verified Sim posterior and value the same complete lists before
/// reducing them to inventory bands. No evidence or output is persisted.
pub fn sim_posterior_value(
    base: &Path,
    selector: &str,
    stand: &StandId,
    prices: &[(ProductClass, u64)],
) -> Result<Value, Failure> {
    let args = Invocation {
        world: Some(selector.to_owned()),
        flags: BTreeMap::new(),
        positionals: Vec::new(),
    };
    let world = resolve_forest_world(&args, base)?;
    let doc = stand_doc(base, stand)?;
    let snapshot = read_cut(base, read(&doc, "cut")?, &world)?;
    let landbase = fforest_landbase::load(
        &read_input(&base.join("forest/landbase.lb1"))?,
        &snapshot.0.landbase,
    )?;
    let (mut env, stock) = compute(
        base,
        &doc,
        &world,
        stand,
        &snapshot,
        &landbase,
        &[Value::str("vol")],
    )?;
    let valuation = value_posterior(&stock, prices).map_err(bad)?;
    env.payload = obj([
        ("world", world.to_value()),
        ("target", env.payload),
        ("valuation", valuation),
        (
            "basis",
            Value::str("Assumed nominal Sim stumpage before costs, taxes and financing"),
        ),
    ]);
    Ok(env.to_value())
}
