//! Read-only physical projection of the verified conditional tree lists.
use super::*;
use fforest_market::regime::compile::{
    PosteriorRegimeProjection, PosteriorRegimeRequest, RegimeProduction, project_posterior_regime,
};

fn quantity<T>(q: &RegimeProduction<T>, value: impl Fn(&T) -> Value) -> Value {
    let products = PRODUCTS
        .iter()
        .enumerate()
        .map(|(i, product)| {
            obj([
                ("product", product.to_value()),
                ("standing_ft3_ac", value(&q.terminal.by_product_ft3_ac[i])),
                ("removed_ft3_ac", value(&q.removed_by_product_ft3_ac[i])),
                (
                    "production_ft3_ac",
                    value(&q.production_by_product_ft3_ac[i]),
                ),
            ])
        })
        .collect();
    obj([
        ("trees_per_acre", value(&q.terminal.trees_per_acre)),
        ("basal_area_ft2_ac", value(&q.terminal.basal_area_ft2_ac)),
        ("standing_ft3_ac", value(&q.terminal.volume_ft3_ac)),
        ("removed_ft3_ac", value(&q.removed_ft3_ac)),
        ("production_ft3_ac", value(&q.production_ft3_ac)),
        ("by_product", Value::Array(products)),
    ])
}

fn uncertainty(b: &InventoryBand) -> Value {
    obj([
        ("mean", b.mean.to_value()),
        ("p05", b.p05.to_value()),
        ("p50", b.p50.to_value()),
        ("p95", b.p95.to_value()),
    ])
}

pub(crate) fn project(
    args: &Invocation,
    base: &Path,
    world: &WorldKind,
    cut_id: EvidenceCutId,
    horizon: u16,
    currency: PhysicalCurrency,
) -> Result<Option<Value>, Failure> {
    let stand = StandId::new(args.required("--stand")?).map_err(bad)?;
    let doc = stand_doc(base, &stand)?;
    if doc.get("posterior").is_none() {
        return Ok(None);
    }
    if currency != PhysicalCurrency::Cubic {
        return Err(Failure::usage(
            "posterior projections currently require cubic currency",
        ));
    }
    let input = Opening {
        args,
        base,
        world,
        stand: &stand,
        doc: &doc,
        cut_id,
    };
    let Compiled {
        mut env,
        input_digest,
        projections: [projected],
    } = compile(input, horizon, [args.required("--regime")?])?;
    let settings = field(&doc, "projection")?;
    let opening = env.payload;
    let mut draws = Vec::with_capacity(projected.draws.len());
    for draw in &projected.draws {
        let mut particles = Vec::with_capacity(draw.particles.len());
        for path in &draw.particles {
            let column = &path.column;
            let witnesses = column
                .step_witnesses
                .iter()
                .zip(&column.step_storage_adjustments_cuft_ac)
                .map(|(step, storage)| witness(step, storage))
                .collect::<Result<Vec<_>, _>>()?;
            particles.push(obj([
                ("particle", path.particle.to_value()),
                ("conditional_weight", path.weight.to_value()),
                ("column_ref", column.column_ref.to_value()),
                ("terminal_state", column.terminal_state.to_value()),
                (
                    "quantities",
                    quantity(&path.quantities, Canonical::to_value),
                ),
                ("validity", column.validity.to_value()),
                ("events", column.events.to_value()),
                ("cash_events", column.cash.to_value()),
                ("obligations", column.obligations.to_value()),
                ("step_witnesses", Value::Array(witnesses)),
            ]));
        }
        draws.push(obj([
            ("r", draw.realization.to_value()),
            ("mean", quantity(&draw.mean, Canonical::to_value)),
            ("particles", Value::Array(particles)),
        ]));
    }
    let payload = obj([
        ("stand", stand.to_value()),
        ("world", projected.world.to_value()),
        ("landbase", projected.landbase.to_value()),
        ("as_of", projected.as_of.to_value()),
        ("belief", projected.belief.to_value()),
        ("opening_projection", projected.projection.to_value()),
        ("cut", cut_id.to_value()),
        ("regime", projected.regime.to_value()),
        ("horizon_y", horizon.to_value()),
        ("currency", currency.to_value()),
        ("priced", false.to_value()),
        ("input_digest", input_digest.to_value()),
        ("assumptions", settings.clone()),
        ("opening", opening),
        ("draws", Value::Array(draws)),
        ("production", quantity(&projected.pooled, uncertainty)),
        ("product_order", PRODUCTS.to_vec().to_value()),
        ("balance_unit", Value::str("ft3/ac")),
        (
            "qualification",
            Value::str("inventory uncertainty under common supplied Sim growth rates"),
        ),
        ("validity_basis", Value::str("compiled_particle_boundaries")),
        (
            "charged_stand_years",
            projected.charged_stand_years.to_value(),
        ),
        (
            "charged_solver_iters",
            projected.charged_solver_iters.to_value(),
        ),
    ]);
    let digest = Digest32::derive(
        "fforest.forest.posterior-projection",
        &canonical::encode(&payload).map_err(bad)?,
    );
    let Value::Object(mut fields) = payload else {
        unreachable!("projection payload is an object");
    };
    fields.push(("receipt_digest".to_owned(), digest.to_value()));
    env.payload = Value::Object(fields);
    env.next_actions = vec![format!(
        "fforest forest inventory show --stand {} --quantity ba,tpa,vol --support stand",
        stand.as_str()
    )];
    Ok(Some(env.to_value()))
}

/// The envelope describes the common opening and validity across both
/// projections. No output columns or new cruise evidence are persisted.
pub struct SimPosteriorPair {
    pub source: Value,
    pub projections: [PosteriorRegimeProjection; 2],
}

/// Compile both decisions from one read of the stand, journal and cards.
pub fn sim_posterior_pair(
    base: &Path,
    selector: &str,
    stand: &StandId,
    horizon: &str,
    regimes: [&str; 2],
) -> Result<SimPosteriorPair, Failure> {
    let args = Invocation {
        world: Some(selector.to_owned()),
        flags: BTreeMap::new(),
        positionals: Vec::new(),
    };
    let world = resolve_forest_world(&args, base)?;
    let doc = stand_doc(base, stand)?;
    let input = Opening {
        args: &args,
        base,
        world: &world,
        stand,
        doc: &doc,
        cut_id: read(&doc, "cut")?,
    };
    let horizon = parse_horizon_years(horizon)?;
    let Compiled {
        mut env,
        input_digest,
        projections,
    } = compile(input, horizon, regimes)?;
    env.payload = obj([
        ("world", world.to_value()),
        ("landbase", projections[0].landbase.to_value()),
        ("opening", env.payload),
        ("input_digest", input_digest.to_value()),
        ("assumptions", field(&doc, "projection")?.clone()),
        ("horizon_y", horizon.to_value()),
        ("validity_basis", Value::str("compiled_particle_boundaries")),
        (
            "qualification",
            Value::str("inventory uncertainty under common supplied Sim growth rates"),
        ),
    ]);
    Ok(SimPosteriorPair {
        source: env.to_value(),
        projections,
    })
}

struct Opening<'a> {
    args: &'a Invocation,
    base: &'a Path,
    world: &'a WorldKind,
    stand: &'a StandId,
    doc: &'a Value,
    cut_id: EvidenceCutId,
}

struct Compiled<const N: usize> {
    env: GrowthEnvelope,
    input_digest: Digest32,
    projections: [PosteriorRegimeProjection; N],
}

fn compile<const N: usize>(
    input: Opening<'_>,
    horizon: u16,
    regimes: [&str; N],
) -> Result<Compiled<N>, Failure> {
    let Opening {
        args,
        base,
        world,
        stand,
        doc,
        cut_id,
    } = input;
    if !(1..=200).contains(&horizon) {
        return Err(bad("posterior projection horizon must be 1..=200 years"));
    }
    let settings = field(doc, "projection")?;
    canonical::require_fields(
        settings,
        &[
            "meta",
            "calendar",
            "class_key",
            "climate_class",
            "member",
            "supports_counterfactual_covariates",
            "rates",
            "validity",
            "survival",
        ],
    )
    .map_err(bad)?;
    let snapshot = read_cut(base, cut_id, world)?;
    let landbase = fforest_landbase::load(
        &read_input(&base.join("forest/landbase.lb1"))?,
        &snapshot.0.landbase,
    )?;
    let (mut env, _, set, posterior) = replay(
        base,
        doc,
        world,
        stand,
        &snapshot,
        &landbase,
        &[Value::str("tpa"), Value::str("ba"), Value::str("vol")],
    )?;
    let meta: StandMeta = read(settings, "meta")?;
    if meta.site.site_index != read(field(doc, "posterior")?, "site_claim")? {
        return Err(bad(
            "projection site claim differs from the posterior prior",
        ));
    }
    let calendar: GrowthCalendar = read(settings, "calendar")?;
    let start_year = calendar.growth_year_of(meta.at.to_civil().0).map_err(bad)?;
    let class: String = read(settings, "class_key")?;
    let climate: String = read(settings, "climate_class")?;
    if class.trim().is_empty() || climate.trim().is_empty() {
        return Err(bad("empty projection class"));
    }
    let editions = SimEditionTable::load_builtin()?;
    let mut checked = Vec::with_capacity(N);
    for raw in regimes {
        let regime = parse_digest(raw.strip_prefix("R-").unwrap_or(raw))?;
        let spec = decode_spec(&read_input(
            &base
                .join("forest/regimes")
                .join(format!("{}.json", regime.to_hex())),
        )?)?;
        if spec.id.0 != regime || spec.currency != RegimeCurrency::Physical(PhysicalCurrency::Cubic)
        {
            return Err(bad("projection regime identity or currency mismatch"));
        }
        let legality = check_regime_legality(&spec, world, &editions)?;
        if checked
            .iter()
            .any(|(other, _): &(RegimeSpec, LegalityReceipt)| other.id == spec.id)
        {
            return Err(bad("expected distinct prescriptions"));
        }
        checked.push((spec, legality));
    }
    let cards = load_card_set(args, base)?;
    let input_digest = Digest32::derive(
        "fforest.forest.posterior-input",
        &canonical::encode(doc).map_err(bad)?,
    );
    let survival = survival(settings, input_digest)?;
    let validity: GrowthValidity = read(settings, "validity")?;
    let rates = field(settings, "rates")?;
    let realizations: Vec<_> = set.draws().iter().map(|d| d.r).collect();
    let ctx = CompileContext {
        world: world.clone(),
        landbase_id: snapshot.0.landbase,
        landbase: &landbase,
        calendar,
        start_year,
        horizon_years: horizon,
        realizations: &realizations,
        active_member: read(settings, "member")?,
        supports_counterfactual_covariates: read(settings, "supports_counterfactual_covariates")?,
        member_validity: &validity,
        growth_rates: AnnualGrowthRates {
            dds_in2_5y: real(rates, "dds_in2_5y")?,
            bark_ratio: real(rates, "bark_ratio")?,
            height_increment_ft_5y: real(rates, "height_increment_ft_5y")?,
            mortality_probability_5y: read(rates, "mortality_probability_5y")?,
        },
        editions: &editions,
        cards: &cards,
        survival: &survival,
    };
    let word: u32 = read(field(doc, "posterior")?, "kernel_word")?;
    let (_, seed) = fforest_core::rand::seed_root(&format!("forest/stand-prior/v1/{word}"), word);
    let ctl = KernelCtl {
        seed,
        now: snapshot.0.as_of,
        budget: WorkBudget {
            stand_years: 102_400,
            solver_iters: 2_000_000,
        },
        determinism: DeterminismClass::DeterministicPerIsa,
        cancel: &NeverCancel,
    };
    let mut projections = Vec::with_capacity(N);
    let mut out = 0i64;
    let mut boundaries = 0i64;
    for (spec, legality) in checked {
        let request = PosteriorRegimeRequest {
            spec: &spec,
            legality: &legality,
            meta: &meta,
            class_key: &class,
            climate_class: &climate,
            observations: &[],
            thinning_endogenous_release: None,
        };
        let projected =
            project_posterior_regime(&ctl, &set, &posterior, &request, &ctx).map_err(|err| {
                match err {
                    KernelStop::Refused(r) => Failure::from(r),
                    other => Failure {
                        code: None,
                        exit: other.exit().0,
                        locator: Some("forest.posterior.projection".to_owned()),
                        detail: format!("posterior projection stopped: {other}"),
                        role_required: None,
                    },
                }
            })?;
        for path in projected.draws.iter().flat_map(|d| &d.particles) {
            let column = &path.column;
            if column.step_witnesses.len() != column.step_storage_adjustments_cuft_ac.len() {
                return Err(bad("posterior projection witness/storage mismatch"));
            }
            boundaries += i64::try_from(column.step_witnesses.len()).map_err(bad)?;
            out += column
                .validity
                .out
                .iter()
                .map(|(_, n)| i64::from(*n))
                .sum::<i64>();
        }
        projections.push(projected);
    }
    env.validity_in = out == 0;
    env.validity_out_share = Ratio::new(out, boundaries).map_err(bad)?;
    Ok(Compiled {
        env,
        input_digest,
        projections: projections
            .try_into()
            .map_err(|_| bad("incomplete prescription set"))?,
    })
}
