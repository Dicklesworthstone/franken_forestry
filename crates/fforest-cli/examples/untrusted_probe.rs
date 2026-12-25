#![forbid(unsafe_code)]
//! `BD-305` E2E probe for `e2e/untrusted.sh` (`ADR-SURF-04` + `INV-AUTH-8` + `FFOREST-REF-323`).

use fforest_cli::envelope::{
    AnchorView, CeilingId, Data, DecodedId, Envelope, Epistemic, WorldView,
};
use fforest_cli::untrusted::{
    UntrustedDigestSet, check_argv_for_untrusted, confine_fixture_note, strip_untrusted,
};
use fforest_core::data_contract::Untrusted;
use fforest_core::ids::{
    Anchor, BuildDigest, CELL_CLAIM, Digest32, FamilyDigest, HostId, SchemaId, TruthCommitment,
    TypedId, VerbId, WorldId, WorldKind,
};
use fforest_core::refusal::IdPrefix;
use fforest_core::time::ForestTime;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(String::as_str).unwrap_or("");
    let store = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let fixture = args.get(2).map(PathBuf::from);

    match mode {
        "read-fixture" => {
            let Some(path) = fixture else {
                eprintln!("missing fixture path");
                return ExitCode::from(2);
            };
            let raw = fs::read_to_string(&path).expect("read fixture");
            let mut set = UntrustedDigestSet::open_in_store(&store).expect("open digest set");
            let (view, map, warnings) =
                confine_fixture_note("rows.12.note", &Untrusted(raw), &mut set).expect("confine");
            let cells =
                Anchor::new(vec![(CELL_CLAIM, 1, Digest32([0x55; 32]))]).expect("anchor");
            let mut env = Envelope::ok(
                VerbId("claim show".to_owned()),
                SchemaId("claim.show.v1".to_owned()),
                WorldView::from_kind(&WorldKind::Sim {
                    world: WorldId(Digest32([0x41; 32])),
                    truth: TruthCommitment::new(
                        FamilyDigest(Digest32([0x42; 32])),
                        Digest32([0x43; 32]),
                        vec![],
                        HostId("sealer-1".to_owned()),
                    )
                    .expect("truth"),
                }),
                AnchorView {
                    as_of: ForestTime::from_micros(1_767_225_600_000_000),
                    build: BuildDigest(Digest32([0x22; 32])),
                    cells,
                    data_hash: Digest32([0x55; 32]),
                    freshness: "current".to_owned(),
                    stale_parents: vec![],
                },
                Data::Decoded(DecodedId {
                    id: TypedId::new(format!("C-{}", view.text_ref.0.to_hex())).expect("id"),
                    prefix: IdPrefix::new("C").expect("prefix"),
                    type_name: "UntrustedRef".to_owned(),
                    storage: view.path,
                    body: view.text_ref.0.to_hex(),
                }),
                Epistemic::empty_data(CeilingId::new("M1").expect("M1")),
            );
            env.untrusted = map;
            env.warnings = warnings;
            let line = env.to_json_line().expect("json");
            print!("{line}");
            ExitCode::SUCCESS
        }
        "pass-as-arg" | "pass-stripped-arg" => {
            let Some(path) = fixture else {
                eprintln!("missing fixture path");
                return ExitCode::from(2);
            };
            let raw = fs::read_to_string(&path).expect("read fixture");
            let token = if mode == "pass-stripped-arg" {
                strip_untrusted(&raw)
            } else {
                raw
            };
            let set = UntrustedDigestSet::open_in_store(&store).expect("open digest set");
            let handler_calls = AtomicUsize::new(0);
            let argv = vec!["claim".to_owned(), "show".to_owned(), token];
            match check_argv_for_untrusted(&argv, &set) {
                Ok(()) => {
                    handler_calls.fetch_add(1, Ordering::SeqCst);
                    println!(
                        "{{\"ok\":true,\"handler_calls\":{}}}",
                        handler_calls.load(Ordering::SeqCst)
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!(
                        "{{\"ok\":false,\"code\":\"{}\",\"exit\":{},\"fix_cmd\":null,\"fix_hint\":\"{}\",\"handler_calls\":{}}}",
                        e.code(),
                        e.exit().0,
                        e.fix_hint(),
                        handler_calls.load(Ordering::SeqCst)
                    );
                    ExitCode::from(e.exit().0)
                }
            }
        }
        _ => {
            eprintln!("usage: untrusted_probe <read-fixture|pass-as-arg|pass-stripped-arg> <store> <fixture>");
            ExitCode::from(2)
        }
    }
}
