//! Probe binary for `BD-304` (`e2e/refusals.sh`).

use fforest_cli::refusal_render::{
    RenderRegistry, SNAPSHOT_NAMES, render_named_snapshot, resolve_verb_or_alias,
    unknown_env_var_hint,
};
use fforest_core::refusal::Milestone;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: refusal_render_probe <typo|snapshots|alias|env-var>");
        process::exit(2);
    }
    match args[1].as_str() {
        "typo" => {
            let rendered = render_named_snapshot("snapshot_03_110_typo").expect("typo snapshot");
            println!("{}", rendered.to_canonical_json().expect("json"));
            process::exit(i32::from(rendered.exit.0));
        }
        "snapshots" => {
            let mut count = 0usize;
            for &name in SNAPSHOT_NAMES {
                let rendered = render_named_snapshot(name).expect("snapshot");
                let json = rendered.to_canonical_json().expect("json");
                assert!(!json.is_empty());
                count += 1;
            }
            println!("{{\"snapshots_rendered\":{count}}}");
        }
        "alias" => {
            let reg = RenderRegistry::snapshot_fixture(Milestone::M1);
            let (verb, hint) = resolve_verb_or_alias(&reg, "overview", true).expect("alias");
            if let Some(h) = hint {
                eprintln!("{h}");
            }
            println!("{{\"status\":\"ok\",\"canonical\":\"{}\"}}", verb.name);
        }
        "env-var" => {
            let reg = RenderRegistry::snapshot_fixture(Milestone::M1);
            let var = args.get(2).map_or("FFOREST_WROLD", String::as_str);
            if let Some(h) = unknown_env_var_hint(&reg, var, true) {
                eprintln!("{h}");
            }
            println!("{{\"status\":\"ok\",\"verb\":\"triage\"}}");
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            process::exit(2);
        }
    }
}
