use fforest_core::{
    ids::{
        Digest32, EvidenceCutId, FamilyDigest, HostId, RealizationIdx, RealizationSetId, RegimeId,
        SpecHash, StandId, TruthCommitment, WorldId, WorldKind,
    },
    time::{CivilDate, ForestTime},
    units::{ExactQty, ProductClass, QtyValue},
};
use fforest_growth::{
    cards::{TreatmentKind, UNIT_DIMENSIONLESS},
    state::ProductVec,
};
use fforest_landbase::UNIT_SQUARE_METRE;
use fforest_market::{
    regime::{CashEvent, CashItem, StandBeliefRef, UNIT_CUFT_PER_ACRE},
    value::stand_cash::*,
};

pub fn at(year: i32) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, 1, 1).unwrap(), 0).unwrap()
}

pub struct Parcel {
    pub a: StandPath,
    pub b: StandPath,
    pub area: ExactQty,
    pub terms: StandTerms,
    stock: StockMarks,
}

impl Parcel {
    // One active offer and a genuine idle alternative. The nearest whole
    // cm² below an acre keeps a four-cent cost just under four cents.
    pub fn new(i: u8, cost_at: i32, receipt_at: i32, receipt: u32) -> Self {
        let id = |k| Digest32([k; 32]);
        let event = |year, item, unit, v| CashEvent {
            at: at(year),
            item,
            qty: QtyValue {
                unit,
                v,
                bases: Default::default(),
            },
        };
        let b = StandPath {
            column: id(2 * i),
            regime: RegimeId(id(210)),
            world: WorldKind::Sim {
                world: WorldId(id(211)),
                truth: TruthCommitment::new(
                    FamilyDigest(id(212)),
                    id(213),
                    vec![],
                    HostId::new("property-cash").unwrap(),
                )
                .unwrap(),
            },
            belief: StandBeliefRef {
                stand: StandId::new(format!("S{i}")).unwrap(),
                cut: EvidenceCutId(id(214)),
                spec: SpecHash(id(215)),
                set: RealizationSetId(id(216)),
            },
            realization: RealizationIdx(0),
            horizon_years: 3,
            terminal_at: at(2029),
            events: vec![event(2029, CashItem::Carry, UNIT_DIMENSIONLESS, 3.)],
            removals: vec![ProductVec::ZERO; 4],
        };
        let mut a = StandPath {
            column: id(2 * i + 1),
            regime: RegimeId(id(217)),
            ..b.clone()
        };
        a.events.push(event(
            cost_at,
            CashItem::Treatment(TreatmentKind::Thin),
            UNIT_DIMENSIONLESS,
            1.,
        ));
        if receipt > 0 {
            a.events.push(event(
                receipt_at,
                CashItem::Removal {
                    product: ProductClass::Sawlog,
                },
                UNIT_CUFT_PER_ACRE,
                f64::from(receipt),
            ));
            a.removals[(receipt_at - 2026) as usize].0[0] = f64::from(receipt);
        }
        let stock = StockMarks::new(
            [(a.column, ProductVec::ZERO), (b.column, ProductVec::ZERO)],
            &[],
            0,
        )
        .unwrap();
        let terms = StandTerms {
            cents_per_ccf: vec![(ProductClass::Sawlog, 100)],
            thin_cents_per_acre: 4,
            plant_cents_per_tree: 0,
            obligation_cents_per_acre: 0,
            carry: AnnualCarry::Excluded,
            terminal_cents_per_acre: stock.amounts(),
            rate_bps: 0,
        };
        Self {
            a,
            b,
            area: ExactQty::new(40_468_564, 4, UNIT_SQUARE_METRE),
            terms,
            stock,
        }
    }

    pub fn offer(&self) -> MappedPair<'_> {
        MappedPair {
            area: self.area,
            a: &self.a,
            b: &self.b,
            terms: &self.terms,
            stock: &self.stock,
        }
    }

    pub fn choose(&self, active: bool) -> (StandId, RegimeId, Digest32) {
        let s = if active { &self.a } else { &self.b };
        (s.belief.stand.clone(), s.regime, s.column)
    }
}

pub fn funds(opening_cents: u64, floor_cents: u64) -> PropertyFunding {
    PropertyFunding {
        opening_cents,
        floor_cents,
    }
}
