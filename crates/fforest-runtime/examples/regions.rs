//! BD-072 e2e example: child/parent region cancellation and quiescence accounting.
//! Run with: `cargo run --locked -q -p fforest-runtime --example regions`
#![forbid(unsafe_code)]

use fforest_core::kernelctl::{DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget};
use fforest_core::rand::PhiloxKey;
use fforest_core::time::ForestTime;
use fforest_runtime::{
    BatchCancellation, ReplicateId, ReplicatePlan, Runtime, RuntimeRefusal,
    run_replicates_shared, run_replicates_with_cancel,
};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct CooperativeWait {
    entered: Arc<AtomicUsize>,
}

impl Kernel for CooperativeWait {
    type Input = ();
    type Out = ();

    fn run(&self, ctl: &KernelCtl<'_>, _: &()) -> Result<(), KernelStop> {
        self.entered.fetch_add(1, Ordering::AcqRel);
        let mut meter = ctl.meter();
        for _ in 0..10_000 {
            meter.step_solver_iters(1)?;
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }
}

fn plan() -> ReplicatePlan {
    ReplicatePlan {
        replicates: vec![ReplicateId(0)],
        seed_root: PhiloxKey {
            seed: 0x1111_2222_3333_4444,
            kernel: 7,
            tile: 9,
        },
        budget_each: WorkBudget {
            stand_years: 0,
            solver_iters: 10_000,
        },
        now: ForestTime::EPOCH,
        class: DeterminismClass::BitwisePortable,
    }
}

fn main() -> ExitCode {
    let rt = match Runtime::new(2) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("regions: runtime init failed: {e}");
            return ExitCode::from(8);
        }
    };

    // 1. Cancel one child while keeping the parent live.
    let entered1 = Arc::new(AtomicUsize::new(0));
    let k1 = Arc::new(CooperativeWait {
        entered: Arc::clone(&entered1),
    });
    let cancel = BatchCancellation::new();
    let cancel2 = cancel.clone();
    let child_res = std::thread::scope(|s| {
        let h = s.spawn(|| run_replicates_with_cancel(&rt, &plan(), k1, Arc::new(()), &cancel));
        let deadline = Instant::now() + Duration::from_secs(5);
        while entered1.load(Ordering::Acquire) < 1 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        cancel2.cancel();
        h.join().expect("child thread")
    });
    if !matches!(child_res, Err(RuntimeRefusal::Cancelled { .. })) || rt.is_cancelled() {
        eprintln!("regions: child cancel failed: {child_res:?} parent_cancelled={}", rt.is_cancelled());
        return ExitCode::from(8);
    }

    // 2. Cancel the parent while a second child is active, then confirm quiescence.
    let entered2 = Arc::new(AtomicUsize::new(0));
    let k2 = Arc::new(CooperativeWait {
        entered: Arc::clone(&entered2),
    });
    let parent_res = std::thread::scope(|s| {
        let rt_clone = rt.clone();
        let h = s.spawn(move || run_replicates_shared(&rt_clone, &plan(), k2, Arc::new(())));
        let deadline = Instant::now() + Duration::from_secs(5);
        while entered2.load(Ordering::Acquire) < 1 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = rt.cancel();
        h.join().expect("parent thread")
    });
    let report = rt.shutdown(Duration::from_secs(5));
    let stats = rt.stats();
    let ok = matches!(parent_res, Err(RuntimeRefusal::Cancelled { .. }))
        && report.quiescent
        && report.live_tasks == 0
        && report.live_regions == 0
        && stats.opened_regions == 2
        && stats.closed_regions == 2;
    println!(
        "regions: opened={} closed={} live_tasks={} live_regions={} quiescent={}",
        stats.opened_regions,
        stats.closed_regions,
        report.live_tasks,
        report.live_regions,
        report.quiescent
    );
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(8)
    }
}
