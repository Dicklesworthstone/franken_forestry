#![forbid(unsafe_code)]
//! `BD-307` E2E probe for `e2e/orientation.sh` (all 10 §29.5 orientation steps).

use fforest_cli::envelope::{
    AnchorView, CursorStore, NextAction, Requires, ViewKind,
};
use fforest_cli::next_actions::Clearance;
use fforest_cli::orientation::capabilities::{
    CapabilitiesRequest, CapabilityVerbSource, execute_capabilities,
};
use fforest_cli::orientation::next::{NextRequest, execute_next};
use fforest_cli::orientation::triage::{
    Focus, TriageRequest, dispatch_bare_or_triage, execute_triage,
};
use fforest_cli::orientation::{StaticTriageProvider, TriageItem};
use fforest_cli::world::{
    BindingInputs, StaticWorldCatalogue, WorldListRequest, check_verb_world_access,
    execute_world_list, execute_world_show,
};
use fforest_core::ids::{
    Anchor, BuildDigest, CELL_CLAIM, Digest32, PersonId, Principal, RoleId, SchemaId, TenantId,
    TypedId, VerbId, WorldId,
};
use fforest_core::refusal::{ArgName, CommandRef, Milestone, REF_110, VerbKind};
use fforest_core::time::ForestTime;
use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Duration;

fn sample_anchor() -> AnchorView {
    let cells = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x11; 32]))]).expect("anchor");
    AnchorView {
        as_of: ForestTime::from_micros(1_767_225_600_000_000),
        build: BuildDigest(Digest32([0x22; 32])),
        cells,
        data_hash: Digest32([0x33; 32]),
        freshness: "current".to_owned(),
        stale_parents: vec![],
    }
}

fn caller() -> Principal {
    Principal::Human {
        person: PersonId::new("agent-probe").expect("person"),
        role: RoleId::new("analyst").expect("role"),
    }
}

fn fixture_rows() -> Vec<CapabilityVerbSource> {
    vec![
        CapabilityVerbSource {
            name: VerbId("triage".to_owned()),
            cluster: "triage".to_owned(),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            latency_class: "bounded_sync".to_owned(),
            input_schema: SchemaId("triage".to_owned()),
            output_schema: SchemaId("triage".to_owned()),
            args: vec![
                ArgName::new("--focus").expect("arg"),
                ArgName::new("--actionable").expect("arg"),
            ],
            pagination_supported: false,
            has_dry_run: false,
            confirm_digest_required: false,
            id_discovery: BTreeMap::new(),
            refusals: vec![REF_110],
        },
        CapabilityVerbSource {
            name: VerbId("world list".to_owned()),
            cluster: "world".to_owned(),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            latency_class: "fast_sync".to_owned(),
            input_schema: SchemaId("world list".to_owned()),
            output_schema: SchemaId("world list".to_owned()),
            args: vec![],
            pagination_supported: true,
            has_dry_run: false,
            confirm_digest_required: false,
            id_discovery: BTreeMap::new(),
            refusals: vec![REF_110],
        },
        CapabilityVerbSource {
            name: VerbId("world show".to_owned()),
            cluster: "world".to_owned(),
            milestone: Milestone::M1,
            kind: VerbKind::Read,
            latency_class: "fast_sync".to_owned(),
            input_schema: SchemaId("world show".to_owned()),
            output_schema: SchemaId("world show".to_owned()),
            args: vec![],
            pagination_supported: false,
            has_dry_run: false,
            confirm_digest_required: false,
            id_discovery: BTreeMap::new(),
            refusals: vec![REF_110],
        },
        CapabilityVerbSource {
            name: VerbId("effect execute secret_locked_m2".to_owned()),
            cluster: "effect".to_owned(),
            milestone: Milestone::M2,
            kind: VerbKind::Execute,
            latency_class: "bounded_sync".to_owned(),
            input_schema: SchemaId("effect execute".to_owned()),
            output_schema: SchemaId("effect execute".to_owned()),
            args: vec![ArgName::new("--confirm").expect("arg")],
            pagination_supported: false,
            has_dry_run: false,
            confirm_digest_required: true,
            id_discovery: BTreeMap::new(),
            refusals: vec![REF_110],
        },
    ]
}

fn main() -> ExitCode {
    let step = std::env::args().nth(1).unwrap_or_default();
    let anchor = sample_anchor();
    let base_req = TriageRequest::default_at(anchor.clone());

    match step.as_str() {
        "bare" => {
            let env = dispatch_bare_or_triage(&[], &base_req, &Clearance::public(), &[])
                .expect("bare");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        "triage" => {
            let env = dispatch_bare_or_triage(
                &["triage", "--json"],
                &base_req,
                &Clearance::public(),
                &[],
            )
            .expect("triage");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        "triage-focus-gym" => {
            let mut req = base_req;
            req.focus = Focus::Gym;
            let env = execute_triage(&req, &Clearance::public(), &[]).expect("focus gym");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        "next-count-2" => {
            let prov = StaticTriageProvider {
                slice_name: "ops",
                entries: (0..4)
                    .map(|i| TriageItem {
                        id: TypedId::new(format!("OPS-{i}")).expect("id"),
                        deadline: Some(ForestTime::from_micros((i + 1) * 1_000)),
                        action: NextAction {
                            cmd: CommandRef {
                                verb: VerbId("world list".to_owned()),
                                argv: Vec::new(),
                            },
                            why: format!("move-{i}"),
                            requires: Requires::None,
                            destructive: false,
                            requires_input: Vec::new(),
                        },
                    })
                    .collect(),
                simulate_timeout: false,
            };
            let env = execute_next(
                &NextRequest {
                    actionable: false,
                    count: Some(2),
                    milestone: Milestone::M1,
                    bindings: BindingInputs::default(),
                    anchor,
                },
                &Clearance::public(),
                &[&prov],
            )
            .expect("next");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        "caps-world" => {
            let mut cursors = CursorStore::default();
            let env = execute_capabilities(
                &CapabilitiesRequest {
                    cluster: Some("world".to_owned()),
                    budget_bytes: 32_768,
                    limit: 50,
                    cursor: None,
                    count_only: false,
                    ceiling: Milestone::M1,
                    bindings: BindingInputs::default(),
                    anchor,
                    build: BuildDigest(Digest32([0x22; 32])),
                    view_digest: Digest32([0x44; 32]),
                },
                &fixture_rows(),
                &[],
                &mut cursors,
            )
            .expect("caps world");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        "world-list" => {
            let mut cat = StaticWorldCatalogue::default();
            cat.push_sim(WorldId(Digest32([0x55; 32])));
            cat.push_replay(Digest32([0x66; 32]));
            cat.push_real_closed(TenantId::new("pineco").expect("tenant"));
            let mut cursors = CursorStore::default();
            let env = execute_world_list(
                &caller(),
                &BindingInputs::default(),
                &cat,
                &WorldListRequest {
                    limit: 50,
                    cursor: None,
                    count_only: false,
                    budget_bytes: 32_768,
                    anchor,
                    build: BuildDigest(Digest32([0x22; 32])),
                    view_digest: Digest32([0x44; 32]),
                },
                &mut cursors,
            )
            .expect("world list");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        "domain-unbound-110" => {
            let err = check_verb_world_access(
                "brief stand",
                &[ViewKind::Sim, ViewKind::Replay],
                &BindingInputs::default(),
            )
            .expect_err("must refuse 110");
            let fix = err.fix_cmd().map(|c| c.verb.as_str()).unwrap_or("");
            println!(
                "{{\"ok\":false,\"code\":\"{}\",\"exit\":{},\"fix_verb\":\"{}\"}}",
                err.code(),
                err.exit().0,
                fix
            );
            ExitCode::from(err.exit().0)
        }
        "deadline-0" => {
            let mut req = base_req;
            req.slice_deadlines
                .insert("forecasts".to_owned(), Duration::ZERO);
            let env = execute_triage(&req, &Clearance::public(), &[]).expect("timeout");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        "caps-locked-322" => {
            let mut cursors = CursorStore::default();
            let env = execute_capabilities(
                &CapabilitiesRequest {
                    cluster: None,
                    budget_bytes: 32_768,
                    limit: 50,
                    cursor: None,
                    count_only: false,
                    ceiling: Milestone::M1,
                    bindings: BindingInputs::default(),
                    anchor,
                    build: BuildDigest(Digest32([0x22; 32])),
                    view_digest: Digest32([0x44; 32]),
                },
                &fixture_rows(),
                &[],
                &mut cursors,
            )
            .expect("caps locked");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        "world-show-flag" => {
            let w = format!("sim:W-{}", Digest32([0x55; 32]).to_hex());
            let env = execute_world_show(
                &BindingInputs {
                    flag_world: Some(w),
                    env_world: None,
                    session_world: None,
                },
                anchor,
            )
            .expect("world show");
            print!("{}", env.to_json_line().expect("json"));
            ExitCode::from(env.exit.0)
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
