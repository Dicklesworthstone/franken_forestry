//! BD-072 integration tests: region cancellation accounting, sealer UnixListener
//! peer UID, runtime entropy, host wall_clock, and zero catch_unwind over asupersync.
#![forbid(unsafe_code)]

use fforest_core::kernelctl::{DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget};
use fforest_core::rand::PhiloxKey;
use fforest_core::time::ForestTime;
use fforest_runtime::{
    BatchCancellation, ReplicateId, ReplicatePlan, Runtime, RuntimeRefusal, UnixListener, entropy,
    run_replicates, run_replicates_shared, run_replicates_with_cancel, wall_clock,
};
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream as StdUnixStream;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ROOT: PhiloxKey = PhiloxKey {
    seed: 0x0123_4567_89ab_cdef,
    kernel: 0x1020_3040,
    tile: 0x5566_7788,
};

fn plan(n: u32) -> ReplicatePlan {
    ReplicatePlan {
        replicates: (0..n).map(ReplicateId).collect(),
        seed_root: ROOT,
        budget_each: WorkBudget {
            stand_years: 0,
            solver_iters: 100_000,
        },
        now: ForestTime::EPOCH,
        class: DeterminismClass::BitwisePortable,
    }
}

struct SpinUntilCancelled {
    entered: Arc<AtomicUsize>,
}

impl Kernel for SpinUntilCancelled {
    type Input = ();
    type Out = u64;

    fn run(&self, ctl: &KernelCtl<'_>, _: &()) -> Result<u64, KernelStop> {
        self.entered.fetch_add(1, Ordering::AcqRel);
        let mut meter = ctl.meter();
        for _ in 0..100_000 {
            meter.step_solver_iters(1)?;
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(100_000)
    }
}

#[derive(Clone)]
struct QuickKernel;

impl Kernel for QuickKernel {
    type Input = u64;
    type Out = u64;

    fn run(&self, ctl: &KernelCtl<'_>, input: &u64) -> Result<u64, KernelStop> {
        let mut meter = ctl.meter();
        meter.step_solver_iters(1)?;
        Ok(*input + 1)
    }
}

#[test]
fn child_parent_cancel_accounted() {
    let rt = Runtime::new(4).expect("runtime");
    let entered = Arc::new(AtomicUsize::new(0));
    let kernel = Arc::new(SpinUntilCancelled {
        entered: Arc::clone(&entered),
    });

    let results = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..3 {
            let rt_clone = rt.clone();
            let k_clone = Arc::clone(&kernel);
            handles.push(scope.spawn(move || {
                run_replicates_shared(&rt_clone, &plan(1), k_clone, Arc::new(()))
            }));
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while entered.load(Ordering::Acquire) < 3 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = rt.cancel();
        handles
            .into_iter()
            .map(|h| h.join().expect("thread join"))
            .collect::<Vec<_>>()
    });

    for res in results {
        assert!(
            matches!(res, Err(RuntimeRefusal::Cancelled { .. })),
            "expected Cancelled after parent cancel, got {res:?}"
        );
    }
    let report = rt.shutdown(Duration::from_secs(5));
    assert!(report.quiescent, "parent must reach quiescence: {report:?}");
    assert_eq!(report.live_tasks, 0);
    assert_eq!(report.live_regions, 0);
    let stats = rt.stats();
    assert_eq!(stats.opened_regions, stats.closed_regions);
    assert!(stats.opened_regions >= 1);
}

#[test]
fn child_cancel_parent_live() {
    let rt = Runtime::new(2).expect("runtime");
    let entered = Arc::new(AtomicUsize::new(0));
    let kernel = Arc::new(SpinUntilCancelled {
        entered: Arc::clone(&entered),
    });
    let cancel = BatchCancellation::new();
    let cancel_trigger = cancel.clone();

    let res = std::thread::scope(|scope| {
        let handle = scope.spawn(|| {
            run_replicates_with_cancel(&rt, &plan(1), Arc::clone(&kernel), Arc::new(()), &cancel)
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while entered.load(Ordering::Acquire) < 1 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        cancel_trigger.cancel();
        handle.join().expect("thread join")
    });

    assert!(
        matches!(res, Err(RuntimeRefusal::Cancelled { .. })),
        "expected Cancelled, got {res:?}"
    );
    assert!(!rt.is_cancelled(), "parent must stay live after child cancel");
    assert!(rt.is_quiescent());
    let stats = rt.stats();
    assert_eq!(stats.opened_regions, 1);
    assert_eq!(stats.closed_regions, 1);

    // Parent must still execute a fresh batch cleanly.
    let out = run_replicates(&rt, &plan(2), &QuickKernel, &41).expect("parent still live");
    assert_eq!(out, vec![(ReplicateId(0), 42), (ReplicateId(1), 42)]);
    assert!(rt.is_quiescent());
    let stats2 = rt.stats();
    assert_eq!(stats2.opened_regions, 2);
    assert_eq!(stats2.closed_regions, 2);
}

fn temp_0700_dir(tag: &str) -> PathBuf {
    // Unix domain socket paths (sun_path) are capped at ~104-108 bytes on macOS/Linux;
    // prefer /tmp when TMPDIR is deeply nested (e.g. remote build sandboxes).
    let base = std::env::temp_dir();
    let root = if base.as_os_str().len() > 50 && PathBuf::from("/tmp").is_dir() {
        PathBuf::from("/tmp")
    } else {
        base
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos()) as u64;
    let dir = root.join(format!("ffrt-{tag}-{}-{:x}", std::process::id(), nanos & 0xffff_ffff));
    fs::create_dir_all(&dir).expect("create temp dir");
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    dir
}

fn current_uid() -> u32 {
    let out = Command::new("id")
        .arg("-u")
        .output()
        .expect("run id -u");
    assert!(out.status.success(), "id -u failed");
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<u32>()
        .expect("parse uid")
}

#[test]
fn listener_peer_uid() {
    let dir = temp_0700_dir("peer-uid");
    let sock = dir.join("sealer.sock");
    let listener = UnixListener::bind(&sock).expect("bind unix listener");
    let expected_uid = current_uid();

    let sock_client = sock.clone();
    let client = std::thread::spawn(move || {
        let mut s = StdUnixStream::connect(&sock_client).expect("connect client");
        s.write_all(b"ping").expect("client write");
        let mut reply = [0u8; 4];
        s.read_exact(&mut reply).expect("client read");
        assert_eq!(&reply, b"pong");
    });

    let (mut stream, peer_uid) = listener.accept().expect("accept");
    assert_eq!(peer_uid, expected_uid);
    let mut msg = [0u8; 4];
    stream.read_exact(&mut msg).expect("server read");
    assert_eq!(&msg, b"ping");
    stream.write_all(b"pong").expect("server write");
    stream.flush().expect("server flush");

    client.join().expect("client thread");
    drop(stream);
    drop(listener);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn entropy_fills_buffer() {
    entropy(&mut []).expect("empty buffer succeeds");
    let mut a = [0u8; 64];
    let mut b = [0u8; 64];
    entropy(&mut a).expect("entropy a");
    entropy(&mut b).expect("entropy b");
    assert_ne!(a, [0u8; 64], "64-byte OS entropy must not be all zeros");
    assert_ne!(b, [0u8; 64], "64-byte OS entropy must not be all zeros");
    assert_ne!(a, b, "two 64-byte entropy calls must differ");
}

#[test]
fn wall_clock_matches_host() {
    let before = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("post-epoch host clock")
        .as_micros() as i64;
    let got = wall_clock().as_micros();
    let after = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("post-epoch host clock")
        .as_micros() as i64;
    assert!(
        (got - before).abs() <= 5_000_000 && (got - after).abs() <= 5_000_000,
        "wall_clock {got} outside 5s window [{before}, {after}]"
    );
}

#[test]
fn no_catch_unwind_over_asupersync() {
    let src_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    for entry in fs::read_dir(&src_dir).expect("read src dir") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path).expect("read rs");
            for (idx, line) in text.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                if code.contains("catch_unwind") {
                    hits.push(format!("{}:{}", path.display(), idx + 1));
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "catch_unwind must never wrap asupersync values in fforest-runtime: {hits:?}"
    );
}

#[cfg(unix)]
#[test]
fn connect_stream_stays_blocking_after_peer_uid() {
    let dir = std::env::temp_dir().join(format!(
        "fforest-rt-blocking-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    let sock = dir.join("sealer.sock");
    let listener = UnixListener::bind(&sock).expect("bind unix socket");
    let srv = std::thread::spawn(move || {
        let (mut stream, peer_uid) = listener.accept().expect("accept");
        let mut req = [0u8; 4];
        stream.read_exact(&mut req).expect("read req");
        assert_eq!(&req, b"ping");
        // Delay before replying so a wrongly nonblocking client socket would fail with WouldBlock.
        std::thread::sleep(Duration::from_millis(50));
        stream.write_all(b"pong").expect("write reply");
        stream.flush().expect("flush reply");
        peer_uid
    });
    let (mut client, srv_uid) = fforest_runtime::UnixStream::connect(&sock).expect("connect");
    client.write_all(b"ping").expect("write req");
    client.flush().expect("flush req");
    let mut rep = [0u8; 4];
    client
        .read_exact(&mut rep)
        .expect("blocking read waits for delayed server reply");
    assert_eq!(&rep, b"pong");
    let client_uid = srv.join().expect("server thread");
    assert_eq!(srv_uid, client_uid);
    let _ = fs::remove_dir_all(&dir);
}
