use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::EvidenceClass;
use fforest_growth::harvest::{HarvestLimits, HarvestPrescription, HarvestRequest, WasteDisposition, prepare_harvest};
use fforest_growth::projection::{BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, StepContext};
use fforest_growth::regen::*;
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

fn date(year: i32) -> CivilDate { CivilDate::new(year, 1, 1).unwrap() }
fn instant(year: i32) -> ForestTime { ForestTime::from_civil(date(year), 0).unwrap() }
fn context() -> StepContext {
    StepContext {
        world: WorldKind::Shadow { tenant: TenantId::new("regen-fixture").unwrap() },
        landbase: LandbaseId(Digest32([4; 32])),
        calendar: GrowthCalendar::new(DayOfYear::new(1, 1).unwrap(), RegionId::new("south").unwrap()).unwrap(),
        from: instant(2030),
        list: TreeListKey { realization: 3, particle: 1, stand: StandId::new("north").unwrap() },
    }
}
fn evidence(n: u8) -> PlantingEvidence {
    PlantingEvidence { source: Digest32([n; 32]), class: EvidenceClass::Assumed }
}
fn row(species: &str, stock: Option<StockClass>, survival: f64) -> SurvivalRow {
    SurvivalRow { group: species.into(), site_prep: "None".into(), stock,
        first_year_survival: survival, stock_dbh_in: 0.5, stock_ht_ft: 4., stock_cr_pct: 80 }
}
fn table(rows: Vec<SurvivalRow>) -> SurvivalTable {
    SurvivalTable::new(evidence(8), vec![], rows).unwrap()
}
fn entry(step_idx: u32, species: u16, tpa: f64, stock: StockClass) -> PlantingEntry {
    PlantingEntry { step_idx, species, trees_per_acre: tpa, stock }
}
fn request(entries: Vec<PlantingEntry>) -> PlantingRequest {
    PlantingRequest { context: context(), event: Digest32([7; 32]), evidence: evidence(9),
        planted_at: instant(2029), planted_on: date(2029), established_on: date(2030),
        spec: PlantingSpec { entries, site_prep: "None".into() }, limits: PlantingLimits::default() }
}
fn simple_request() -> PlantingRequest {
    request(vec![entry(4, 131, 500., StockClass::BareRootCmc)])
}
fn old_tree(rec_id: u32, tpa: f32) -> TreeRecord {
    TreeRecord { rec_id, species: 131, origin: PackedOrigin::new(TreeOrigin::Natural, 90).unwrap(),
        dbh_in: 12., ht_ft: 60., tpa, cr_pct: 50, defect: 7, damage: 9 }
}
fn slab(rows: Vec<TreeRecord>) -> WorldTreeSlab {
    WorldTreeSlab::new(vec![(context().list, rows)]).unwrap()
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 2e-13 * a.abs().max(b.abs()).max(1.), "{a} != {b}");
}

#[test]
fn regen_planting_cohort_survival_card_and_stock_override() {
    let s = slab(vec![]);
    let table = table(vec![row("131", None, 0.5),
        row("131", Some(StockClass::ContainerizedVarietal), 0.75), row("111", None, 1.)]);
    let pending = prepare_planting(&s, request(vec![
        entry(30, 131, 400., StockClass::BareRootCmc),
        entry(10, 111, 100., StockClass::NaturalSeedling),
        entry(20, 131, 200., StockClass::ContainerizedVarietal),
    ]), &table).unwrap();
    let report = pending.preview();
    assert_eq!(report.cohorts.len(), 3);
    let rows: Vec<_> = report.cohorts.iter().map(|c| (c.entry.step_idx, c.record.tpa)).collect();
    assert_eq!(rows, vec![(10, 100.), (20, 150.), (30, 200.)]);
    for (i, cohort) in report.cohorts.iter().enumerate() {
        assert_eq!(cohort.record.rec_id, 8_519_680 + i as u32);
        assert_eq!(cohort.record.origin.origin(), TreeOrigin::Planted);
        assert_eq!(cohort.record.origin.cohort(), 129); // Planted in 2029, enters in 2030.
        assert_eq!(cohort.record.dbh_in, 0.5);
        assert_eq!(cohort.record.ht_ft, 4.);
        assert_eq!(cohort.record.cr_pct, 80);
    }
    assert_eq!(report.summary.planted_tpa, 700.);
    assert_eq!(report.summary.establishment_loss_tpa, 250.);
    assert_eq!(report.summary.stored_surviving_tpa, 450.);
    assert_eq!(report.summary.packing_tpa, 0.);
    assert_eq!(report.survival_evidence, evidence(8));
    assert_eq!(report.request.evidence, evidence(9));
    assert_eq!(report.survival_table, table.digest());
}

#[test]
fn regen_planting_cohort_staged_not_visible_and_rebuild_canonical() {
    let ctx = context();
    let mut other = ctx.list.clone(); other.stand = StandId::new("south").unwrap();
    let prior = old_tree(1, 0.);
    let neighbour = old_tree(2, 90.);
    let mut s = WorldTreeSlab::new(vec![(other.clone(), vec![neighbour]), (ctx.list.clone(), vec![prior])]).unwrap();
    let before = s.digest();
    let pending = prepare_planting(&s, simple_request(), &table(vec![row("131", None, 0.8)])).unwrap();
    let additions: Vec<_> = pending.preview().cohorts.iter().map(|c| c.record).collect();
    assert_eq!(s.digest(), before);
    assert_eq!(s.stand(&ctx.list).unwrap().record_ids(), &[1]);
    let closing = pending.preview().closing;
    let result = pending.commit(&mut s, &ctx).unwrap();
    assert_eq!(result.closing, closing);
    assert_ne!(result.opening, result.closing);
    assert_eq!(s.stand(&other).unwrap().records().collect::<Vec<_>>(), vec![neighbour]);
    let mut expected = vec![prior]; expected.extend(additions);
    let direct = WorldTreeSlab::new(vec![(ctx.list.clone(), expected), (other, vec![neighbour])]).unwrap();
    assert_eq!(s.digest(), direct.digest());
}

#[test]
fn regen_planting_no_group_row_refused_and_no_partial_commit() {
    let groups = vec![SpeciesGroup { name: "loblolly".into(), species: vec![131] }];
    let table = SurvivalTable::new(evidence(8), groups, vec![row("loblolly", None, 0.9)]).unwrap();
    let s = slab(vec![]);
    let before = s.digest();
    let req = request(vec![entry(1, 131, 500., StockClass::BareRootCmc), entry(2, 111, 300., StockClass::BareRootCmc)]);
    assert!(matches!(prepare_planting(&s, req, &table), Err(PlantingError::NoResponseCard { species: 111, .. })));
    let mut req = simple_request(); req.spec.site_prep = "MechanicalBed".into();
    assert!(matches!(prepare_planting(&s, req, &table), Err(PlantingError::NoResponseCard { species: 131, .. })));
    assert_eq!(s.digest(), before);
    // A stock-specific row does not become a fallback for another stock.
    let table = SurvivalTable::new(evidence(8), vec![], vec![row("131", Some(StockClass::ContainerizedVarietal), 0.8)]).unwrap();
    assert!(matches!(prepare_planting(&s, simple_request(), &table), Err(PlantingError::NoResponseCard { .. })));
}

#[test]
fn survival_table_rejects_ambiguity_and_every_malformed_row() {
    assert!(matches!(SurvivalTable::new(evidence(8), vec![], vec![row("131", None, 0.8), row("131", None, 0.9)]), Err(PlantingError::DuplicateSurvivalRow(_))));
    for probability in [f64::NAN, f64::INFINITY, -0.1, 1.1] {
        assert_eq!(SurvivalTable::new(evidence(8), vec![], vec![row("131", None, 0.8), row("111", None, probability)]).unwrap_err(), PlantingError::InvalidSurvivalValue("first_year_survival"));
    }
    let mut bad = row("111", None, 0.8); bad.stock_dbh_in = f32::NAN;
    assert_eq!(SurvivalTable::new(evidence(8), vec![], vec![bad]).unwrap_err(), PlantingError::InvalidSurvivalValue("stock_dbh_in"));
    let mut bad = row("111", None, 0.8); bad.stock_ht_ft = -1.;
    assert_eq!(SurvivalTable::new(evidence(8), vec![], vec![bad]).unwrap_err(), PlantingError::InvalidSurvivalValue("stock_ht_ft"));
    let mut bad = row("111", None, 0.8); bad.stock_cr_pct = 101;
    assert_eq!(SurvivalTable::new(evidence(8), vec![], vec![bad]).unwrap_err(), PlantingError::InvalidSurvivalValue("stock_cr_pct"));
    let groups = vec![SpeciesGroup { name: "a".into(), species: vec![131] }, SpeciesGroup { name: "b".into(), species: vec![131] }];
    assert_eq!(SurvivalTable::new(evidence(8), groups, vec![row("a", None, 0.8)]).unwrap_err(), PlantingError::AmbiguousSpecies(131));
    assert!(matches!(SurvivalTable::new(evidence(8), vec![], vec![row("0131", None, 0.8)]), Err(PlantingError::MalformedTable(_))));
    let groups = vec![SpeciesGroup { name: "a".into(), species: vec![131] }];
    assert!(matches!(SurvivalTable::new(evidence(8), groups, vec![row("b", None, 0.8)]), Err(PlantingError::MalformedTable(_))));
}

#[test]
fn prepared_planting_rejects_changed_opening_and_context_atomically() {
    let ctx = context();
    let mut s = slab(vec![old_tree(1, 100.)]);
    let table = table(vec![row("131", None, 0.8)]);
    let pending = prepare_planting(&s, simple_request(), &table).unwrap();
    let before = s.digest();
    let mut other = ctx.clone(); other.from = instant(2031);
    assert_eq!(pending.commit(&mut s, &other).unwrap_err(), PlantingError::ContextMismatch);
    assert_eq!(s.digest(), before);
    let pending = prepare_planting(&s, simple_request(), &table).unwrap();
    prepare_harvest(&s, HarvestRequest {
        context: ctx.clone(), prescription: HarvestPrescription::Proportional { removal_permille: 500 },
        waste: WasteDisposition::LeaveOnSite, source: Digest32([3; 32]), limits: HarvestLimits::default(),
    }).unwrap().commit(&mut s, &ctx).unwrap();
    let changed = s.digest();
    assert_eq!(pending.commit(&mut s, &ctx).unwrap_err(), PlantingError::OpeningChanged);
    assert_eq!(s.digest(), changed);
}

#[test]
fn repeat_batch_refused_even_when_establishment_survival_is_zero() {
    for probability in [0., 0.8] {
        let ctx = context();
        let mut s = slab(vec![]);
        let table = table(vec![row("131", None, probability)]);
        let a = prepare_planting(&s, simple_request(), &table).unwrap();
        let b = prepare_planting(&s, simple_request(), &table).unwrap();
        a.commit(&mut s, &ctx).unwrap();
        let before = s.digest();
        assert_eq!(b.commit(&mut s, &ctx).unwrap_err(), PlantingError::OpeningChanged);
        assert_eq!(prepare_planting(&s, simple_request(), &table).unwrap_err(), PlantingError::ExistingBatch(2030));
        assert_eq!(s.digest(), before);
        assert_eq!(s.stand(&ctx.list).unwrap().record_ids().len(), 1);
    }
}

#[test]
fn dates_require_an_elapsed_first_year_without_guessing_365_days() {
    let s = slab(vec![]);
    let table = table(vec![row("131", None, 0.8)]);
    let mut req = simple_request(); req.planted_at = req.context.from;
    assert_eq!(prepare_planting(&s, req, &table).unwrap_err(), PlantingError::InvalidEstablishmentBoundary);
    let mut req = simple_request(); req.established_on = date(2031);
    assert_eq!(prepare_planting(&s, req, &table).unwrap_err(), PlantingError::InvalidEstablishmentBoundary);
    let mut req = simple_request(); req.planted_on = CivilDate::new(2029, 1, 2).unwrap();
    assert_eq!(prepare_planting(&s, req, &table).unwrap_err(), PlantingError::InvalidEstablishmentBoundary);
    let mut req = simple_request(); req.planted_on = date(2028); req.established_on = date(2029);
    req.planted_at = instant(2028); req.context.from = instant(2029);
    assert_eq!((req.context.from.micros_since(req.planted_at) / 86_400_000_000) as i64, 366);
    prepare_planting(&s, req, &table).unwrap();
    // Caller-supplied local civil boundaries do not have to be UTC midnight.
    let mut req = simple_request(); req.planted_at = req.planted_at.checked_add_micros(6 * 3_600_000_000).unwrap();
    req.context.from = req.context.from.checked_add_micros(6 * 3_600_000_000).unwrap();
    prepare_planting(&s, req, &table).unwrap();
}

#[test]
fn record_namespace_limits_and_duplicate_actions_are_checked() {
    assert_eq!(record_id_for(2030, 0).unwrap(), 8_519_680);
    assert_eq!(record_id_for(18283, 65535).unwrap(), 0x3fff_ffff);
    assert_eq!(record_id_for(1899, 0).unwrap_err(), PlantingError::YearOutOfRange(1899));
    assert_eq!(record_id_for(18284, 0).unwrap_err(), PlantingError::YearOutOfRange(18284));
    assert_eq!(record_id_for(2030, 65536).unwrap_err(), PlantingError::TooManyCohorts(65537));
    let s = slab(vec![]);
    let table = table(vec![row("131", None, 0.8)]);
    let mut req = simple_request(); req.spec.entries.push(req.spec.entries[0].clone());
    assert_eq!(prepare_planting(&s, req, &table).unwrap_err(), PlantingError::DuplicateAction(4));
    for value in [f64::NAN, f64::INFINITY, -1., f64::MAX] {
        let mut req = simple_request(); req.spec.entries[0].trees_per_acre = value;
        assert_eq!(prepare_planting(&s, req, &table).unwrap_err(), PlantingError::InvalidDose(4));
    }
    let mut req = simple_request(); req.spec.entries.clear();
    assert_eq!(prepare_planting(&s, req, &table).unwrap_err(), PlantingError::EmptyPlanting);
}

#[test]
fn resource_bounds_cover_prepare_and_the_complete_rebuild_at_commit() {
    let ctx = context();
    let mut other = ctx.list.clone(); other.stand = StandId::new("other").unwrap();
    let mut s = WorldTreeSlab::new(vec![(ctx.list.clone(), vec![]), (other.clone(), vec![])]).unwrap();
    let table = table(vec![row("131", None, 0.8)]);
    let mut req = simple_request(); req.limits.max_cohorts = 0;
    assert!(matches!(prepare_planting(&s, req, &table), Err(PlantingError::ResourceLimit { resource: "cohorts", .. })));
    let mut req = simple_request(); req.limits.max_stand_records = 0;
    assert!(matches!(prepare_planting(&s, req, &table), Err(PlantingError::ResourceLimit { resource: "stand records", .. })));
    let mut req = simple_request(); req.limits.max_world_records = 1;
    let pending = prepare_planting(&s, req, &table).unwrap();
    s.add_records(vec![(other, vec![old_tree(9, 10.)])]).unwrap();
    let before = s.digest();
    assert_eq!(pending.commit(&mut s, &ctx).unwrap_err(), PlantingError::ResourceLimit { resource: "world records", requested: 2, limit: 1 });
    assert_eq!(s.digest(), before);
}

#[test]
fn packing_is_separate_from_establishment_mortality_including_underflow() {
    let s = slab(vec![]);
    let table = table(vec![row("131", None, 1. / 3.)]);
    let mut req = simple_request(); req.spec.entries[0].trees_per_acre = 1.;
    let pending = prepare_planting(&s, req.clone(), &table).unwrap();
    let summary = pending.preview().summary;
    close(summary.planted_tpa, summary.establishment_loss_tpa + summary.expected_surviving_tpa);
    assert_eq!(summary.packing_tpa, f64::from((1. / 3.) as f32) - 1. / 3.);
    assert_eq!(summary.stored_surviving_tpa, summary.expected_surviving_tpa + summary.packing_tpa);
    let tiny = SurvivalTable::new(evidence(8), vec![], vec![row("131", None, 1e-80)]).unwrap();
    let pending = prepare_planting(&s, req, &tiny).unwrap();
    assert_eq!(pending.preview().summary.expected_surviving_tpa, 1e-80);
    assert_eq!(pending.preview().summary.stored_surviving_tpa, 0.);
    assert_eq!(pending.preview().summary.packing_tpa, -1e-80);
    assert_eq!(pending.preview().cohorts.len(), 1);
}

#[test]
fn identity_is_order_independent_and_binds_all_supplied_evidence() {
    let groups = vec![SpeciesGroup { name: "pine".into(), species: vec![131, 111] }];
    let a = SurvivalTable::new(evidence(8), groups, vec![row("pine", None, 0.5), row("pine", Some(StockClass::ContainerizedVarietal), 0.8)]).unwrap();
    let groups = vec![SpeciesGroup { name: "pine".into(), species: vec![111, 131] }];
    let b = SurvivalTable::new(evidence(8), groups.clone(), vec![row("pine", Some(StockClass::ContainerizedVarietal), 0.8), row("pine", None, 0.5)]).unwrap();
    assert_eq!(a.digest(), b.digest());
    let s = slab(vec![]);
    let req = request(vec![entry(30, 131, 400., StockClass::BareRootCmc), entry(10, 111, 100., StockClass::NaturalSeedling)]);
    let mut reversed = req.clone(); reversed.spec.entries.reverse();
    let x = prepare_planting(&s, req.clone(), &a).unwrap();
    let y = prepare_planting(&s, reversed, &b).unwrap();
    assert_eq!(x.preview(), y.preview());
    let c = SurvivalTable::new(evidence(8), groups, vec![row("pine", Some(StockClass::ContainerizedVarietal), 0.9), row("pine", None, 0.5)]).unwrap();
    let z = prepare_planting(&s, req.clone(), &c).unwrap();
    assert_eq!(x.preview().closing, z.preview().closing); // Unused row changed.
    assert_ne!(x.preview().input_digest, z.preview().input_digest);
    let mut other_event = req.clone(); other_event.event = Digest32([2; 32]);
    assert_ne!(x.preview().input_digest, prepare_planting(&s, other_event, &a).unwrap().preview().input_digest);
    let mut other_source = req; other_source.evidence.class = EvidenceClass::Assertion;
    assert_ne!(x.preview().input_digest, prepare_planting(&s, other_source, &a).unwrap().preview().input_digest);
}

#[test]
fn final_harvest_replant_and_growth_never_resurrects_old_trees_or_reapplies_survival() {
    let mut ctx = context(); ctx.from = instant(2029);
    let mut s = slab(vec![old_tree(1, 100.)]);
    let cut = prepare_harvest(&s, HarvestRequest {
        context: ctx.clone(), prescription: HarvestPrescription::FinalHarvest { retention_permille: 0 },
        waste: WasteDisposition::LeaveOnSite, source: Digest32([3; 32]), limits: HarvestLimits::default(),
    }).unwrap().commit(&mut s, &ctx).unwrap();
    assert_eq!(cut.summary.removed_tpa, 100.);
    assert_eq!(s.stand(&ctx.list).unwrap().trees_per_acre(), &[0.]);
    // No surviving trees need advancing over the establishment year. At its
    // end, insert the supplied age-one result: 500 planted, 100 establishment
    // deaths, 400 survivors. This is explicitly later than the planting event.
    ctx.from = instant(2030);
    let result = prepare_planting(&s, simple_request(), &table(vec![row("131", None, 0.8)])).unwrap().commit(&mut s, &ctx).unwrap();
    assert_eq!(result.summary.stored_surviving_tpa, 400.);
    let terms = s.stand(&ctx.list).unwrap().records().map(|r| FiveYearTerms {
        rec_id: r.rec_id, dds_in2: if r.tpa == 0. { 0. } else { 2. }, bark_ratio: 1.,
        height_increment_ft: if r.tpa == 0. { 0. } else { 5. },
        mortality_probability: 1. - 0.9f64.powi(5),
    }).collect();
    let bound = BoundFiveYearTerms::bind(&s, ctx.clone(), MemberId::new("synthetic-growth").unwrap(),
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements), terms).unwrap();
    let growth = bound.advance(&mut s, &ctx, 1, instant(2031)).unwrap();
    close(growth.projection.summary.opening_tpa, 400.);
    close(growth.projection.summary.mortality_tpa, 40.);
    close(growth.storage.closing_tpa, 360.);
    let rows = s.stand(&ctx.list).unwrap().records().collect::<Vec<_>>();
    assert_eq!(rows[0].tpa, 0.);
    assert_eq!(rows[1].tpa, 360.); // No second factor of 0.8.
    assert_eq!(rows[1].dbh_in, 0.7);
    assert_eq!(rows[1].ht_ft, 5.);
    assert_eq!(growth.closing_context.from, instant(2031));
}
