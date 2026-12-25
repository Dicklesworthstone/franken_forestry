#![forbid(unsafe_code)]
//! `BD-310` E2E probe for `e2e/brief.sh` (all 9 §29.8 deterministic brief steps).

use fforest_cli::brief::assemble::{BriefRequest, execute_brief};
use fforest_cli::brief::store::BriefCasStore;
use fforest_cli::brief::{
    BriefCandidates, BriefSubjectKind, CandidateBriefItem, DEFAULT_BRIEF_BUDGET_BYTES,
    check_brief_flags,
};
use fforest_cli::envelope::{AnchorView, BriefItem, Data, validate};
use fforest_cli::next_actions::Clearance;
use fforest_cli::world::BindingInputs;
use fforest_core::authz::{Label, LabelTier};
use fforest_core::ids::{
    Anchor, BuildDigest, BuildId, CELL_CLAIM, Digest32, PersonId, Principal, RoleId, TenantId,
    VerbId,
};
use fforest_core::refusal::{Arg, ArgName, CommandRef, Milestone, VerbKind, VerbSpec, VerbTable};
use fforest_core::time::ForestTime;
use std::process::ExitCode;

fn anchor() -> AnchorView {
    let cells = Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x33; 32]))]).expect("anchor");
    AnchorView {
        as_of: ForestTime::from_micros(1_767_225_600_000_000),
        build: BuildDigest(Digest32([0x22; 32])),
        cells,
        data_hash: Digest32([0x33; 32]),
        freshness: "current".to_owned(),
        stale_parents: vec![],
    }
}

fn sim_bindings() -> BindingInputs {
    BindingInputs {
        flag_world: Some(format!("sim:W-{}", Digest32([0x51; 32]).to_hex())),
        env_world: None,
        session_world: None,
    }
}

fn mk_ref(verb: &str, arg: &str, label: Label) -> CandidateBriefItem {
    CandidateBriefItem {
        item: BriefItem::Ref(CommandRef {
            verb: VerbId(verb.to_owned()),
            argv: vec![Arg::new(arg.to_owned()).expect("arg")],
        }),
        label,
        extra_margins: Vec::new(),
        ceiling_key: None,
    }
}

fn base_req(kind: BriefSubjectKind, subject: &str) -> BriefRequest {
    BriefRequest {
        kind,
        raw_subject: subject.to_owned(),
        budget_bytes: DEFAULT_BRIEF_BUDGET_BYTES,
        since: None,
        bindings: sim_bindings(),
        anchor: anchor(),
        build: BuildId(Digest32([0xbb; 32])),
        principal: Principal::Human {
            person: PersonId::new("probe").expect("p"),
            role: RoleId::new("analyst").expect("r"),
        },
        scope: "m1-default".to_owned(),
        clearance: Clearance::public(),
        clearance_labels: vec!["public".to_owned()],
        milestone: Milestone::M1,
    }
}

fn small_candidates() -> BriefCandidates {
    let mut c = BriefCandidates::default();
    c.set_produced("claims", vec![mk_ref("claim list", "std-1-vol", Label::public())]);
    c.set_produced("obligations", vec![mk_ref("obligations list", "std-1", Label::public())]);
    c.set_produced("market", vec![mk_ref("market show", "ga-mill-1", Label::public())]);
    c.set_produced("decisions", vec![mk_ref("plan show", "std-1", Label::public())]);
    c.set_produced("next_actions", vec![mk_ref("triage", "ops", Label::public())]);
    c
}

fn main() -> ExitCode {
    let step = std::env::args().nth(1).unwrap_or_default();
    let mut cas = BriefCasStore::new();

    match step.as_str() {
        "stand-small" => {
            let out = execute_brief(
                &base_req(BriefSubjectKind::Stand, "STD-1"),
                &small_candidates(),
                None,
                &mut cas,
            )
            .expect("brief");
            print!("{}", out.envelope.to_json_line().expect("json"));
            ExitCode::SUCCESS
        }
        "stand-overflow" => {
            let mut c = BriefCandidates::default();
            c.set_produced(
                "claims",
                vec![
                    mk_ref("claim list", "c1", Label::public()),
                    mk_ref("claim list", "c2", Label::public()),
                    mk_ref("claim list", &"x".repeat(3800), Label::public()),
                    mk_ref("claim list", "c4", Label::public()),
                ],
            );
            c.set_produced("obligations", vec![mk_ref("obligations list", "o1", Label::public())]);
            let mut req = base_req(BriefSubjectKind::Stand, "STD-1");
            req.budget_bytes = 4096;
            let out = execute_brief(&req, &c, None, &mut cas).expect("overflow");
            print!("{}", out.envelope.to_json_line().expect("json"));
            ExitCode::SUCCESS
        }
        "since-delta" => {
            let mut c1 = small_candidates();
            let req = base_req(BriefSubjectKind::Stand, "STD-1");
            let o1 = execute_brief(&req, &c1, None, &mut cas).expect("base");
            c1.set_produced(
                "claims",
                vec![
                    mk_ref("claim list", "std-1-vol", Label::public()),
                    mk_ref("claim list", "std-1-ba", Label::public()),
                ],
            );
            let mut req2 = req;
            req2.since = Some(o1.brief_digest);
            let o2 = execute_brief(&req2, &c1, None, &mut cas).expect("delta");
            print!("{}", o2.envelope.to_json_line().expect("json"));
            ExitCode::SUCCESS
        }
        "since-unknown" => {
            let mut req = base_req(BriefSubjectKind::Stand, "STD-1");
            req.since = Some(Digest32([0xfe; 32]));
            let out = execute_brief(&req, &small_candidates(), None, &mut cas).expect("unknown");
            print!("{}", out.envelope.to_json_line().expect("json"));
            ExitCode::SUCCESS
        }
        "since-revoked" => {
            let mut sec = Label::public();
            sec.tier = LabelTier::Venture;
            sec.tenants.insert(TenantId::new("pineco").expect("t"));
            let mut c = small_candidates();
            c.set_produced(
                "claims",
                vec![
                    mk_ref("claim list", "public-item", Label::public()),
                    mk_ref("claim list", "REVOKED-SECRET-TOKEN", sec),
                ],
            );
            let mut cleared = Clearance::public();
            cleared.max_tier = LabelTier::Venture;
            cleared.tenants.insert(TenantId::new("pineco").expect("t"));
            let mut req1 = base_req(BriefSubjectKind::Stand, "STD-1");
            req1.clearance = cleared;
            let base = execute_brief(&req1, &c, None, &mut cas).expect("cleared");

            let mut req2 = base_req(BriefSubjectKind::Stand, "STD-1");
            req2.since = Some(base.brief_digest);
            let out = execute_brief(&req2, &c, None, &mut cas).expect("revoked");
            print!("{}", out.envelope.to_json_line().expect("json"));
            ExitCode::SUCCESS
        }
        "budget-tokens-110" => {
            let err = check_brief_flags(&["--budget-tokens", "1000"]).expect_err("110");
            println!(
                "{{\"ok\":false,\"code\":\"{}\",\"exit\":{},\"fix_hint\":\"{}\"}}",
                err.code(),
                err.exit().0,
                err.fix_hint()
            );
            ExitCode::from(err.exit().0)
        }
        "wrong-kind-110" => {
            let err = execute_brief(
                &base_req(
                    BriefSubjectKind::Stand,
                    "C-1111111111111111111111111111111111111111111111111111111111111111",
                ),
                &small_candidates(),
                None,
                &mut cas,
            )
            .expect_err("110");
            println!(
                "{{\"ok\":false,\"code\":\"{}\",\"exit\":{},\"what\":\"{}\",\"fix_cmd\":{}}}",
                err.code(),
                err.exit().0,
                err.what(),
                if err.fix_cmd().is_some() { "\"present\"" } else { "null" }
            );
            ExitCode::from(err.exit().0)
        }
        "brief-company-322" => {
            let err = BriefSubjectKind::parse_leaf("company").expect_err("322");
            println!(
                "{{\"ok\":false,\"code\":\"{}\",\"exit\":{},\"fix_verb\":\"{}\"}}",
                err.code(),
                err.exit().0,
                err.fix_cmd().map(|c| c.verb.as_str()).unwrap_or("")
            );
            ExitCode::from(err.exit().0)
        }
        "all-six-leaves" => {
            let cases = [
                (BriefSubjectKind::Stand, "STD-1", false),
                (BriefSubjectKind::Tract, "TRC-1", false),
                (BriefSubjectKind::Basket, "BSK-1", false),
                (BriefSubjectKind::Portfolio, "south-fund-1", true),
                (
                    BriefSubjectKind::Plan,
                    "PLAN-1111111111111111111111111111111111111111111111111111111111111111",
                    false,
                ),
                (BriefSubjectKind::Sale, "ga-sale-2026", true),
            ];
            let verbs = VerbTable::new(
                BriefSubjectKind::ALL
                    .into_iter()
                    .map(|k| VerbSpec {
                        name: VerbId(k.verb_name().to_owned()),
                        milestone: Milestone::M1,
                        kind: VerbKind::Read,
                        args: vec![ArgName::new(k.arg_name()).expect("arg")],
                    })
                    .collect(),
                Milestone::M1,
            )
            .expect("verbs");
            let mut validated = 0usize;
            for (kind, sub, unproduced_only) in cases {
                let c = if unproduced_only {
                    BriefCandidates::default()
                } else {
                    small_candidates()
                };
                let out = execute_brief(&base_req(kind, sub), &c, None, &mut cas).expect("leaf");
                let line = out.envelope.to_json_line().expect("json");
                validate(line.as_bytes(), &verbs).expect("valid FMT-ENV-1");
                if unproduced_only {
                    let Data::Brief(ref b) = out.envelope.data else {
                        eprintln!("expected Brief payload");
                        return ExitCode::from(8);
                    };
                    for sec in &b.sections {
                        assert_eq!(sec.items.len(), 1);
                        assert!(matches!(
                            &sec.items[0],
                            BriefItem::Ref(r) if r.verb.as_str() == "robot-docs"
                        ));
                    }
                }
                validated += 1;
            }
            println!("{{\"ok\":true,\"validated\":{validated}}}");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
