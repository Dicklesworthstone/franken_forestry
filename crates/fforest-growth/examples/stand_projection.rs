//! Synthetic ADR-GROW-07 projection with explicit member inputs and units.

use fforest_core::ids::{Digest32, LandbaseId, MemberId, RegionId, StandId, TenantId, WorldKind};
use fforest_core::time::{DayOfYear, ForestTime, GrowthCalendar};
use fforest_growth::projection::{BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, StepContext};
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};

fn main() {
    let key = TreeListKey {
        realization: 0,
        particle: 0,
        stand: StandId::new("synthetic-pine").unwrap(),
    };
    let ctx = StepContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("projection-demo").unwrap(),
        },
        landbase: LandbaseId(Digest32([1; 32])),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(),
            RegionId::new("demo").unwrap(),
        )
        .unwrap(),
        from: ForestTime::EPOCH,
        list: key.clone(),
    };
    let tree = TreeRecord {
        rec_id: 1,
        species: 131,
        dbh_in: 10.,
        ht_ft: 20.,
        tpa: 100.,
        cr_pct: 50,
        origin: PackedOrigin::new(TreeOrigin::Planted, 0).unwrap(),
        defect: 0,
        damage: 0,
    };
    let slab = WorldTreeSlab::new(vec![(key, vec![tree])]).unwrap();

    // 5 in inside bark -> 10 in after five years; yearly survival 0.8.
    let terms = FiveYearTerms {
        rec_id: 1,
        dds_in2: 75.,
        bark_ratio: 0.5,
        height_increment_ft: 10.,
        mortality_probability: 1. - 0.8_f64.powi(5),
    };
    let member = BoundFiveYearTerms::bind(
        &slab,
        ctx.clone(),
        MemberId::new("synthetic").unwrap(),
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
        vec![terms],
    )
    .unwrap();
    let projection = member.project(&slab, &ctx, 1).unwrap();
    let s = projection.summary;
    println!(
        "Synthetic one-year projection, DBH {:.1} → {:.1} in",
        tree.dbh_in, projection.trees[0].dbh_in
    );
    println!(
        "Trees/ac: {:.2} opening - {:.2} mortality = {:.2} closing",
        s.opening_tpa, s.mortality_tpa, s.closing_tpa
    );
    println!(
        "Basal area (ft²/ac): {:.2} opening + {:.2} gross growth - {:.2} mortality = {:.2} closing",
        s.opening_ba_ft2_ac, s.gross_growth_ba_ft2_ac, s.mortality_ba_ft2_ac, s.closing_ba_ft2_ac
    );
}
