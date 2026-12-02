//! Runnable supplied-term forestry workload through the supervised runtime.
//! cargo run -p fforest-runtime --example growth_run
//!
//! Two stands, 200 records per stand, 30 annual steps, 16 paired replicates.
//! This synthetic discovery example is not a calibrated biological model,
//! a sealed gym episode, a certificate or a performance-gate measurement.

use fforest_core::ids::{
    Digest32, LandbaseId, MemberId, RealizationIdx, RealizationSpaceId, RegionId, StandId,
    TenantId, WorldKind,
};
use fforest_core::kernelctl::{
    DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget, draw_key,
};
use fforest_core::rand::{DrawIdentity, DrawLink, PhiloxKey, draw, seed_root};
use fforest_core::refusal::{REF_110, Refusal};
use fforest_core::time::{CivilDate, DayOfYear, ForestTime, GrowthCalendar};
use fforest_growth::projection::{BoundFiveYearTerms, FiveYearTerms, PartialCycleLaw, StepContext};
use fforest_growth::projection_batch::{ProjectionBatchError, StandAdvanceRequest, advance_batch};
use fforest_growth::state::{PackedOrigin, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab};
use fforest_runtime::{
    BatchCancellation, ReplicateId, ReplicatePlan, Runtime, RuntimeRefusal, run_replicates,
    run_replicates_with_cancel,
};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
struct Fixture {
    reverse_stands: bool,
}

#[derive(Clone)]
struct SuppliedGrowth;

#[derive(Debug, Eq, PartialEq)]
struct Closing {
    slab: String,
    through: ForestTime,
    stand_years: u64,
}

fn boundary(year: i32) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, 1, 1).unwrap(), 0).unwrap()
}

fn invalid() -> KernelStop {
    KernelStop::Refused(Refusal::at(REF_110, "example.supplied_growth").unwrap())
}

impl Kernel for SuppliedGrowth {
    type Input = Fixture;
    type Out = Closing;

    fn run(&self, ctl: &KernelCtl<'_>, input: &Fixture) -> Result<Closing, KernelStop> {
        if ctl.now != boundary(2020) {
            return Err(invalid());
        }
        // One meter owns the entire 30-year allowance. Each annual call gets
        // only its explicitly reserved two stand-years, never a renewed budget.
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        let mut contexts: Vec<_> = ["north", "south"]
            .into_iter()
            .map(|name| StepContext {
                world: WorldKind::Shadow {
                    tenant: TenantId::new("supplied-growth-example").unwrap(),
                },
                landbase: LandbaseId(Digest32([42; 32])),
                calendar: GrowthCalendar::new(
                    DayOfYear::new(1, 1).unwrap(),
                    RegionId::new("south").unwrap(),
                )
                .unwrap(),
                from: ctl.now,
                // Each runtime replicate owns its own slab. The replicate seed
                // supplies the outer random identity; list IDs are local to it.
                list: TreeListKey {
                    realization: 0,
                    particle: 0,
                    stand: StandId::new(name).unwrap(),
                },
            })
            .collect();
        if input.reverse_stands {
            contexts.reverse();
        }
        let mut slab = WorldTreeSlab::new(
            contexts
                .iter()
                .map(|ctx| {
                    let trees = (0..200)
                        .map(|rec_id| TreeRecord {
                            rec_id,
                            species: 131,
                            // These opening trees were planted in 2000. Packed cohorts
                            // carry the declared year offset from 1900, not a civil year.
                            origin: PackedOrigin::new(TreeOrigin::Planted, 2000 - 1900).unwrap(),
                            dbh_in: 8.0 + (rec_id % 10) as f32 * 0.5,
                            ht_ft: 50.0,
                            tpa: 0.5,
                            cr_pct: 45,
                            defect: 0,
                            damage: 0,
                        })
                        .collect();
                    (ctx.list.clone(), trees)
                })
                .collect(),
        )
        .map_err(|_| invalid())?;

        let (space, _) = seed_root("supplied-growth-example/v1", 41);
        for year in 2020..2050 {
            let allocated = WorkBudget {
                stand_years: 2,
                solver_iters: 0,
            };
            meter.charge(allocated)?;
            let now = boundary(year);
            let to = boundary(year + 1);
            let terms: Vec<_> = contexts
                .iter()
                .map(|ctx| {
                    let identity = PhiloxKey::derive(
                        &DrawIdentity {
                            space: RealizationSpaceId(space),
                            r: RealizationIdx(0),
                            family: "supplied-growth".into(),
                            member: "synthetic".into(),
                            entity: ctx.list.stand.as_str().into(),
                            link: DrawLink::None,
                        },
                        41,
                    )
                    .map_err(|_| invalid())?;
                    let key = draw_key(&ctl.seed, &identity);
                    // A declared synthetic five-year squared-diameter increment.
                    // The index is elapsed year, independent of stand/task order.
                    let dds = 2.0 + (draw(&key, (year - 2020) as u64)[0] % 100) as f32 / 100.0;
                    let rows = slab
                        .stand(&ctx.list)
                        .unwrap()
                        .record_ids()
                        .iter()
                        .map(|&rec_id| FiveYearTerms {
                            rec_id,
                            dds_in2: dds,
                            bark_ratio: 0.9,
                            height_increment_ft: 5.0,
                            mortality_probability: 0.1,
                        })
                        .collect();
                    BoundFiveYearTerms::bind(
                        &slab,
                        ctx.clone(),
                        MemberId::new("synthetic").unwrap(),
                        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
                        rows,
                    )
                    .map_err(|_| invalid())
                })
                .collect::<Result<_, _>>()?;
            let requests: Vec<_> = terms
                .iter()
                .zip(&contexts)
                .map(|(terms, context)| StandAdvanceRequest {
                    terms,
                    context,
                    years: 1,
                    to,
                })
                .collect();
            let step_ctl = KernelCtl {
                now,
                budget: allocated,
                ..*ctl
            };
            let batch =
                advance_batch(&step_ctl, &mut slab, &requests).map_err(|error| match error {
                    ProjectionBatchError::Stopped(stop) => stop,
                    _ => invalid(),
                })?;
            contexts = batch
                .advances
                .into_iter()
                .map(|a| a.closing_context)
                .collect();
            if input.reverse_stands {
                contexts.reverse();
            }
        }
        meter.checkpoint()?;
        Ok(Closing {
            slab: slab.digest().to_hex(),
            through: boundary(2050),
            stand_years: ctl.budget.stand_years - meter.remaining().stand_years,
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (_, root) = seed_root("supplied-growth-example/v1/runtime", 41);
    let plan = ReplicatePlan {
        replicates: (0..16).map(ReplicateId).collect(),
        seed_root: root,
        budget_each: WorkBudget {
            stand_years: 60,
            solver_iters: 0,
        },
        now: boundary(2020),
        class: DeterminismClass::DeterministicPerIsa,
    };
    let one = Runtime::new(1)?;
    let four = Runtime::new(4)?;
    let fixture = Fixture {
        reverse_stands: false,
    };
    let serial = run_replicates(&one, &plan, &SuppliedGrowth, &fixture)?;
    let parallel = run_replicates(&four, &plan, &SuppliedGrowth, &fixture)?;
    let reordered = run_replicates(
        &four,
        &plan,
        &SuppliedGrowth,
        &Fixture {
            reverse_stands: true,
        },
    )?;
    assert_eq!(serial, parallel);
    assert_eq!(serial, reordered);
    assert!(
        serial
            .windows(2)
            .any(|pair| pair[0].1.slab != pair[1].1.slab)
    );
    assert!(one.is_quiescent() && four.is_quiescent());

    let insufficient = ReplicatePlan {
        budget_each: WorkBudget {
            stand_years: 59,
            solver_iters: 0,
        },
        ..plan.clone()
    };
    assert!(matches!(
        run_replicates(&four, &insufficient, &SuppliedGrowth, &fixture),
        Err(RuntimeRefusal::Budget { .. }),
    ));
    assert!(four.is_quiescent());

    let cancelled = BatchCancellation::new();
    assert!(cancelled.cancel());
    assert!(matches!(
        run_replicates_with_cancel(
            &four,
            &plan,
            Arc::new(SuppliedGrowth),
            Arc::new(fixture.clone()),
            &cancelled,
        ),
        Err(RuntimeRefusal::Cancelled { .. }),
    ));
    let restarted = run_replicates(&four, &plan, &SuppliedGrowth, &fixture)?;
    assert_eq!(serial, restarted);

    println!("Supplied synthetic growth: 16 replicates, 2 stands, 200 records/stand, 30 years.");
    println!(
        "One worker, four workers, reversed stand order, and restart produce identical digests."
    );
    println!("A 59-stand-year allowance refuses the 60-stand-year run without publishing output.");
    for (replicate, closing) in serial.iter().take(3) {
        println!(
            "replicate={} through={} stand_years={} slab={}",
            replicate.0,
            closing.through.to_rfc3339(),
            closing.stand_years,
            closing.slab
        );
    }
    assert!(one.shutdown(Duration::from_secs(5)).quiescent);
    assert!(four.shutdown(Duration::from_secs(5)).quiescent);
    Ok(())
}
