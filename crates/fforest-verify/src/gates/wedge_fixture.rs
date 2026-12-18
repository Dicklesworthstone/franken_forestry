//! Layer-T batch reader. Only decoded inputs reach the in-memory wedge evaluator.
use super::wedge01::evidence::diagnose_fixture;
use fforest_core::canonical::{self, Value, obj};
use std::{
    env, fs,
    io::{self, BufRead},
};

fn run(line: &str) -> Result<Value, &'static str> {
    let data = canonical::decode(line.as_bytes()).map_err(|_| "encoding")?;
    let [anchor, packet] = data.as_array().ok_or("packet")? else {
        return Err("packet");
    };
    diagnose_fixture(anchor, packet)
}

/// Read synthetic NDJSON pairs and emit one diagnostic per line.
pub fn run_cli() -> io::Result<()> {
    let file = fs::File::open(env::args_os().nth(1).ok_or(io::ErrorKind::InvalidInput)?)?;
    for line in io::BufReader::new(file).lines() {
        let line = line?;
        let out = run(&line).unwrap_or_else(|reason| obj([("error", Value::str(reason))]));
        let bytes = canonical::encode(&out).map_err(io::Error::other)?;
        println!(
            "WEDGE {}",
            String::from_utf8(bytes).map_err(io::Error::other)?
        );
    }
    Ok(())
}
