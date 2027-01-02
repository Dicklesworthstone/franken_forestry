#![forbid(unsafe_code)]
//! xtask: repository checks and generators (layer T, std only, no forestry crate; §36.1).

use std::process::ExitCode;
use xtask::{
    allowlist, api_listing, artifacts, caps, cards, check_agent_templates, check_dry_run,
    check_parity, ci, claims, close_reasons, contracts, crossings, deny, det, drift, features,
    formats, gate_agent, gates, r#gen, layers, licences, lifts, mcp_clusters, names, partners,
    pins, planted, programs, refusals, registries, runtime_ids, schedule, seal, stack, verbs,
};

const USAGE: &str = "usage: xtask <command> [options]

commands:
  gen verbs [--root <dir>]
  gen claim-ceiling [--root <dir>]
  gen refusals [--root <dir>] [--print]
  check-generated [--root <dir>] [--claim-ceiling-only]
  check-refusals  [--root <dir>] [--registry <path>] [--appendix <path>]
  import-refusals [--plan <path>] [--appendix <path>] [--registry <path>] [--print appendix|registry]
  check-stack     [--lock <path>] [--root <dir>] [--tool-path <dir:dir...>]
  check-allowlist [--root <dir>]
  check-contracts [--root <dir>]
  check-names     [--root <dir>]
  check-registries [--root <dir>]
  check-close-reasons [--root <dir>] [--issues <path>]
  check-runtime-ids [--root <dir>] [--metadata-dir <dir>] [--json]
  check-caps [--root <dir>] [--json]
  check-licences [--root <dir>] [--crate-dir <dir>]... | [--root <dir>] --artifact <path> --target <target>
  check-crossings [--root <dir>]
  check-formats [--root <dir>]
  check-layers    [--root <dir>] [--graph <path>]
  check-artifacts [--root <dir>] [--issues <path>] [--checks <path>]
  check-deny      [--root <dir>] [--lock <path>] [--deny <path>] [--stack <path>] [--metadata <path>]
                  [--crate-dir <dir>]...
  check-pins      [--root <dir>] [--offline] [--json]
  check-features  [--root <dir>] [--json]
  check-lifts     [--root <dir>] [--origin <clone>] [--offline] [--json] [--lift <id>]...
  check-verbs     --static [--root <dir>] [--registry <path>] [--drift-record <path> --drift-probe <path>]
  check-dry-run   [--root <dir>] [--registry <path>] [--skip-generated]
  check-mcp-clusters [--root <dir>] [--registry <path>] [--all-milestones] [--json]
  check-agent-templates [--root <dir>] [--templates-dir <dir>] [--open-surf-3 <path>] [--print-set-digest] [--write-m1]
  gate-agent      run --set <digest> --family <id> --arm full|bare|raw | arith-check
  check-parity    [--root <dir>] [--allowlist M0|M1]...
  check-claims    [--root <dir>]
  check-partners  [--root <dir>] [--registry <path>] [--beads <path>] [--capabilities <path>]
  check-programs  [--root <dir>]
  check-det       [--root <dir>]
  check-seal      [--root <dir>] [--registry <path>] [--out <path>] [--canary-digests <path>] [--planted-t19-leak]
  api-listing     <crate> [--root <dir>] [--json-file <path>] [--digest] | --check [--root <dir>] [<crate>...]
  substrate-probe --host <HostId> [--since <YYYY-MM-DD>] [--root <dir>] [--origin <row>=<clone>]...
                  [--record [--dry-run]]
  planted         [--root <dir>] [--only <id>]... [--beads <path>] [--out <path>]
  schedule        [--root <dir>] [--json]   (§41.2 forecast; not a ci step)
  ci              [verify-receipt [--notes <rev>] <old> <new> | compare <commit>]   ($FFOREST_HOST names this host)
  gate            record | verify | closure | seed | check (see `xtask gate`)
  cards           sync | verify --pin <rev> [--origin <git-dir>] [--root <dir>]
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("gen") if args.get(1).map(String::as_str) == Some("verbs") => {
            r#gen::command(&args[2..], false)
        }
        Some("gen") if args.get(1).map(String::as_str) == Some("claim-ceiling") => {
            r#gen::claim_ceiling_command(&args[2..], false)
        }
        Some("gen") if args.get(1).map(String::as_str) == Some("refusals") => {
            refusals::gen_command(&args[2..])
        }
        Some("check-generated") => r#gen::command(&args[1..], true),
        Some("check-refusals") => refusals::check_command(&args[1..]),
        Some("import-refusals") => refusals::import_command(&args[1..]),
        Some("check-stack") => stack::check_command(&args[1..]),
        Some("check-allowlist") => allowlist::check_command(&args[1..]),
        Some("check-contracts") => contracts::check_command(&args[1..]),
        Some("check-names") => names::check_command(&args[1..]),
        Some("check-registries") => registries::check_command(&args[1..]),
        Some("check-close-reasons") => close_reasons::check_command(&args[1..]),
        Some("check-runtime-ids") => runtime_ids::check_command(&args[1..]),
        Some("check-caps") => caps::check_command(&args[1..]),
        Some("check-licences") => licences::check_command(&args[1..]),
        Some("check-crossings") => crossings::check_command(&args[1..]),
        Some("check-formats") => formats::check_command(&args[1..]),
        Some("check-layers") => layers::check_command(&args[1..]),
        Some("check-artifacts") => artifacts::check_command(&args[1..]),
        Some("check-deny") => deny::check_command(&args[1..]),
        Some("check-pins") => pins::check_command(&args[1..]),
        Some("check-features") => features::check_command(&args[1..]),
        Some("check-lifts") => lifts::check_command(&args[1..]),
        Some("check-verbs") => verbs::check_command(&args[1..]),
        Some("check-dry-run") => check_dry_run::check_command(&args[1..]),
        Some("check-mcp-clusters") => mcp_clusters::check_command(&args[1..]),
        Some("check-agent-templates") => check_agent_templates::check_command(&args[1..]),
        Some("gate-agent") => gate_agent::command(&args[1..]),
        Some("check-parity") => check_parity::check_command(&args[1..]),
        Some("check-claims") => claims::check_command(&args[1..]),
        Some("check-partners") => partners::check_command(&args[1..]),
        Some("check-programs") => programs::check_command(&args[1..]),
        Some("check-det") => det::check_command(&args[1..]),
        Some("check-seal") => seal::check_command(&args[1..]),
        Some("api-listing") => api_listing::command(&args[1..]),
        Some("substrate-probe") => drift::probe::command(&args[1..]),
        Some("planted") => planted::check_command(&args[1..]),
        Some("schedule") => schedule::check_command(&args[1..]),
        Some("ci") => ci::command(&args[1..]),
        Some("gate") => gates::command(&args[1..]),
        Some("cards") => cards::command(&args[1..]),
        Some("help" | "--help" | "-h") => {
            print!("{USAGE}");
            0
        }
        _ => {
            eprint!("{USAGE}");
            2
        }
    };
    ExitCode::from(code)
}
