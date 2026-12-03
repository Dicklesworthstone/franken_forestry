//! BD-072 e2e example: sealer narrow UnixListener bind/connect/accept peer UID + entropy + wall_clock.
//! Run with: `cargo run --locked -q -p fforest-runtime --example peer_uid`
#![forbid(unsafe_code)]

use fforest_runtime::{UnixListener, entropy, wall_clock};
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream as StdUnixStream;
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() -> ExitCode {
    let base = std::env::temp_dir();
    let root = if base.as_os_str().len() > 50 && std::path::Path::new("/tmp").is_dir() {
        std::path::PathBuf::from("/tmp")
    } else {
        base
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos()) as u64;
    let dir = root.join(format!("ffrt-ex-{}-{:x}", std::process::id(), nanos & 0xffff_ffff));
    if let Err(e) = fs::create_dir_all(&dir) {
        eprintln!("peer_uid: mkdir failed: {e}");
        return ExitCode::from(5);
    }
    if let Err(e) = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)) {
        eprintln!("peer_uid: chmod 0700 failed: {e}");
        let _ = fs::remove_dir_all(&dir);
        return ExitCode::from(5);
    }
    let sock = dir.join("sealer.sock");
    let listener = match UnixListener::bind(&sock) {
        Ok(l) => l,
        Err(r) => {
            eprintln!("peer_uid: bind refused: {r}");
            let _ = fs::remove_dir_all(&dir);
            return ExitCode::from(8);
        }
    };

    let sock_client = sock.clone();
    let client = std::thread::spawn(move || -> Result<(), String> {
        let mut s = StdUnixStream::connect(&sock_client).map_err(|e| e.to_string())?;
        s.write_all(b"hello").map_err(|e| e.to_string())?;
        let mut ack = [0u8; 2];
        s.read_exact(&mut ack).map_err(|e| e.to_string())?;
        if &ack != b"ok" {
            return Err("bad ack".into());
        }
        Ok(())
    });

    let (mut stream, peer_uid) = match listener.accept() {
        Ok(pair) => pair,
        Err(r) => {
            eprintln!("peer_uid: accept refused: {r}");
            let _ = fs::remove_dir_all(&dir);
            return ExitCode::from(8);
        }
    };
    let mut buf = [0u8; 5];
    let io_ok = stream.read_exact(&mut buf).is_ok()
        && &buf == b"hello"
        && stream.write_all(b"ok").is_ok()
        && stream.flush().is_ok();
    let client_ok = client.join().ok().is_some_and(|r| r.is_ok());

    let mut rand_a = [0u8; 32];
    let mut rand_b = [0u8; 32];
    let ent_ok = entropy(&mut rand_a).is_ok() && entropy(&mut rand_b).is_ok() && rand_a != rand_b;
    let now = wall_clock();

    let expected_uid = Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u32>().ok());
    let uid_matches = expected_uid == Some(peer_uid);

    drop(stream);
    drop(listener);
    let _ = fs::remove_dir_all(&dir);

    println!(
        "peer_uid={peer_uid} expected_uid={expected_uid:?} uid_matches={uid_matches} io_ok={io_ok} client_ok={client_ok} entropy_ok={ent_ok} wall_clock_us={}",
        now.as_micros()
    );
    if uid_matches && io_ok && client_ok && ent_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(8)
    }
}
