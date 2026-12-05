//! Explicit synthetic inputs for the harvest/bucking example and regressions.

use fforest_core::{
    ids::{
        Digest32, EvidenceRef, LandbaseId, MarketNodeId, MethodEditionId, RegionId, SpeciesId,
        StandId, TenantId, WorldKind,
    },
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, TaxBasis, wide::WideFrac,
    },
    time::{DayOfYear, ForestTime, GrowthCalendar},
    units::{
        Basis, EvidenceClass, MassGreen, MeasUnit, MeasurandId, MeasuredQty, ProductClass,
        QuantityKind, Ratio, UnitRegistry,
    },
};
use fforest_growth::{
    harvest::{
        HarvestLimits, HarvestPrescription, HarvestRequest, PreparedHarvest, WasteDisposition,
        prepare_harvest,
    },
    projection::StepContext,
    state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab},
};
use fforest_market::{
    market::{
        WorldConditionId,
        products::{LogFacts, ProductEvidence, ProductRegistration, ProductRegistry, ProductSpec},
    },
    woodflow::{
        bucking::{
            BuckingContext,
            merchandising::{CandidatePrice, LogCandidate, WasteCut},
        },
        harvest_bucking::{HarvestProfileBatch, HarvestProfileStation, HarvestStemProfile},
    },
};

pub fn id(n: u8) -> Digest32 {
    Digest32([n; 32])
}
pub fn proof(n: u8) -> ProductEvidence {
    ProductEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
pub fn context() -> StepContext {
    StepContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("harvest-bucking-fixture").unwrap(),
        },
        landbase: LandbaseId(id(21)),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(),
            RegionId::new("south").unwrap(),
        )
        .unwrap(),
        from: ForestTime::EPOCH,
        list: TreeListKey {
            realization: 3,
            particle: 1,
            stand: StandId::new("north").unwrap(),
        },
    }
}
pub fn tree(rec_id: u32, tpa: f32) -> TreeRecord {
    TreeRecord {
        rec_id,
        species: 131,
        origin: PackedOrigin::new(TreeOrigin::Planted, 125).unwrap(),
        dbh_in: 12.,
        ht_ft: 20.,
        tpa,
        cr_pct: 55,
        defect: 0,
        damage: 0,
    }
}
pub fn slab(rows: Vec<TreeRecord>) -> WorldTreeSlab {
    WorldTreeSlab::new(vec![(context().list, rows)]).unwrap()
}
pub fn prepare(slab: &WorldTreeSlab, prescription: HarvestPrescription) -> PreparedHarvest {
    prepare_harvest(
        slab,
        HarvestRequest {
            context: context(),
            prescription,
            waste: WasteDisposition::LeaveOnSite,
            source: id(31),
            limits: HarvestLimits::default(),
        },
    )
    .unwrap()
}

pub struct Fixture {
    pub units: UnitRegistry,
    pub bases: MoneyBasisBook,
    pub currencies: FaUnitScales,
    pub usd: FaUnitRef,
    pub basis: MoneyBasisId,
    pub measure: MeasurandId,
    pub products: ProductRegistry,
}
impl Fixture {
    pub fn new() -> Self {
        let units = UnitRegistry::embedded().unwrap();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([(usd.clone(), 2)]).unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let measure = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("harvest.fixture-scale-v1").unwrap(),
            MassGreen::tags(),
        )
        .unwrap();
        let products = ProductRegistry::new(
            vec![ProductRegistration {
                name: "saw".into(),
                quantity_unit: MeasUnit(4),
                evidence: proof(1),
                spec: ProductSpec {
                    class: ProductClass::Sawlog,
                    species: vec![],
                    grade: None,
                    min_sed_mm: Some(180),
                    max_sed_mm: Some(450),
                    max_butt_dib_mm: Some(550),
                    min_len_mm: Some(500),
                    basis: measure.clone(),
                    material: None,
                    sku: None,
                },
            }],
            &units,
        )
        .unwrap();
        Self {
            units,
            bases,
            currencies,
            usd,
            basis,
            measure,
            products,
        }
    }
    pub fn economics(&self) -> BuckingContext<'_> {
        BuckingContext {
            condition: WorldConditionId(id(90)),
            quantities: &self.units,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }
    pub fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }
    pub fn quantity(&self, n: i128) -> MeasuredQty {
        MeasuredQty::from_fraction(
            WideFrac::integer(n),
            MeasUnit(4),
            self.measure.clone(),
            &self.units,
        )
        .unwrap()
    }
    pub fn area(&self, n: i128) -> MeasuredQty {
        MeasuredQty::from_fraction(
            WideFrac::integer(n),
            MeasUnit(9),
            MeasurandId::new(
                QuantityKind::Area,
                MethodEditionId::new("harvest.fixture-area-v1").unwrap(),
                Default::default(),
            )
            .unwrap(),
            &self.units,
        )
        .unwrap()
    }
    pub fn profile(&self, row: TreeRecord) -> HarvestStemProfile {
        let stations: Vec<_> = [
            (0, 350),
            (1000, 300),
            (2000, 250),
            (3000, 220),
            (4000, 200),
            (6096, 0),
        ]
        .into_iter()
        .map(
            |(height_mm, diameter_inside_bark_mm)| HarvestProfileStation {
                height_mm,
                diameter_inside_bark_mm,
            },
        )
        .collect();
        let mut logs = Vec::new();
        let mut prices = Vec::new();
        for (n, from, to, value) in [
            (1, 0, 1000, 700),
            (2, 0, 2000, 1800),
            (3, 0, 3000, 2300),
            (4, 1000, 4000, 2200),
            (5, 2000, 4000, 800),
            (6, 3000, 4000, 0),
        ] {
            let diameter = |height| {
                stations
                    .iter()
                    .find(|s| s.height_mm == height)
                    .unwrap()
                    .diameter_inside_bark_mm
            };
            logs.push(LogCandidate {
                id: id(n),
                from_mm: from,
                to_mm: to,
                trim_mm: 0,
                kerf_mm: 0,
                quantity: self.quantity(1),
                facts: LogFacts {
                    species: SpeciesId::new("pine").unwrap(),
                    sed_mm: diameter(to),
                    butt_dib_mm: diameter(from),
                    len_mm: to - from,
                    sweep_mm_m: None,
                    defect_fraction: Some(Ratio::ZERO),
                    moisture: None,
                    quality_edition: None,
                    visual_grade: None,
                    structural_grade: None,
                    treatment_use_cat: None,
                    retention: None,
                    penetration: None,
                    acceptance: None,
                    certification: vec![],
                    evidence: proof(2),
                },
            });
            prices.push(CandidatePrice {
                candidate: id(n),
                product: self.products.named("saw").unwrap().id(),
                outlet: MarketNodeId::new("mill").unwrap(),
                gross: self.money(value + 300),
                haul: self.money(200),
                processing: self.money(100),
                evidence: proof(3),
            });
        }
        HarvestStemProfile {
            opening: row,
            species: SpeciesId::new("pine").unwrap(),
            stations,
            logs,
            prices,
            waste: vec![WasteCut {
                id: id(77),
                from_mm: 4000,
                to_mm: 6096,
                quantity: self.quantity(1),
                netback: self.money(0),
                evidence: proof(5),
            }],
            evidence: proof(4),
        }
    }
    pub fn batch(&self, cut: &PreparedHarvest) -> HarvestProfileBatch {
        HarvestProfileBatch {
            context: context(),
            opening: cut.preview().opening,
            stand_acres: self.area(20),
            evidence: proof(6),
            profiles: cut
                .preview()
                .removals
                .iter()
                .map(|r| self.profile(r.opening))
                .collect(),
        }
    }
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}
