//! Probe binary exercising `BD-303` (`FMT-ENV-1` envelope) for `e2e/envelope.sh`.

use fforest_cli::envelope::{
    AnchorView, CeilingId, DISCLAIMER, Data, Envelope, Epistemic, ViewKind, WorldView, validate,
};
use fforest_core::ids::{Anchor, BuildDigest, Digest32, LedgerCell, SchemaId, VerbId, WorldId};
use fforest_core::refusal::{ArgName, Milestone, REF_214, Refusal, VerbKind, VerbSpec, VerbTable};
use fforest_core::time::ForestTime;
use std::env;
use std::process;

fn verbs() -> VerbTable {
    VerbTable::new(
        vec![VerbSpec {
            name: VerbId("triage".to_owned()),
            milestone: Milestone::M0,
            kind: VerbKind::Read,
            args: vec![ArgName::new("--json").unwrap()],
        }],
        Milestone::M1,
    )
    .expect("verbs")
}

fn base_envelope() -> Envelope {
    let cells = Anchor::new(vec![(LedgerCell::new(1).unwrap(), 1, Digest32([0x11; 32]))]).unwrap();
    let anchor = AnchorView {
        as_of: ForestTime::from_micros(1_767_225_600_000_000),
        build: BuildDigest(Digest32([0x22; 32])),
        cells,
        data_hash: Digest32([0x33; 32]),
        freshness: "current".to_owned(),
        stale_parents: vec![],
    };
    let world = WorldView::m1(ViewKind::Sim, Some(WorldId(Digest32([0x44; 32]))), None, None);
    Envelope::ok(
        VerbId("triage".to_owned()),
        SchemaId("triage.v1".to_owned()),
        world,
        anchor,
        Data::Empty,
        Epistemic::empty_data(CeilingId::new("M1").unwrap()),
    )
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: envelope_probe <valid|tamper-flag|bare-number|refusal|tty>");
        process::exit(2);
    }
    match args[1].as_str() {
        "valid" => {
            let line = base_envelope().to_json_line().expect("json");
            validate(line.as_bytes(), &verbs()).expect("valid FMT-ENV-1");
            print!("{line}");
        }
        "tamper-flag" => {
            let line = base_envelope()
                .to_json_line()
                .expect("json")
                .replace("\"carbon_verification_claim\":false", "\"carbon_verification_claim\":true");
            match validate(line.as_bytes(), &verbs()) {
                Ok(_) => process::exit(1),
                Err(errs) => {
                    let has_233 = errs.iter().any(|e| e.code.map(|c| c.0) == Some(233));
                    println!("{{\"exit\":8,\"code\":\"FFOREST-REF-233\",\"quarantined\":{has_233}}}");
                    process::exit(if has_233 { 8 } else { 1 });
                }
            }
        }
        "bare-number" => {
            let line = base_envelope()
                .to_json_line()
                .expect("json")
                .replace("\"data\":{}", "\"data\":{\"landbase\":{\"area_cm2\":999}}");
            match validate(line.as_bytes(), &verbs()) {
                Ok(_) => process::exit(1),
                Err(errs) => {
                    println!("{{\"exit\":8,\"findings\":{}}}", errs.len());
                    process::exit(8);
                }
            }
        }
        "refusal" => {
            let base = base_envelope();
            let env = Envelope::refused(
                VerbId("triage".to_owned()),
                base.world,
                base.anchor,
                Refusal::at(REF_214, "effect").expect("214"),
                Epistemic::empty_data(CeilingId::new("M1").unwrap()),
            );
            let line = env.to_json_line().expect("json");
            validate(line.as_bytes(), &verbs()).expect("refusal validates");
            print!("{line}");
        }
        "tty" => {
            let out = base_envelope().render_tty();
            assert_eq!(out.lines().last(), Some(DISCLAIMER));
            println!("{{\"disclaimer_ok\":true}}");
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            process::exit(2);
        }
    }
}
