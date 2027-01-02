//! Thin Layer-U runner invoking `fforest_cli::handlers::substrate::card_contribute` directly
//! for `e2e/wp14_card_contribute.sh` (`BD-452`) while `allowlist.toml active = "M0"`.

use std::collections::BTreeMap;
use std::env;
use std::process::ExitCode;

use fforest_cli::Invocation;
use fforest_cli::handlers::substrate::card_contribute;
use fforest_core::canonical::{self, Value, obj};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut flags = BTreeMap::new();
    let mut world = Some("shadow:bd452-e2e".to_owned());
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dry-run" | "--json" => {
                flags.insert(args[i].clone(), "true".to_owned());
                i += 1;
            }
            "--world" => {
                if let Some(v) = args.get(i + 1) {
                    world = Some(v.clone());
                }
                i += 2;
            }
            flag if flag.starts_with("--") => {
                if let Some(v) = args.get(i + 1) {
                    flags.insert(flag.to_owned(), v.clone());
                    i += 2;
                } else {
                    flags.insert(flag.to_owned(), "true".to_owned());
                    i += 1;
                }
            }
            _ => {
                i += 1;
            }
        }
    }

    let inv = Invocation {
        flags,
        positionals: Vec::new(),
        world,
    };

    match card_contribute(&inv) {
        Ok(val) => {
            let bytes = canonical::encode(&val).expect("canonical encode");
            println!("{}", String::from_utf8(bytes).expect("utf8"));
            ExitCode::SUCCESS
        }
        Err(fail) => {
            let code_str = fail
                .code
                .map(|c| format!("FFOREST-REF-{c:03}"))
                .unwrap_or_else(|| "IO".to_owned());
            let doc = obj([
                ("code", Value::str(code_str)),
                ("detail", Value::str(fail.detail)),
                ("exit", Value::Int(i128::from(fail.exit))),
            ]);
            let bytes = canonical::encode(&doc).expect("canonical encode");
            println!("{}", String::from_utf8(bytes).expect("utf8"));
            ExitCode::from(fail.exit)
        }
    }
}
